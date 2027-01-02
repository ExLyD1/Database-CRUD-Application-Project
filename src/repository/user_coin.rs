use crate::error::{AppError, MarketError};
use crate::model::CoinHolding;
use postgres::GenericClient;

pub fn get_coin_holdings<T: GenericClient>(
    client: &mut T,
    coin_id: i64,
) -> Result<Vec<CoinHolding>, AppError> {
    // Always lock owners in the same order when two coins share owners.
    let rows = client.query(
        "SELECT user_id, amount FROM user_coins WHERE coin_id = $1 ORDER BY user_id FOR UPDATE",
        &[&coin_id],
    )?;
    let mut holdings = Vec::new();
    for row in rows {
        holdings.push(CoinHolding {
            user_id: row.try_get("user_id")?,
            amount: row.try_get("amount")?,
        });
    }
    Ok(holdings)
}

pub fn remove_user_coins<T: GenericClient>(
    client: &mut T,
    user_id: i64,
    coin_id: i64,
    amount: i64,
) -> Result<(), AppError> {
    let removed = client.execute(
        "DELETE FROM user_coins WHERE user_id = $1 AND coin_id = $2 AND amount = $3",
        &[&user_id, &coin_id, &amount],
    )?;
    if removed != 1 {
        return Err(AppError::Market(MarketError::HoldingChanged));
    }
    Ok(())
}
