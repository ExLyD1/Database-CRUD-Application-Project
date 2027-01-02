use crate::error::AppError;
use crate::model::TradeTransaction;
use postgres::GenericClient;

pub fn insert_trade_transaction<T: GenericClient>(
    client: &mut T,
    trade: &TradeTransaction,
) -> Result<(), AppError> {
    client.execute(
        "INSERT INTO trade_transactions (type, user_id, coin_id, amount, price, total_cents, created_at)
         VALUES ($1::text::trade_type, $2, $3, $4, $5, $6, clock_timestamp())",
        &[&trade.trade_type, &trade.user_id, &trade.coin_id, &trade.amount, &trade.price, &trade.total_cents],
    )?;
    Ok(())
}
