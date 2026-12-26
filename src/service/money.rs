use crate::error::{AppError, InputError};
use crate::model::User;
use crate::model::MoneyOperation;
use postgres::Client;
use crate::repository::account::update_user_balance;
use crate::repository::money::insert_money_transaction;

pub fn deposit(client: &mut Client, user_id: i64, sum: i64) -> Result<Option<User>, AppError> {
    let mut tx = client.transaction()?;
    let user = update_user_balance(&mut tx, user_id, sum, MoneyOperation::Deposit )?;
    if user.is_some() {
        insert_money_transaction(&mut tx, user_id, MoneyOperation::Deposit, sum)?;
    }

    tx.commit()?;
    Ok(user)
}

pub fn withdraw(client: &mut Client, user_id: i64, sum: i64) -> Result<Option<User>, AppError> {
    let mut tx = client.transaction()?;
    let user = update_user_balance(&mut tx, user_id, sum, MoneyOperation::Withdraw )?;
    if user.is_some() {
        insert_money_transaction(&mut tx, user_id, MoneyOperation::Withdraw, sum)?;
    }

    tx.commit()?;
    Ok(user)
}
