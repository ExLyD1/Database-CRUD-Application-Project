use postgres::{Client, IsolationLevel};
use crate::error::{AppError, BalanceError};
use crate::model::{Portfolio};
use crate::repository::portfolio::{list_portfolio};
use crate::repository::account::{find_user_by_id};

pub fn view_portfolio(client: &mut Client, user_id: i64) -> Result<Option<Portfolio>, AppError> {
    let mut tx = client.build_transaction().isolation_level(IsolationLevel::RepeatableRead).read_only(true).start()?;

    let Some(user) = find_user_by_id(&mut tx, user_id)? else { return Ok(None); };
    let portfolio_entries = list_portfolio(&mut tx, user_id)?;

    let mut coins_value: i64 = 0;
    for entry in &portfolio_entries {
        coins_value = match coins_value.checked_add(entry.value_cents) {
            Some(v) => v,
            None => return Err(AppError::Balance(BalanceError::TooMuchMoney)),
        };
    }

    let total_cents = match coins_value.checked_add(user.balance) {
    Some(v) => v,
    None => return Err(AppError::Balance(BalanceError::TooMuchMoney)),
};

    let portfolio = Portfolio {
        balance_cents: user.balance,
        entries: portfolio_entries,
        total_cents,
    };

    tx.commit()?;
    Ok(Some(portfolio))
}