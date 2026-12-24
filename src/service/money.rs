use crate::error::{AppError, InputError};
use crate::model::User;
use crate::model::MoneyOperation;
use postgres::Client;
use crate::repository::account::update_user_balance;
use crate::repository::money::insert_money_transaction;

pub fn deposit(client: &mut Client, user_id: i64, sum: i64) -> Result<Option<User>, AppError> {
    let update_result = update_user_balance(client, user_id, sum, MoneyOperation::Deposit )?;

    let _ = insert_money_transaction(client, user_id, MoneyOperation::Deposit, sum)?;

    match update_result {
        Some(u) => return Ok(Some(u)),
        None => return Ok(None)
    }
}

pub fn withdraw(client: &mut Client, user_id: i64, sum: i64) -> Result<Option<User>, AppError> {
    let update_result = update_user_balance(client, user_id, sum, MoneyOperation::Withdraw )?;

    let _ = insert_money_transaction(client, user_id, MoneyOperation::Withdraw, sum)?;

    match update_result {
        Some(u) => return Ok(Some(u)),
        None => return Ok(None)
    }
}
