use crate::error::AppError;
use postgres::{Client};

pub fn insert_user(client: &mut Client, name: &str) -> Result<i64, AppError> {
    let row = client.query_one("INSERT INTO users (name) VALUES ($1) RETURNING id", &[&name])?;
    let new_id: i64 = row.get("id");
    
    Ok(new_id)
}