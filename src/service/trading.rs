use crate::error::{AppError, InputError};
use crate::repository::trading as trading_repo;
use postgres::Client;

fn calculate_total_cents(amount: i64, price: i64) -> Result<i64, AppError> {
    if amount <= 0 || price <= 0 {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    let scaled = amount
        .checked_mul(price)
        .ok_or(AppError::Input(InputError::NegativeBalance))?;

    let cents = scaled / 100_000_000;
    if cents <= 0 {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    Ok(cents)
}

pub fn buy_coin(
    client: &mut Client,
    user_id: i64,
    coin_id: i64,
    amount: i64,
) -> Result<i64, AppError> {
    if amount <= 0 {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    let mut tx = client.transaction()?;

    let active = match trading_repo::is_coin_active(&mut tx, coin_id)? {
        Some(is_active) => is_active,
        None => return Err(AppError::Input(InputError::InvalidName)),
    };
    if !active {
        return Err(AppError::Input(InputError::InvalidName));
    }

    let price = match trading_repo::get_latest_coin_price(&mut tx, coin_id)? {
        Some(p) => p,
        None => return Err(AppError::Input(InputError::InvalidName)),
    };

    let total_cents = calculate_total_cents(amount, price)?;

    let debited = trading_repo::deduct_user_balance(&mut tx, user_id, total_cents)?;
    if !debited {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    trading_repo::add_user_coin(&mut tx, user_id, coin_id, amount)?;
    trading_repo::insert_trade_transaction(
        &mut tx,
        "buy",
        amount,
        price,
        total_cents,
        user_id,
        coin_id,
    )?;

    tx.commit()?;
    Ok(total_cents)
}

pub fn sell_coin(
    client: &mut Client,
    user_id: i64,
    coin_id: i64,
    amount: i64,
) -> Result<i64, AppError> {
    if amount <= 0 {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    let mut tx = client.transaction()?;

    let active = match trading_repo::is_coin_active(&mut tx, coin_id)? {
        Some(is_active) => is_active,
        None => return Err(AppError::Input(InputError::InvalidName)),
    };
    if !active {
        return Err(AppError::Input(InputError::InvalidName));
    }

    let price = match trading_repo::get_latest_coin_price(&mut tx, coin_id)? {
        Some(p) => p,
        None => return Err(AppError::Input(InputError::InvalidName)),
    };

    let total_proceeds = calculate_total_cents(amount, price)?;

    let deducted = trading_repo::deduct_or_delete_user_coin(&mut tx, user_id, coin_id, amount)?;
    match deducted {
        Some(_) => {}
        None => return Err(AppError::Input(InputError::NegativeBalance)),
    }

    let new_balance = match trading_repo::credit_user_balance(&mut tx, user_id, total_proceeds)? {
        Some(b) => b,
        None => return Err(AppError::Input(InputError::InvalidName)),
    };

    trading_repo::insert_trade_transaction(
        &mut tx,
        "sell",
        amount,
        price,
        total_proceeds,
        user_id,
        coin_id,
    )?;

    tx.commit()?;
    Ok(new_balance)
}