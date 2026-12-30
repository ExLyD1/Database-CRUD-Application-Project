use postgres::GenericClient;
use crate::model::{MoneyOperation, HistoryEntry, HistoryFilter};
use crate::error::AppError;

pub fn insert_money_transaction(db: &mut impl GenericClient, user_id: i64, operation: MoneyOperation, sum: i64,
) -> Result<(), AppError> {
    db.execute("INSERT INTO money_transactions (type, amount, user_id) VALUES ($1::text::money_type, $2, $3)", &[&operation.as_str(), &sum, &user_id])?;

    Ok(())
}

pub fn list_money_history<T: GenericClient>(client: &mut T, user_id: i64, filter: HistoryFilter) -> Result<Vec<HistoryEntry>, AppError> {

    let HistoryFilter { kind, from, to } = filter;
    let kind_text = kind.map(|k| k.as_str());
    let rows = client.query("
    SELECT to_char(created_at, 'YYYY-MM-DD HH24:MI') AS created_at, type::text AS type, CASE WHEN type = 'deposit' THEN amount ELSE -amount END AS change
    FROM money_transactions
    WHERE user_id = $1
        AND ($2::text IS NULL OR type = $2::text::money_type)
        AND ($3::text IS NULL OR created_at >= $3::text::date)
        AND ($4::text IS NULL OR created_at < $4::text::date + 1)
    ORDER BY money_transactions.created_at DESC, id DESC", &[&user_id, &kind_text, &from, &to ])?;
    
    let mut result = Vec::new();
    for row in rows {
        result.push(HistoryEntry {
            kind: row.try_get("type")?,
            balance_change_cents: row.try_get("change")?,
            created_at: row.try_get("created_at")?,
        });
    }

    Ok(result)
}