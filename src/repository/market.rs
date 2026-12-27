use crate::{
    error::AppError,
    model::{Coin, ConsensusType, Network},
};
use postgres::GenericClient;

pub fn networks(db: &mut impl GenericClient) -> Result<Vec<Network>, AppError> {
    let rows = db.query(
        "
        SELECT n.id,n.code,n.label,n.consensus::text AS consensus, n.created_at::text AS created_at,
               count(c.id) FILTER(WHERE c.delisted_at IS NULL) AS active,
               count(c.id) FILTER(WHERE c.delisted_at IS NOT NULL) AS delisted
        FROM networks n LEFT JOIN coins c ON c.network_id=n.id
        GROUP BY n.id ORDER BY n.label",
        &[],
    )?;
    rows.into_iter()
        .map(|r| {
            Ok(Network {
                id: r.try_get("id")?,
                code: r.try_get("code")?,
                label: r.try_get("label")?,
                created_at: r.try_get("created_at")?,
                consensus: match r.try_get::<_, &str>("consensus")? {
                    "proof_of_stake" => ConsensusType::ProofOfStake,
                    "proof_of_work" => ConsensusType::ProofOfWork,
                    _ => return Err(AppError::Market("Unknown network consensus type.")),
                },
                active: r.try_get("active")?,
                delisted: r.try_get("delisted")?,
            })
        })
        .collect()
}

pub fn insert_network(
    db: &mut impl GenericClient,
    label: &str,
    code: &str,
    consensus: &str,
) -> Result<(), AppError> {
    db.execute(
        "INSERT INTO networks(label,code,consensus) VALUES($1,$2,$3::text::consensus_type)",
        &[&label, &code, &consensus],
    )?;
    Ok(())
}

pub fn insert_coin(
    db: &mut impl GenericClient,
    label: &str,
    code: &str,
    network: i64,
    price: i64,
) -> Result<(), AppError> {
    db.execute(
        "WITH added AS (
          INSERT INTO coins(label,code,network_id) VALUES ($1,$2,$3) RETURNING id,created_at
        )
        INSERT INTO coin_prices(coin_id,price,valid_from) SELECT id,$4::bigint,created_at FROM added",
        &[&label, &code, &network, &price],
    )?;
    Ok(())
}

pub fn coins(
    db: &mut impl GenericClient,
    search: &str,
    network: Option<i64>,
    active: Option<bool>,
) -> Result<Vec<Coin>, AppError> {
    let rows = db.query(
        "SELECT c.id,c.code,c.label,n.code AS network,c.delisted_at IS NULL AS active,
               (SELECT price FROM coin_prices WHERE coin_id=c.id ORDER BY valid_from DESC LIMIT 1) AS price
        FROM coins c JOIN networks n ON n.id=c.network_id
        WHERE (strpos(lower(c.code),lower($1))>0 OR strpos(lower(c.label),lower($1))>0)
          AND ($2::bigint IS NULL OR n.id=$2)
          AND ($3::boolean IS NULL OR (c.delisted_at IS NULL)=$3)
        ORDER BY c.label",
        &[&search, &network, &active],
    )?;
    rows.into_iter()
        .map(|r| {
            Ok(Coin {
                id: r.try_get("id")?,
                code: r.try_get("code")?,
                label: r.try_get("label")?,
                network: r.try_get("network")?,
                active: r.try_get("active")?,
                price: r.try_get("price")?,
            })
        })
        .collect()
}

// Each price change, trade and delisting takes this same lock first.
// Read the price in a separate statement to see changes committed while waiting.
pub fn lock_active(db: &mut impl GenericClient, id: i64) -> Result<(), AppError> {
    if db
        .query_opt(
            "SELECT id FROM coins WHERE id=$1 AND delisted_at IS NULL FOR UPDATE",
            &[&id],
        )?
        .is_none()
    {
        return Err(AppError::Market("This coin is no longer active."));
    }
    Ok(())
}

pub fn latest_price(db: &mut impl GenericClient, id: i64) -> Result<i64, AppError> {
    Ok(db
        .query_one(
            "SELECT price FROM coin_prices WHERE coin_id=$1 ORDER BY valid_from DESC LIMIT 1",
            &[&id],
        )?
        .try_get("price")?)
}

pub fn insert_price(db: &mut impl GenericClient, id: i64, price: i64) -> Result<(), AppError> {
    db.execute(
        "INSERT INTO coin_prices(coin_id,price,valid_from) VALUES($1,$2,clock_timestamp())",
        &[&id, &price],
    )?;
    Ok(())
}

pub fn mark_delisted(db: &mut impl GenericClient, id: i64) -> Result<(), AppError> {
    db.execute(
        "UPDATE coins SET delisted_at=clock_timestamp() WHERE id=$1",
        &[&id],
    )?;
    Ok(())
}

// Lock owners in a consistent order, including when two coins share owners.
pub fn owners(db: &mut impl GenericClient, coin_id: i64) -> Result<Vec<(i64, i64)>, AppError> {
    let rows = db.query(
        "SELECT user_id,amount FROM user_coins WHERE coin_id=$1 ORDER BY user_id FOR UPDATE",
        &[&coin_id],
    )?;
    rows.into_iter()
        .map(|row| Ok((row.try_get("user_id")?, row.try_get("amount")?)))
        .collect()
}

pub struct BuyBack {
    pub user_id: i64,
    pub coin_id: i64,
    pub amount: i64,
    pub price: i64,
    pub cents: i64,
}

pub fn buy_back(tx: &mut postgres::Transaction<'_>, b: &BuyBack) -> Result<(), AppError> {
    // Credit the current balance so a concurrent deposit cannot be overwritten.
    tx.execute(
        "UPDATE users SET balance=balance+$1 WHERE id=$2",
        &[&b.cents, &b.user_id],
    )?;
    tx.execute(
        "INSERT INTO trade_transactions(type,user_id,coin_id,amount,price,total_cents,created_at)
          VALUES('buy_back',$1,$2,$3,$4,$5,clock_timestamp())",
        &[&b.user_id, &b.coin_id, &b.amount, &b.price, &b.cents],
    )?;
    let removed = tx.execute(
        "DELETE FROM user_coins WHERE user_id=$1 AND coin_id=$2 AND amount=$3",
        &[&b.user_id, &b.coin_id, &b.amount],
    )?;
    if removed != 1 {
        return Err(AppError::Market(
            "A holding changed. No buy-backs were committed.",
        ));
    }
    Ok(())
}
