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
