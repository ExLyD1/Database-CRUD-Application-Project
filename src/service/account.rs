use crate::error::{AppError, InputError};
use crate::model::User;
use crate::repository::account::{insert_user, list_users};
use postgres::Client;

fn is_valid_name(name: &str) -> bool {
    let length = name.chars().count();
    (3..=20).contains(&length) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn list_accounts(client: &mut Client) -> Result<Vec<User>, AppError> {
    list_users(client)
}

pub fn register_account(client: &mut Client, name: &str) -> Result<User, AppError> {
    if !is_valid_name(name) {
        return Err(AppError::Input(InputError::InvalidName));
    }
    insert_user(client, name)
}