use crate::error::{AppError, MarketError};
use crate::model::{ConsensusType, Network};
use postgres::GenericClient;

pub fn insert_network<T: GenericClient>(
    client: &mut T,
    label: &str,
    code: &str,
    consensus: &str,
) -> Result<(), AppError> {
    client.execute(
        "INSERT INTO networks (label, code, consensus) VALUES ($1, $2, $3::text::consensus_type)",
        &[&label, &code, &consensus],
    )?;
    Ok(())
}

pub fn get_networks<T: GenericClient>(client: &mut T) -> Result<Vec<Network>, AppError> {
    let rows = client.query(
        "SELECT n.id, n.code, n.label, n.consensus::text, n.created_at::text,
                COUNT(c.id) FILTER (WHERE c.delisted_at IS NULL) AS active_coin_count,
                COUNT(c.id) FILTER (WHERE c.delisted_at IS NOT NULL) AS delisted_coin_count
         FROM networks n
         LEFT JOIN coins c ON c.network_id = n.id
         GROUP BY n.id
         ORDER BY n.label",
        &[],
    )?;

    let mut networks = Vec::new();
    for row in rows {
        let consensus: &str = row.try_get("consensus")?;
        let consensus = match consensus {
            "proof_of_stake" => ConsensusType::ProofOfStake,
            "proof_of_work" => ConsensusType::ProofOfWork,
            _ => return Err(AppError::Market(MarketError::UnknownConsensus)),
        };
        networks.push(Network {
            id: row.try_get("id")?,
            label: row.try_get("label")?,
            code: row.try_get("code")?,
            consensus,
            active_coin_count: row.try_get("active_coin_count")?,
            delisted_coin_count: row.try_get("delisted_coin_count")?,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(networks)
}
