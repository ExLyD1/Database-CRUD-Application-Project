use crate::error::{AppError, InputError};
use postgres::Client;

pub fn buy_coin(
    client: &mut Client,
    user_id: i64,
    coin_id: i64,
    amount: i64,
) -> Result<i64, AppError> {
    if amount <= 0 {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    let mut tx = client.transaction()?;

    let active = tx
        .query_opt(
            "SELECT delisted_at IS NULL FROM coins WHERE id = $1",
            &[&coin_id],
        )?
        .map(|r| r.get::<_, bool>(0))
        .unwrap_or(false);

    if !active {
        return Err(AppError::Input(InputError::InvalidName));
    }

    let price: i64 = match tx.query_opt(
        "SELECT price FROM coin_prices WHERE coin_id = $1 ORDER BY valid_from DESC LIMIT 1",
        &[&coin_id],
    )? {
        Some(r) => r.get(0),
        None => return Err(AppError::Input(InputError::InvalidName)),
    };

    let total_cents = amount
        .checked_mul(price)
        .map(|v| v / 100_000_000)
        .ok_or(AppError::Input(InputError::NegativeBalance))?;

    let updated = tx.execute(
        "UPDATE users SET balance = balance - $1 WHERE id = $2 AND balance >= $1",
        &[&total_cents, &user_id],
    )?;
    if updated == 0 {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    tx.execute(
        "INSERT INTO user_coins (user_id, coin_id, amount)
         VALUES ($1, $2, $3)
         ON CONFLICT (user_id, coin_id)
         DO UPDATE SET amount = user_coins.amount + EXCLUDED.amount",
        &[&user_id, &coin_id, &amount],
    )?;

    tx.execute(
        "INSERT INTO trade_transactions (type, amount, price, total_cents, user_id, coin_id)
         VALUES ('buy'::trade_type, $1, $2, $3, $4, $5)",
        &[&amount, &price, &total_cents, &user_id, &coin_id],
    )?;

    tx.commit()?;
    Ok(total_cents)
}