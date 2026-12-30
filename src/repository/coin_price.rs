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
