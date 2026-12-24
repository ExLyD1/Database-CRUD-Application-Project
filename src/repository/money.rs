use postgres::GenericClient;
use crate::model::MoneyOperation;
use crate::error::AppError;

pub fn insert_money_transaction( db: &mut impl GenericClient, user_id: i64, operation: &MoneyOperation, sum: i64,
) -> Result<(), AppError> {
    db.execute("INSERT INTO money_transaction (type, amount, user_id) VALUES ($1::text::money_type, $2, $3)", &[&operation.as_str(), &sum, &user_id])?;

    Ok(())
}