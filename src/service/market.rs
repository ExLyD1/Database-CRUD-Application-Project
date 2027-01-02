use crate::error::{AppError, InputError, MarketError};
use crate::model::{Coin, MoneyOperation, Network, TradeTransaction};
use crate::repository::account::update_user_balance;
use crate::repository::coin::{get_coins, insert_coin, lock_active_coin, mark_coin_delisted};
use crate::repository::coin_price::{get_latest_price, insert_initial_price, insert_price};
use crate::repository::network::{get_networks, insert_network};
use crate::repository::trade::insert_trade_transaction;
use crate::repository::user_coin::{remove_user_coins, get_coin_holdings};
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

fn calculate_buy_back_cents(amount: i64, price: i64) -> Result<i64, AppError> {
    const UNITS_PER_COIN: i128 = 100_000_000;
    const PRICE_UNITS_PER_CENT: i128 = 1_000_000;

    if amount <= 0 || price <= 0 {
        return Err(AppError::Market(MarketError::BuyBackOutOfRange));
    }

    // Multiply before dividing to keep fractional coins. The product can exceed i64.
    // For example, 1.5 coins at EUR 12.34567890 give 1851 cents after rounding down.
    let total = i128::from(amount) * i128::from(price);
    let cents = total / (UNITS_PER_COIN * PRICE_UNITS_PER_CENT);
    i64::try_from(cents).map_err(|_| AppError::Market(MarketError::BuyBackOutOfRange))
}

pub fn delist_coin(client: &mut Client, coin_id: i64) -> Result<usize, AppError> {
    let mut tx = client.transaction()?;
    lock_active_coin(&mut tx, coin_id)?;
    let price = get_latest_price(&mut tx, coin_id)?;
    let holdings = get_coin_holdings(&mut tx, coin_id)?;

    for holding in &holdings {
        let total_cents = calculate_buy_back_cents(holding.amount, price)?;
        let trade = TradeTransaction {
            trade_type: "buy_back",
            user_id: holding.user_id,
            coin_id,
            amount: holding.amount,
            price,
            total_cents,
        };

        // Credit the balance here and record a single buy-back in trade history.
        let user = update_user_balance(
            &mut tx,
            holding.user_id,
            total_cents,
            MoneyOperation::Deposit,
        )?;
        if user.is_none() {
            return Err(AppError::Market(MarketError::HoldingChanged));
        }
        insert_trade_transaction(&mut tx, &trade)?;
        remove_user_coins(&mut tx, holding.user_id, coin_id, holding.amount)?;
    }

    mark_coin_delisted(&mut tx, coin_id)?;
    tx.commit()?;
    Ok(holdings.len())
}
