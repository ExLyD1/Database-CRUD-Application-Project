use crate::error::{AppError, InputError};
use crate::model::{Coin, Network};
use crate::repository::coin::{get_coins, insert_coin, lock_active_coin};
use crate::repository::coin_price::{insert_initial_price, insert_price};
use crate::repository::network::{get_networks, insert_network};
use postgres::Client;

#[cfg(test)]
mod db_tests;
#[cfg(test)]
mod tests;

fn validate_label(label: &str) -> Result<(), AppError> {
    if label.trim().is_empty() || label.chars().any(|c| c.is_control()) {
        return Err(AppError::Input(InputError::InvalidLabel));
    }
    Ok(())
}

fn validate_code(code: &str) -> Result<(), AppError> {
    if !(2..=6).contains(&code.len()) || !code.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(AppError::Input(InputError::InvalidCode));
    }
    Ok(())
}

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

fn validate_price(price: i64) -> Result<(), AppError> {
    if price <= 0 {
        return Err(AppError::Input(InputError::InvalidPrice));
    }
    Ok(())
}

pub fn add_coin(
    client: &mut Client,
    label: &str,
    code: &str,
    network_id: i64,
    price: i64,
) -> Result<(), AppError> {
    validate_label(label)?;
    validate_code(code)?;
    validate_price(price)?;

    // Both tables use now(), so the coin and its first price share a timestamp.
    let mut tx = client.transaction()?;
    let coin_id = insert_coin(&mut tx, label.trim(), code, network_id)?;
    insert_initial_price(&mut tx, coin_id, price)?;
    tx.commit()?;
    Ok(())
}

pub fn list_coins(
    client: &mut Client,
    search: &str,
    network_id: Option<i64>,
    active: Option<bool>,
) -> Result<Vec<Coin>, AppError> {
    get_coins(client, search, network_id, active)
}

pub fn set_price(client: &mut Client, coin_id: i64, price: i64) -> Result<(), AppError> {
    validate_price(price)?;

    let mut tx = client.transaction()?;
    lock_active_coin(&mut tx, coin_id)?;
    insert_price(&mut tx, coin_id, price)?;
    tx.commit()?;
    Ok(())
}
