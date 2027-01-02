use crate::error::AppError;
use crate::model::PortfolioEntry;
use postgres::GenericClient;

pub fn list_portfolio<T: GenericClient>(tx: &mut T, user_id: i64) -> Result<Vec<PortfolioEntry>, AppError> {
    let rows = tx.query("
    SELECT 
        c.code AS coin_code, 
        n.code AS network_code, 
        uc.amount AS amount, 
        p.price AS price,
        floor(uc.amount::numeric * p.price / 100000000000000)::bigint AS value_cents
    FROM user_coins AS uc
    JOIN coins AS c ON c.id = uc.coin_id
    JOIN networks AS n ON n.id = c.network_id
    JOIN LATERAL (
        SELECT cp.price
        FROM coin_prices AS cp
        WHERE cp.coin_id = c.id
        AND cp.valid_from <= now()
        ORDER BY cp.valid_from DESC
        LIMIT 1
    ) AS p ON TRUE
    WHERE uc.user_id = $1
    ORDER BY c.code
    ", &[&user_id])?;

    let mut result = Vec::new();
    for row in rows {
        result.push(PortfolioEntry {
            coin_code: row.try_get("coin_code")?,
            network_code: row.try_get("network_code")?,
            amount: row.try_get("amount")?,
            price: row.try_get("price")?,
            value_cents: row.try_get("value_cents")?,
        });
    }

    Ok(result)
}
