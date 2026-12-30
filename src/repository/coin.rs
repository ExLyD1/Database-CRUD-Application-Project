use crate::error::AppError;
use postgres::GenericClient;

pub fn insert_coin<T: GenericClient>(
    client: &mut T,
    label: &str,
    code: &str,
    network_id: i64,
) -> Result<i64, AppError> {
    let row = client.query_one(
        "INSERT INTO coins (label, code, network_id) VALUES ($1, $2, $3) RETURNING id",
        &[&label, &code, &network_id],
    )?;
    let coin_id = row.try_get("id")?;
    Ok(coin_id)
}
