use crate::error::AppError;
use postgres::GenericClient;

pub fn insert_initial_price<T: GenericClient>(
    client: &mut T,
    coin_id: i64,
    price: i64,
) -> Result<(), AppError> {
    client.execute(
        "INSERT INTO coin_prices (coin_id, price) VALUES ($1, $2)",
        &[&coin_id, &price],
    )?;
    Ok(())
}

pub fn insert_price<T: GenericClient>(
    client: &mut T,
    coin_id: i64,
    price: i64,
) -> Result<(), AppError> {
    // Use the time after acquiring the lock, even if the transaction had to wait.
    client.execute(
        "INSERT INTO coin_prices (coin_id, price, valid_from) VALUES ($1, $2, clock_timestamp())",
        &[&coin_id, &price],
    )?;
    Ok(())
}

pub fn get_latest_price<T: GenericClient>(client: &mut T, coin_id: i64) -> Result<i64, AppError> {
    let row = client.query_one(
        "SELECT price FROM coin_prices WHERE coin_id = $1 ORDER BY valid_from DESC LIMIT 1",
        &[&coin_id],
    )?;
    let price = row.try_get("price")?;
    Ok(price)
}
