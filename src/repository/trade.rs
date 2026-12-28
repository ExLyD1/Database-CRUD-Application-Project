use crate::error::AppError;
use crate::model::BuyBack;
use postgres::GenericClient;

pub fn insert_buy_back<T: GenericClient>(
    client: &mut T,
    buy_back: &BuyBack,
) -> Result<(), AppError> {
    client.execute(
        "INSERT INTO trade_transactions (type, user_id, coin_id, amount, price, total_cents, created_at)
         VALUES ('buy_back', $1, $2, $3, $4, $5, clock_timestamp())",
        &[&buy_back.user_id, &buy_back.coin_id, &buy_back.amount, &buy_back.price, &buy_back.total_cents],
    )?;
    Ok(())
}
