// Run with "cargo test -- --ignored" against the team's local Postgres.
// Everything is temporary. No application tables are read or written.
use super::*;
use crate::error::AppError;
use postgres::NoTls;

fn isolated_db() -> Result<Client, AppError> {
    let mut db = Client::connect(
        "host=localhost port=5433 user=user password=password dbname=cryptosim",
        NoTls,
    )?;
    db.batch_execute(
        "
        CREATE TEMP TABLE market_test_session (id int);
        SET search_path TO pg_temp;
        SET TIME ZONE 'Etc/GMT-1';",
    )?;
    db.batch_execute(include_str!("../../sql/schema.sql"))?;
    Ok(db)
}

fn check(ok: bool, message: &'static str) -> Result<(), AppError> {
    if ok {
        Ok(())
    } else {
        Err(AppError::Market(message))
    }
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn network_counts_and_order() -> Result<(), AppError> {
    let mut db = isolated_db()?;
    check(networks(&mut db)?.is_empty(), "Expected an empty market")?;
    add_network(&mut db, "Willow", "WIL", false)?;
    add_network(&mut db, "Aurora", "AUR", true)?;
    db.batch_execute("INSERT INTO coins(label,code,network_id,delisted_at)
       SELECT v.label,v.code,n.id,CASE WHEN v.retired THEN now() END
       FROM networks n CROSS JOIN (VALUES ('Sun','SUN',false),('Moon','MOON',false),('Comet','CMT',true))
       AS v(label,code,retired) WHERE n.code='AUR'")?;
    let rows = networks(&mut db)?;
    check(
        matches!(rows.as_slice(),[a,b] if a.code=="AUR" && a.active==2 && a.delisted==1 &&
          b.code=="WIL" && b.active==0 && b.delisted==0),
        "Incorrect order or network counts",
    )
}

fn seed_coin(db: &mut Client) -> Result<i64, AppError> {
    add_network(db, "Aurora", "AUR", true)?;
    let rows = networks(db)?;
    let n = rows.first().ok_or(AppError::Market("Missing network"))?;
    add_coin(db, "Sunrise", "SUN", n.id, 100_000_000)?;
    Ok(n.id)
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn initial_price_and_constraints() -> Result<(), AppError> {
    let mut client = isolated_db()?;
    let db = &mut client;
    let network = seed_coin(db)?;
    check(
        add_coin(db, "Sunrise", "ABC", network, 1).is_err(),
        "Duplicate name accepted",
    )?;
    check(
        add_coin(db, "Other", "SUN", network, 1).is_err(),
        "Duplicate symbol accepted",
    )?;
    check(
        add_coin(db, "Missing", "NEW", -1, 100).is_err(),
        "Accepted a missing network",
    )?;
    check(
        add_coin(db, "Invalid", "INV", network, 0).is_err(),
        "Accepted a zero initial price",
    )?;

    let valid: bool = db
        .query_one(
            "SELECT count(*)=1 AND bool_and(c.code='SUN' AND c.delisted_at IS NULL
          AND p.price=100000000 AND p.valid_from=c.created_at)
         FROM coins c LEFT JOIN coin_prices p ON p.coin_id=c.id",
            &[],
        )?
        .try_get(0)?;
    check(valid, "Wrong initial price or status")
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn search_and_filter() -> Result<(), AppError> {
    let mut client = isolated_db()?;
    let db = &mut client;
    let network = seed_coin(db)?;
    let all = coins(db, "RiSe", Some(network), Some(true))?;
    let c = all.first().ok_or(AppError::Market("No matching coin"))?;
    check(
        c.price == 100_000_000 && c.code == "SUN",
        "Incorrect initial price",
    )?;
    check(
        coins(db, "%", None, None)?.is_empty(),
        "Wildcard search was not literal",
    )?;
    check(
        coins(db, "su", None, Some(true))?.len() == 1,
        "Symbol search failed",
    )?;
    check(
        coins(db, "", Some(-1), None)?.is_empty(),
        "Network filter failed",
    )?;

    check(
        coins(db, "", None, Some(false))?.is_empty(),
        "Active coin appeared in delisted list",
    )
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn price_history() -> Result<(), AppError> {
    let mut db = isolated_db()?;
    seed_coin(&mut db)?;
    let items = coins(&mut db, "SUN", None, Some(true))?;
    let id = items.first().ok_or(AppError::Market("Coin missing"))?.id;
    check(set_price(&mut db, id, 0).is_err(), "Invalid price accepted")?;
    set_price(&mut db, id, 123_456_789)?;
    let rows = coins(&mut db, "SUN", None, None)?;
    check(
        rows.first().is_some_and(|c| c.price == 123_456_789),
        "Wrong current price",
    )?;
    db.execute(
        "UPDATE coins SET delisted_at=clock_timestamp() WHERE id=$1",
        &[&id],
    )?;
    check(
        set_price(&mut db, id, 50).is_err(),
        "Price changed after delisting",
    )?;
    let valid: bool = db
        .query_one(
            "SELECT count(*)=2 AND min(price)=100000000 AND max(price)=123456789
         FROM coin_prices WHERE coin_id=$1",
            &[&id],
        )?
        .try_get(0)?;
    check(valid, "Price history changed")
}

fn fixture(db: &mut Client) -> Result<i64, AppError> {
    seed_coin(db)?;
    let items = coins(db, "SUN", None, Some(true))?;
    let c = items.first().ok_or(AppError::Market("Coin missing"))?;
    set_price(db, c.id, 1_234_567_890)?;
    db.batch_execute(
        "INSERT INTO users(name,balance) VALUES ('Ada',100),('Lin',200);
        INSERT INTO user_coins(user_id,coin_id,amount)
        SELECT u.id,c.id,CASE WHEN u.name='Ada' THEN 150000000 ELSE 1 END
        FROM users u CROSS JOIN coins c;",
    )?;
    Ok(c.id)
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn market_lifecycle() -> Result<(), AppError> {
    let mut db = isolated_db()?;
    let id = fixture(&mut db)?;
    check(delist(&mut db, id)? == 2, "Expected two buy-backs")?;
    check(delist(&mut db, id).is_err(), "Double delisting succeeded")?;
    check(
        set_price(&mut db, id, 1).is_err(),
        "Changed a delisted price",
    )?;
    let items = coins(&mut db, "sun", None, Some(false))?;
    check(
        items.first().is_some_and(|c| c.price == 1_234_567_890),
        "Missing final price",
    )?;
    check(
        networks(&mut db)?
            .first()
            .is_some_and(|n| n.active == 0 && n.delisted == 1),
        "Incorrect counts",
    )?;
    let ok: bool = db
        .query_one(
            "SELECT
        (SELECT count(*) FROM coin_prices)=2
        AND (SELECT balance FROM users WHERE name='Ada')=1951
        AND (SELECT balance FROM users WHERE name='Lin')=200
        AND (SELECT count(*) FROM user_coins)=0
        AND (SELECT count(*) FROM trade_transactions WHERE type='buy_back' AND price=1234567890)=2
        AND (SELECT sum(total_cents) FROM trade_transactions)=1851",
            &[],
        )?
        .try_get(0)?;
    check(ok, "Incorrect payouts, holdings or transaction history")
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn second_owner_failure_rolls_back_everything() -> Result<(), AppError> {
    let mut db = isolated_db()?;
    let id = fixture(&mut db)?;
    db.batch_execute("UPDATE users SET balance=9223372036854775807 WHERE name='Lin';
        UPDATE user_coins SET amount=100000000 WHERE user_id=(SELECT id FROM users WHERE name='Lin');")?;
    check(delist(&mut db, id).is_err(), "Expected payout overflow")?;
    let ok: bool = db
        .query_one(
            "SELECT
        (SELECT balance FROM users WHERE name='Ada')=100
        AND (SELECT count(*) FROM user_coins)=2
        AND (SELECT count(*) FROM trade_transactions)=0
        AND (SELECT count(*) FROM coins WHERE delisted_at IS NULL)=1",
            &[],
        )?
        .try_get(0)?;
    check(ok, "A failed delisting changed data")
}
