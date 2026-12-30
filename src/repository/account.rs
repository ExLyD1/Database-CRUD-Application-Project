use crate::error::AppError;
use crate::error::BalanceError;
use postgres::{Client, GenericClient};
use crate::model::User;
use crate::model::MoneyOperation;

pub fn insert_user(client: &mut Client, name: &str) -> Result<User, AppError> {
    let row = client.query_one("INSERT INTO users (name) VALUES ($1) RETURNING id, name, balance", &[&name])?;
    let user = User {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        balance: row.try_get("balance")?,
    };
    Ok(user)
}

pub fn find_user_by_name(client: &mut Client, name: &str) -> Result<Option<User>, AppError> {
    let optional_row = client.query_opt("SELECT id, name, balance FROM users WHERE lower(name) = lower($1)", &[&name])?;

    match optional_row {
        Some(row) => Ok(Some(User {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            balance: row.try_get("balance")?,
        })),
        None => Ok(None),
    }
}

pub fn find_user_by_id<T: GenericClient>(client: &mut T, id: i64) -> Result<Option<User>, AppError> {
    let optional_row = client.query_opt("SELECT id, name, balance FROM users WHERE id = $1", &[&id])?;

    match optional_row {
        Some(row) => Ok(Some(User {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            balance: row.try_get("balance")?,
        })),
        None => Ok(None),
    }
}

pub fn list_users(client: &mut Client) -> Result<Vec<User>, AppError> {
    let rows = client.query("SELECT id, name, balance FROM users ORDER BY lower(name)", &[])?;

    let mut users = Vec::new();

    for row in rows {
        users.push(User {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            balance: row.try_get("balance")?,
        });
    }

    Ok(users)
}

pub fn update_user_balance<T: GenericClient>(client: &mut T, user_id: i64, sum: i64, operation_type: MoneyOperation ) -> Result<Option<User>, AppError> {
    let user_result = find_user_by_id(client, user_id)?;
    let Some(mut u) = user_result else {
        return Ok(None);
    };

    let user = match operation_type {
        MoneyOperation::Deposit => {
            let tx_row = client.query_opt("
            UPDATE users SET balance = balance + $1 WHERE id = $2 RETURNING id, name, balance;
            ", &[&sum, &user_id])?;
            let Some(row) = tx_row else { return Ok(None);};
            User { 
                id: row.try_get("id")?, 
                name: row.try_get("name")?, 
                balance: row.try_get("balance")?
            }

        },
        MoneyOperation::Withdraw => {
            if sum > u.balance {
                return Err(AppError::Balance(BalanceError::InsufficientMoney));
            }
            let tx_row = client.query_opt("
            UPDATE users SET balance = balance - $1 WHERE id = $2 AND balance >= $1 RETURNING id, name, balance;
            ", &[&sum, &user_id])?;
            let Some(row) = tx_row else {
                // no row: the user is gone, or a parallel withdrawal took the money
                return match find_user_by_id(client, user_id)? {
                    Some(_) => Err(AppError::Balance(BalanceError::InsufficientMoney)),
                    None => Ok(None),
                };
            };
            User { 
                id: row.try_get("id")?, 
                name: row.try_get("name")?, 
                balance: row.try_get("balance")?
            }
        }
    };

    return Ok(Some(user));

}