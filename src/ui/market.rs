use crate::error::{AppError, InputError};
use crate::model::{ConsensusType, Network};
use crate::service::market;
use crate::ui::input::{read_choice, read_text};
use postgres::Client;

pub fn menu(db: &mut Client) -> Result<(), AppError> {
    loop {
        println!("\n=== Market | Admin ===");
        println!("1. Add network");
        println!("2. List networks");
        println!("0. Back");
        let result = match read_choice("Your input: ", 0, 2)? {
            1 => add_network(db),
            2 => list_networks(db),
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
