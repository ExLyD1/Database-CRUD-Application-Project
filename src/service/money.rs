use crate::error::{AppError, InputError};
use crate::model::{User, MoneyOperation, HistoryFilter, HistoryEntry};
use postgres::Client;
use crate::repository::account::update_user_balance;
use crate::repository::money::{insert_money_transaction, list_money_history};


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

pub fn list_history(client: &mut Client, user_id: i64, filters: HistoryFilter) -> Result<Vec<HistoryEntry>, AppError> {
    for date in [&filters.from, &filters.to] {
        if let Some(d) = date {
            if !is_iso_date(d) {
                return Err(AppError::Input(InputError::InvalidDate));
            }
        }
    }

    if let (Some(from), Some(to)) = (&filters.from, &filters.to) {
        if from > to {
            return Err(AppError::Input(InputError::InvalidPeriod));
        }
    }
    list_money_history(client, user_id, filters)
}

fn is_iso_date(s: &str) -> bool {
    s.len() == 10
        && s.chars().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == '-' } else { c.is_ascii_digit() })
}
