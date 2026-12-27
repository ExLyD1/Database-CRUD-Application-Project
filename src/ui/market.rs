use crate::error::{AppError, InputError};
use crate::service::market;
use crate::ui::input::{read_choice, read_text};
use postgres::Client;

pub fn menu(db: &mut Client) -> Result<(), AppError> {
    loop {
        println!("\n=== Market | Admin ===");
        println!("1. Add network\n0. Back");
        if read_choice("Your input: ", 0, 1)? == 0 {
            return Ok(());
        }
        match add_network(db) {
            Ok(()) => (),
            Err(AppError::Market(message)) => println!("{message}"),
            Err(AppError::Input(InputError::NameTaken)) => {
                println!("A network with that name or code already exists.")
            }
            Err(AppError::Database(e)) if !db.is_closed() => {
                println!("Could not add the network: {e}")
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
