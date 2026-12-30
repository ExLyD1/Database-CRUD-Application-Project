use postgres::{Client, NoTls};
use crate::error::AppError;

pub fn connect() -> Result<Client, AppError> {
    let connect = Client::connect(
        "host=localhost port=5433 user=user password=password dbname=cryptosim",
        NoTls
    ); 
    let mut client = match connect {
        Ok(c) => c,
        Err(e) => return Err(AppError::Database(e)),
    };
    client.batch_execute("SET TIME ZONE 'Etc/GMT-1'")?;
    
    Ok(client)
}