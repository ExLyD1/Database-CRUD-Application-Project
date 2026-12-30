use crate::error::AppError;
use postgres::{Client};
use crate::model::User;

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