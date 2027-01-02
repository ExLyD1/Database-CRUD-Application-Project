use crate::error::{AppError, InputError};
use crate::model::Network;
use crate::repository::network::{get_networks, insert_network};
use crate::service::utils::{validate_code, validate_label};
use postgres::Client;

#[cfg(test)]
mod db_tests;
#[cfg(test)]
mod tests;

pub fn add_network(
    client: &mut Client,
    label: &str,
    code: &str,
    proof_of_stake: bool,
) -> Result<(), AppError> {
    validate_label(label)?;
    validate_code(code)?;
    let consensus = if proof_of_stake {
        "proof_of_stake"
    } else {
        "proof_of_work"
    };
    insert_network(client, label.trim(), code, consensus)
}

pub fn list_networks(client: &mut Client) -> Result<Vec<Network>, AppError> {
    get_networks(client)
}
