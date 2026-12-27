use crate::error::{AppError, InputError};
use crate::model::{Coin, ConsensusType, Network};
use crate::service::market::{self, format_price, parse_price};
use crate::ui::input::{read_choice, read_text};
use postgres::Client;

pub fn menu(db: &mut Client) -> Result<(), AppError> {
    loop {
        println!("\n=== Market | Admin ===");
        println!("1. Add network");
        println!("2. List networks");
        println!("3. Add coin");
        println!("4. List or search coins");
        println!("5. Set price");
        println!("6. Delist coin");
        println!("0. Back");
        let result = match read_choice("Your input: ", 0, 6)? {
            1 => add_network(db),
            2 => list_networks(db),
            3 => add_coin(db),
            4 => list_coins(db),
            5 => set_price(db),
            6 => delist(db),
            _ => return Ok(()),
        };
        match result {
            Ok(()) => (),
            Err(AppError::Market(message)) => println!("{message}"),
            Err(AppError::Input(InputError::NameTaken)) => {
                println!("That name, code or symbol is already taken.")
            }
            Err(AppError::Input(_)) => println!("Invalid input. Check the name, code and price."),
            Err(AppError::Database(e)) if !db.is_closed() => {
                if let Some(detail) = e.as_db_error() {
                    println!("Database rejected the change: {}", detail.message());
                } else {
                    println!("Could not complete the request: {e}");
                }
            }
            Err(other) => return Err(other),
        }
    }
}

fn price(prompt: &str) -> Result<i64, AppError> {
    loop {
        let text = read_text(prompt)?;
        if let Some(value) = parse_price(&text) {
            return Ok(value);
        }
        println!("Use a positive EUR price with up to 8 decimals, for example 0.125.");
    }
}

fn add_network(db: &mut Client) -> Result<(), AppError> {
    let label = read_text("Network name: ")?;
    let code = read_text("Network code (2-6 uppercase letters): ")?;
    let consensus = read_choice("1. Proof of Work   2. Proof of Stake   0. Cancel: ", 0, 2)?;
    if consensus != 0 {
        market::add_network(db, &label, &code, consensus == 2)?;
        println!("Network {code} added.");
    }
    Ok(())
}

fn print_networks(items: &[Network]) {
    if items.is_empty() {
        println!("No networks yet.");
        return;
    }
    println!("   Code   | Consensus      | Active | Delisted | Name");
    for (i, n) in items.iter().enumerate() {
        let consensus = match n.consensus {
            ConsensusType::ProofOfWork => "Proof of Work",
            ConsensusType::ProofOfStake => "Proof of Stake",
        };
        println!(
            "{:>2} {:<6} | {:<14} | {:>6} | {:>8} | {}",
            i + 1,
            n.code,
            consensus,
            n.active,
            n.delisted,
            n.label
        );
    }
}

fn list_networks(db: &mut Client) -> Result<(), AppError> {
    print_networks(&market::networks(db)?);
    Ok(())
}

fn choice(prompt: &str, count: usize) -> Result<usize, AppError> {
    let max = i64::try_from(count).map_err(|_| AppError::Market("Too many entries."))?;
    usize::try_from(read_choice(prompt, 0, max)?)
        .map_err(|_| AppError::Market("Invalid selection."))
}

fn pick_network(db: &mut Client, required: bool) -> Result<Option<i64>, AppError> {
    let items = market::networks(db)?;
    print_networks(&items);
    if items.is_empty() {
        return Ok(None);
    }
    let prompt = if required {
        "Network number (0 cancels): "
    } else {
        "Network number (0 for all): "
    };
    let index = choice(prompt, items.len())?;
    Ok(index
        .checked_sub(1)
        .and_then(|i| items.get(i))
        .map(|n| n.id))
}

fn add_coin(db: &mut Client) -> Result<(), AppError> {
    let Some(network) = pick_network(db, true)? else {
        return Ok(());
    };
    let label = read_text("Coin name: ")?;
    let code = read_text("Symbol (2-6 uppercase letters): ")?;
    let initial = price("Initial price in EUR: ")?;
    market::add_coin(db, &label, &code, network, initial)?;
    println!("{code} is active at {} EUR.", format_price(initial));
    Ok(())
}

fn print_coins(items: &[Coin]) {
    if items.is_empty() {
        println!("No matching coins.");
        return;
    }
    println!("   Symbol | Network | Status   | Price in EUR | Name");
    for (i, c) in items.iter().enumerate() {
        let status = if c.active { "Active" } else { "Delisted" };
        println!(
            "{:>2} {:<6} | {:<7} | {:<8} | {:>12} | {}",
            i + 1,
            c.code,
            c.network,
            status,
            format_price(c.price),
            c.label
        );
    }
}

fn list_coins(db: &mut Client) -> Result<(), AppError> {
    let search = read_text("Name or symbol (Enter for all): ")?;
    let network = pick_network(db, false)?;
    let status = match read_choice("0. All   1. Active   2. Delisted: ", 0, 2)? {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    };
    print_coins(&market::coins(db, &search, network, status)?);
    Ok(())
}

fn pick_active(db: &mut Client) -> Result<Option<Coin>, AppError> {
    let search = read_text("Search active coins by name or symbol (Enter for all): ")?;
    let items = market::coins(db, &search, None, Some(true))?;
    print_coins(&items);
    if items.is_empty() {
        return Ok(None);
    }
    let number = choice("Coin number (0 cancels): ", items.len())?;
    Ok(number.checked_sub(1).and_then(|i| items.into_iter().nth(i)))
}

fn set_price(db: &mut Client) -> Result<(), AppError> {
    if let Some(c) = pick_active(db)? {
        let new = price("New price in EUR: ")?;
        market::set_price(db, c.id, new)?;
        println!("{} now costs {} EUR.", c.code, format_price(new));
    }
    Ok(())
}

fn delist(db: &mut Client) -> Result<(), AppError> {
    if let Some(c) = pick_active(db)? {
        println!(
            "Permanently delist {} and buy back all holdings at the latest price?",
            c.code
        );
        if read_choice("1. Confirm   0. Cancel: ", 0, 1)? == 1 {
            let count = market::delist(db, c.id)?;
            println!("{} delisted. Buy-backs recorded: {count}.", c.code);
        }
    }
    Ok(())
}
