use crate::{
    error::AppError,
    model::{Coin, Network},
    repository::market,
};
use postgres::Client;

mod value;
pub use value::{format_price, parse_price};

pub fn networks(db: &mut Client) -> Result<Vec<Network>, AppError> {
    market::networks(db)
}

fn validate(label: &str, code: &str) -> Result<(), AppError> {
    if label.trim().is_empty() || label.chars().any(char::is_control) {
        return Err(AppError::Market(
            "Enter a non-empty name without control characters.",
        ));
    }
    if !(2..=6).contains(&code.len()) || !code.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(AppError::Market(
            "Use 2 to 6 uppercase letters, for example BTC.",
        ));
    }
    Ok(())
}

pub fn add_network(db: &mut Client, label: &str, code: &str, stake: bool) -> Result<(), AppError> {
    validate(label, code)?;
    market::insert_network(
        db,
        label.trim(),
        code,
        if stake {
            "proof_of_stake"
        } else {
            "proof_of_work"
        },
    )
}

pub fn add_coin(
    db: &mut Client,
    label: &str,
    code: &str,
    network: i64,
    price: i64,
) -> Result<(), AppError> {
    validate(label, code)?;
    if price <= 0 {
        return Err(AppError::Market("Price must be positive."));
    }
    market::insert_coin(db, label.trim(), code, network, price)
}

pub fn coins(
    db: &mut Client,
    search: &str,
    network: Option<i64>,
    active: Option<bool>,
) -> Result<Vec<Coin>, AppError> {
    market::coins(db, search, network, active)
}

pub fn set_price(db: &mut Client, id: i64, price: i64) -> Result<(), AppError> {
    if price <= 0 {
        return Err(AppError::Market("Price must be positive."));
    }
    let mut tx = db.transaction()?;
    market::lock_active(&mut tx, id)?;
    market::insert_price(&mut tx, id, price)?;
    tx.commit()?;
    Ok(())
}

// The trading code must also lock the active coin before reading a price
// or changing any holdings. This makes the order of trades and delisting clear.
pub fn delist(db: &mut Client, id: i64) -> Result<usize, AppError> {
    let mut tx = db.transaction()?;
    market::lock_active(&mut tx, id)?;
    let price = market::latest_price(&mut tx, id)?;
    let owners = market::owners(&mut tx, id)?;
    for &(user_id, amount) in &owners {
        let cents = value::payout(amount, price)
            .ok_or(AppError::Market("Buy-back amount is out of range."))?;
        let payment = market::BuyBack {
            user_id,
            coin_id: id,
            amount,
            price,
            cents,
        };
        market::buy_back(&mut tx, &payment)?;
    }
    market::mark_delisted(&mut tx, id)?;
    tx.commit()?;
    Ok(owners.len())
}

#[cfg(test)]
mod tests {
    use super::validate;
    #[test]
    fn checks_names_and_codes() {
        assert!(validate("Aurora", "AU").is_ok());
        assert!(validate("Aurora", "ABCDEF").is_ok());
        for code in ["", "A", "ABCDEFG", "btc", "BT1", "ÄB", "US D"] {
            assert!(validate("Aurora", code).is_err());
        }
        assert!(validate("  ", "AA").is_err());
        assert!(validate("Foo\tBar", "AA").is_err());
    }
}

#[cfg(test)]
mod database_tests {
    use super::*;
    use crate::error::InputError;

    #[test]
    #[ignore = "requires the local PostgreSQL container"]
    fn add_network() -> Result<(), AppError> {
        let mut db = crate::db::connect()?;
        db.batch_execute(
            "CREATE TEMP TABLE market_test_session (id int); SET search_path TO pg_temp;",
        )?;
        db.batch_execute(include_str!("../sql/schema.sql"))?;

        super::add_network(&mut db, "Aurora", "AUR", true)?;
        super::add_network(&mut db, "Granite", "GRA", false)?;
        for (name, code) in [("Aurora", "DUP"), ("Other", "GRA")] {
            if !matches!(
                super::add_network(&mut db, name, code, true),
                Err(AppError::Input(InputError::NameTaken))
            ) {
                return Err(AppError::Market("Expected a duplicate network error."));
            }
        }
        let correct:bool=db.query_one(
            "SELECT count(*)=2
             AND count(*) FILTER (WHERE label='Aurora' AND code='AUR' AND consensus='proof_of_stake')=1
             AND count(*) FILTER (WHERE label='Granite' AND code='GRA' AND consensus='proof_of_work')=1
             FROM networks", &[])?.try_get(0)?;
        if !correct {
            return Err(AppError::Market("Incorrect network data."));
        }
        Ok(())
    }
}

#[cfg(test)]
mod db_tests;
