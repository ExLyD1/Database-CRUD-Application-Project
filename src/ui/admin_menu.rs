use crate::error::AppError;
use crate::model::{ConsensusType, Network};
use crate::service::market::{add_network, list_networks};
use crate::ui::input::{read_choice, read_text};
use postgres::Client;

pub fn admin_menu(client: &mut Client) -> Result<(), AppError> {
    loop {
        println!("\n=== Admin ===");
        println!("1. Add network");
        println!("2. List networks");
        println!("0. Back");

        let result = match read_choice("Your input: ", 0, 2)? {
            1 => register_network(client),
            2 => show_networks(client),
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
