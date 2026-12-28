use crate::error::AppError;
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
