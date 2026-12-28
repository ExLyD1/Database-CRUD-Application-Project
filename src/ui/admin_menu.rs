use crate::error::AppError;
use crate::model::{Coin, ConsensusType, Network};
use crate::service::market::{
    add_coin, add_network, delist_coin, list_coins, list_networks, set_price,
};
use crate::shared::helpers::format_price;
use crate::ui::input::{read_choice, read_price_eur, read_text};
use postgres::Client;

pub fn admin_menu(client: &mut Client) -> Result<(), AppError> {
    loop {
        println!("\n=== Admin ===");
        println!("1. Add network");
        println!("2. List networks");
        println!("3. Add coin");
        println!("4. List or search coins");
        println!("5. Set price");
        println!("6. Delist coin");
        println!("0. Back");

        let result = match read_choice("Your input: ", 0, 6)? {
            1 => register_network(client),
            2 => show_networks(client),
            3 => register_coin(client),
            4 => show_coins(client),
            5 => change_price(client),
            6 => confirm_delisting(client),
            _ => return Ok(()),
        };

        match result {
            Ok(()) => {}
            Err(AppError::Input(e)) => println!("{e}"),
            Err(AppError::Market(e)) => println!("{e}"),
            Err(other) => return Err(other),
        }
    }
}

fn register_network(client: &mut Client) -> Result<(), AppError> {
    let label = read_text("Network name: ")?;
    let code = read_text("Network code (2-6 uppercase letters): ")?;
    let consensus = read_choice("1. Proof of Work   2. Proof of Stake   0. Cancel: ", 0, 2)?;
    if consensus == 0 {
        return Ok(());
    }
    add_network(client, &label, &code, consensus == 2)?;
    println!("Network {code} added.");
    Ok(())
}

fn print_networks(networks: &[Network]) {
    if networks.is_empty() {
        println!("No networks yet.");
        return;
    }
    for (i, network) in networks.iter().enumerate() {
        let consensus = match network.consensus {
            ConsensusType::ProofOfStake => "Proof of Stake",
            ConsensusType::ProofOfWork => "Proof of Work",
        };
        println!(
            "{}. {} ({}) | {} | Active: {} | Delisted: {}",
            i + 1,
            network.label,
            network.code,
            consensus,
            network.active_coin_count,
            network.delisted_coin_count
        );
    }
}

fn show_networks(client: &mut Client) -> Result<(), AppError> {
    let networks = list_networks(client)?;
    print_networks(&networks);
    Ok(())
}

fn pick_network(client: &mut Client, prompt: &str) -> Result<Option<i64>, AppError> {
    let networks = list_networks(client)?;
    print_networks(&networks);
    if networks.is_empty() {
        return Ok(None);
    }
    let choice = read_choice(prompt, 0, networks.len() as i64)?;
    if choice == 0 {
        return Ok(None);
    }
    // The menu starts at 1, but the first item in the vector is at 0.
    let index = (choice - 1) as usize;
    Ok(networks.get(index).map(|network| network.id))
}

fn register_coin(client: &mut Client) -> Result<(), AppError> {
    let network = pick_network(client, "Network number (0 cancels): ")?;
    if let Some(network_id) = network {
        let label = read_text("Coin name: ")?;
        let code = read_text("Symbol (2-6 uppercase letters): ")?;
        let price = read_price_eur("Initial price in EUR: ")?;
        add_coin(client, &label, &code, network_id, price)?;
        println!("{code} is active at {} EUR.", format_price(price));
    }
    Ok(())
}

fn print_coins(coins: &[Coin]) {
    if coins.is_empty() {
        println!("No matching coins.");
        return;
    }
    for (i, coin) in coins.iter().enumerate() {
        let status = if coin.active { "Active" } else { "Delisted" };
        println!(
            "{}. {} ({}) | {} | {} | {} EUR",
            i + 1,
            coin.label,
            coin.code,
            coin.network,
            status,
            format_price(coin.price)
        );
    }
}

fn show_coins(client: &mut Client) -> Result<(), AppError> {
    let search = read_text("Name or symbol (Enter for all): ")?;
    let network_id = pick_network(client, "Network number (0 for all): ")?;
    let active = match read_choice("0. All   1. Active   2. Delisted: ", 0, 2)? {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    };
    let coins = list_coins(client, &search, network_id, active)?;
    print_coins(&coins);
    Ok(())
}

fn pick_active_coin(client: &mut Client) -> Result<Option<Coin>, AppError> {
    let search = read_text("Active coin name or symbol (Enter for all): ")?;
    let coins = list_coins(client, &search, None, Some(true))?;
    print_coins(&coins);
    if coins.is_empty() {
        return Ok(None);
    }
    let choice = read_choice("Coin number (0 cancels): ", 0, coins.len() as i64)?;
    if choice == 0 {
        return Ok(None);
    }
    let index = (choice - 1) as usize;
    Ok(coins.get(index).cloned())
}

fn change_price(client: &mut Client) -> Result<(), AppError> {
    if let Some(coin) = pick_active_coin(client)? {
        let price = read_price_eur("New price in EUR: ")?;
        set_price(client, coin.id, price)?;
        println!("{} now costs {} EUR.", coin.code, format_price(price));
    }
    Ok(())
}

fn confirm_delisting(client: &mut Client) -> Result<(), AppError> {
    if let Some(coin) = pick_active_coin(client)? {
        println!(
            "Permanently delist {} and buy back all holdings at the latest price?",
            coin.code
        );
        if read_choice("1. Confirm   0. Cancel: ", 0, 1)? == 1 {
            let count = delist_coin(client, coin.id)?;
            println!("{} delisted. Buy-backs recorded: {count}.", coin.code);
        }
    }
    Ok(())
}
