use crate::error::{AppError, InputError};
use crate::model::User;
use crate::model::MoneyOperation;
use postgres::Client;
use crate::repository::account::update_user_balance;
use crate::repository::money::insert_money_transaction;

pub fn deposit(client: &mut Client, user_id: i64, sum: i64) -> Result<Option<User>, AppError> {
    if sum <= 0 {
        return Err(AppError::Input(InputError::InvalidAmount));
    }
    let mut tx = client.transaction()?;
    let user = update_user_balance(&mut tx, user_id, sum, MoneyOperation::Deposit )?;
    if user.is_some() {
        insert_money_transaction(&mut tx, user_id, MoneyOperation::Deposit, sum)?;
    }

    tx.commit()?;
    Ok(user)
}

pub fn withdraw(client: &mut Client, user_id: i64, sum: i64) -> Result<Option<User>, AppError> {
    if sum <= 0 {
        return Err(AppError::Input(InputError::InvalidAmount));
    }
    let mut tx = client.transaction()?;
    let user = update_user_balance(&mut tx, user_id, sum, MoneyOperation::Withdraw )?;
    if user.is_some() {
        insert_money_transaction(&mut tx, user_id, MoneyOperation::Withdraw, sum)?;
    }

    tx.commit()?;
    Ok(user)
}

pub fn parse_eur(text: &str) -> Option<i64> {

    let (whole, fraction) = match text.split_once(".") {
        Some((w, f)) => (w, f),
        None => (text, ""), 
    };

    if whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    if fraction.len() > 2 || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    if text.contains(".") && fraction.is_empty() {
        return None;
    }

    let mut whole_num: i64 = whole.parse::<i64>().ok()?;

    let frac_num: i64 = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<i64>().ok()? * 10,
        _ => fraction.parse::<i64>().ok()?,
    };

    let result = whole_num.checked_mul(100)?.checked_add(frac_num);
    match result {
        Some(n) => {
            if n <= 0 {
                return None;
            }
            Some(n)
        },
        None => None
    }
}