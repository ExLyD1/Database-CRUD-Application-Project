use crate::{
    error::AppError,
    model::{ConsensusType, Network},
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
