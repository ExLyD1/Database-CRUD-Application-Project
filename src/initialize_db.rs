use postgres::Client;
use crate::error::AppError;

const DB_SCHEMA: &str = include_str!("sql/schema.sql");

pub fn initialize_db(client: &mut Client) -> Result<(), AppError> {
    let row = client.query_one("SELECT count(*) FROM information_schema.tables WHERE table_schema = 'public'", &[])?;
    let table_count: i64 = row.get(0);

    if table_count == 0 {
        client.batch_execute(DB_SCHEMA)?;
    }

    Ok(())
}