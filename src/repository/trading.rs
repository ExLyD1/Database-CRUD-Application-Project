use crate::error::AppError;
use postgres::GenericClient;

pub fn is_coin_active<C: GenericClient>(
    client: &mut C,
    coin_id: i64,
) -> Result<Option<bool>, AppError> {
    let row = client.query_opt(
        "SELECT delisted_at IS NULL FROM coins WHERE id = $1",
        &[&coin_id],
    )?;

    match row {
        Some(r) => {
            let active: bool = r.try_get(0)?;
            Ok(Some(active))
        }
        None => Ok(None),
    }
}

pub fn get_latest_coin_price<C: GenericClient>(
    client: &mut C,
    coin_id: i64,
) -> Result<Option<i64>, AppError> {
    let row = client.query_opt(
        "SELECT price FROM coin_prices WHERE coin_id = $1 AND valid_from <= NOW() ORDER BY valid_from DESC LIMIT 1",
        &[&coin_id],
    )?;

    match row {
        Some(r) => {
            let price: i64 = r.try_get(0)?;
            Ok(Some(price))
        }
        None => Ok(None),
    }
}

pub fn deduct_user_balance<C: GenericClient>(
    client: &mut C,
    user_id: i64,
    amount_cents: i64,
) -> Result<bool, AppError> {
    let updated = client.execute(
        "UPDATE users SET balance = balance - $1 WHERE id = $2 AND balance >= $1",
        &[&amount_cents, &user_id],
    )?;
    Ok(updated > 0)
}

pub fn credit_user_balance<C: GenericClient>(
    client: &mut C,
    user_id: i64,
    amount_cents: i64,
) -> Result<Option<i64>, AppError> {
    let row = client.query_opt(
        "UPDATE users SET balance = balance + $1 WHERE id = $2 RETURNING balance",
        &[&amount_cents, &user_id],
    )?;

    match row {
        Some(r) => {
            let new_balance: i64 = r.try_get(0)?;
            Ok(Some(new_balance))
        }
        None => Ok(None),
    }
}

pub fn add_user_coin<C: GenericClient>(
    client: &mut C,
    user_id: i64,
    coin_id: i64,
    amount: i64,
) -> Result<(), AppError> {
    client.execute(
        "INSERT INTO user_coins (user_id, coin_id, amount)
         VALUES ($1, $2, $3)
         ON CONFLICT (user_id, coin_id)
         DO UPDATE SET amount = user_coins.amount + EXCLUDED.amount",
        &[&user_id, &coin_id, &amount],
    )?;
    Ok(())
}

pub fn deduct_or_delete_user_coin<C: GenericClient>(
    client: &mut C,
    user_id: i64,
    coin_id: i64,
    amount: i64,
) -> Result<Option<i64>, AppError> {
    let current_row = client.query_opt(
        "SELECT amount FROM user_coins WHERE user_id = $1 AND coin_id = $2 FOR UPDATE",
        &[&user_id, &coin_id],
    )?;

    let owned = match current_row {
        Some(r) => {
            let v: i64 = r.try_get(0)?;
            v
        }
        None => return Ok(None),
    };

    if owned < amount {
        return Ok(None);
    }

    let remaining = owned - amount;
    if remaining == 0 {
        client.execute(
            "DELETE FROM user_coins WHERE user_id = $1 AND coin_id = $2",
            &[&user_id, &coin_id],
        )?;
        Ok(Some(0))
    } else {
        client.execute(
            "UPDATE user_coins SET amount = $1 WHERE user_id = $2 AND coin_id = $3",
            &[&remaining, &user_id, &coin_id],
        )?;
        Ok(Some(remaining))
    }
}

pub fn insert_trade_transaction<C: GenericClient>(
    client: &mut C,
    tx_type: &str,
    amount: i64,
    price: i64,
    total_cents: i64,
    user_id: i64,
    coin_id: i64,
) -> Result<(), AppError> {
    client.execute(
        "INSERT INTO trade_transactions (type, amount, price, total_cents, user_id, coin_id)
         VALUES ($1::text::trade_type, $2, $3, $4, $5, $6)",
        &[&tx_type, &amount, &price, &total_cents, &user_id, &coin_id],
    )?;
    Ok(())
}