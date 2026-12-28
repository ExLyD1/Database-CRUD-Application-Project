use crate::error::{AppError, MarketError};
use crate::model::Coin;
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

pub fn get_coins<T: GenericClient>(
    client: &mut T,
    search: &str,
    network_id: Option<i64>,
    active: Option<bool>,
) -> Result<Vec<Coin>, AppError> {
    let rows = client.query(
        "SELECT c.id, c.code, c.label, n.code AS network, c.delisted_at IS NULL AS active,
                (SELECT price FROM coin_prices WHERE coin_id = c.id ORDER BY valid_from DESC LIMIT 1) AS price
         FROM coins c
         JOIN networks n ON n.id = c.network_id
         WHERE (strpos(lower(c.code), lower($1)) > 0 OR strpos(lower(c.label), lower($1)) > 0)
           AND ($2::bigint IS NULL OR c.network_id = $2)
           AND ($3::boolean IS NULL OR (c.delisted_at IS NULL) = $3)
         ORDER BY c.label",
        &[&search, &network_id, &active],
    )?;

    let mut coins = Vec::new();
    for row in rows {
        coins.push(Coin {
            id: row.try_get("id")?,
            code: row.try_get("code")?,
            label: row.try_get("label")?,
            network: row.try_get("network")?,
            active: row.try_get("active")?,
            price: row.try_get("price")?,
        });
    }
    Ok(coins)
}

// Price changes, trades and delisting must lock the same coin first.
pub fn lock_active_coin<T: GenericClient>(client: &mut T, coin_id: i64) -> Result<(), AppError> {
    let row = client.query_opt(
        "SELECT id FROM coins WHERE id = $1 AND delisted_at IS NULL FOR UPDATE",
        &[&coin_id],
    )?;
    if row.is_none() {
        return Err(AppError::Market(MarketError::CoinNotActive));
    }
    Ok(())
}

pub fn mark_coin_delisted<T: GenericClient>(client: &mut T, coin_id: i64) -> Result<(), AppError> {
    client.execute(
        "UPDATE coins SET delisted_at = clock_timestamp() WHERE id = $1",
        &[&coin_id],
    )?;
    Ok(())
}
