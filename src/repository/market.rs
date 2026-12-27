use crate::error::AppError;
use postgres::GenericClient;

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
