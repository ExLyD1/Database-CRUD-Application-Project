use crate::error::AppError;
use crate::model::{ConsensusType, Network};
use crate::service::market::{add_coin, add_network, list_networks};
use crate::shared::helpers::format_price;
use crate::ui::input::{read_choice, read_price_eur, read_text};
use postgres::Client;

pub fn admin_menu(client: &mut Client) -> Result<(), AppError> {
    loop {
        println!("\n=== Admin ===");
        println!("1. Add network");
        println!("2. List networks");
        println!("3. Add coin");
        println!("0. Back");

        let result = match read_choice("Your input: ", 0, 3)? {
            1 => register_network(client),
            2 => show_networks(client),
            3 => register_coin(client),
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
