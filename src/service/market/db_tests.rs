use super::*;

// Each connection gets its own temporary tables. Closing it removes the test data.
fn test_db() -> Result<Client, AppError> {
    let mut client = crate::db::connect()?;
    client.batch_execute("CREATE TEMP TABLE test_session (id int); SET search_path TO pg_temp;")?;
    client.batch_execute(include_str!("../../sql/schema.sql"))?;
    Ok(client)
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn add_network_and_reject_duplicates() -> Result<(), AppError> {
    let mut client = test_db()?;
    add_network(&mut client, "Aurora", "AUR", true)?;
    add_network(&mut client, "Granite", "GRA", false)?;
    for (label, code) in [("Aurora", "DUP"), ("Other", "GRA")] {
        assert!(matches!(
            add_network(&mut client, label, code, true),
            Err(AppError::Input(InputError::LabelOrCodeTaken))
        ));
    }
    let rows = client.query(
        "SELECT label, code, consensus::text FROM networks ORDER BY label",
        &[],
    )?;
    assert_eq!(rows.len(), 2);
    for row in rows {
        let label: String = row.try_get("label")?;
        let code: String = row.try_get("code")?;
        let consensus: String = row.try_get("consensus")?;
        if label == "Aurora" {
            assert_eq!(code, "AUR");
            assert_eq!(consensus, "proof_of_stake");
        } else {
            assert_eq!(label, "Granite");
            assert_eq!(code, "GRA");
            assert_eq!(consensus, "proof_of_work");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn network_counts_and_order() -> Result<(), AppError> {
    let mut client = test_db()?;
    assert!(list_networks(&mut client)?.is_empty());
    add_network(&mut client, "Willow", "WIL", false)?;
    add_network(&mut client, "Aurora", "AUR", true)?;
    let row = client.query_one("SELECT id FROM networks WHERE code = 'AUR'", &[])?;
    let id: i64 = row.try_get("id")?;
    client.execute("INSERT INTO coins (label, code, network_id, delisted_at)
                    VALUES ('Sun', 'SUN', $1, NULL), ('Moon', 'MOON', $1, NULL), ('Comet', 'CMT', $1, now())", &[&id])?;

    let networks = list_networks(&mut client)?;
    let mut counts = Vec::new();
    for network in networks {
        counts.push((
            network.code,
            network.active_coin_count,
            network.delisted_coin_count,
        ));
    }
    assert_eq!(
        counts,
        vec![("AUR".to_string(), 2, 1), ("WIL".to_string(), 0, 0)]
    );
    Ok(())
}

fn create_test_coin(client: &mut Client) -> Result<i64, AppError> {
    add_network(client, "Aurora", "AUR", true)?;
    let row = client.query_one("SELECT id FROM networks WHERE code = 'AUR'", &[])?;
    let network_id = row.try_get("id")?;
    add_coin(client, "Sunrise", "SUN", network_id, 100_000_000)?;
    Ok(network_id)
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn initial_price_and_constraints() -> Result<(), AppError> {
    let mut client = test_db()?;
    let network = create_test_coin(&mut client)?;
    assert!(add_coin(&mut client, "Sunrise", "ABC", network, 1).is_err());
    assert!(add_coin(&mut client, "Moon", "SUN", network, 1).is_err());
    assert!(matches!(
        add_coin(&mut client, "Missing", "NEW", -1, 100),
        Err(AppError::Input(InputError::NetworkNotFound))
    ));
    assert!(add_coin(&mut client, "Invalid", "INV", network, 0).is_err());

    let row = client.query_one(
        "SELECT c.code, c.delisted_at IS NULL AS active, p.price, p.valid_from = c.created_at AS same_time
         FROM coins c LEFT JOIN coin_prices p ON p.coin_id = c.id", &[])?;
    assert_eq!(row.try_get::<_, &str>("code")?, "SUN");
    assert!(row.try_get::<_, bool>("active")?);
    assert_eq!(row.try_get::<_, i64>("price")?, 100_000_000);
    assert!(row.try_get::<_, bool>("same_time")?);
    Ok(())
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn search_and_filter() -> Result<(), AppError> {
    let mut client = test_db()?;
    let network = create_test_coin(&mut client)?;
    let coins = list_coins(&mut client, "RiSe", Some(network), Some(true))?;
    assert_eq!(coins.len(), 1);
    for coin in coins {
        assert_eq!(coin.code, "SUN");
        assert_eq!(coin.price, 100_000_000);
    }
    assert!(list_coins(&mut client, "%", None, None)?.is_empty());
    assert_eq!(list_coins(&mut client, "su", None, Some(true))?.len(), 1);
    assert!(list_coins(&mut client, "", Some(-1), None)?.is_empty());
    assert!(list_coins(&mut client, "", None, Some(false))?.is_empty());
    Ok(())
}

fn test_coin_id(client: &mut Client) -> Result<i64, AppError> {
    let row = client.query_one("SELECT id FROM coins WHERE code = 'SUN'", &[])?;
    Ok(row.try_get("id")?)
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn price_history() -> Result<(), AppError> {
    let mut client = test_db()?;
    create_test_coin(&mut client)?;
    let id = test_coin_id(&mut client)?;
    assert!(set_price(&mut client, id, 0).is_err());
    set_price(&mut client, id, 123_456_789)?;
    let coins = list_coins(&mut client, "SUN", None, None)?;
    assert_eq!(coins.first().map(|coin| coin.price), Some(123_456_789));

    client.execute("UPDATE coins SET delisted_at = now() WHERE id = $1", &[&id])?;
    assert!(set_price(&mut client, id, 50).is_err());

    let rows = client.query(
        "SELECT price FROM coin_prices WHERE coin_id = $1 ORDER BY valid_from",
        &[&id],
    )?;
    let mut prices: Vec<i64> = Vec::new();
    for row in rows {
        prices.push(row.try_get("price")?);
    }
    assert_eq!(prices, vec![100_000_000, 123_456_789]);
    Ok(())
}

fn create_two_holdings(client: &mut Client) -> Result<i64, AppError> {
    create_test_coin(client)?;
    let id = test_coin_id(client)?;
    set_price(client, id, 1_234_567_890)?;
    client.batch_execute(
        "INSERT INTO users (name, balance) VALUES ('Ada', 100), ('Lin', 200);
         INSERT INTO user_coins (user_id, coin_id, amount)
         SELECT id, (SELECT id FROM coins WHERE code = 'SUN'), 150000000 FROM users WHERE name = 'Ada';
         INSERT INTO user_coins (user_id, coin_id, amount)
         SELECT id, (SELECT id FROM coins WHERE code = 'SUN'), 1 FROM users WHERE name = 'Lin';")?;
    Ok(id)
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn delist_and_buy_back_all_holdings() -> Result<(), AppError> {
    let mut client = test_db()?;
    let id = create_two_holdings(&mut client)?;
    assert_eq!(delist_coin(&mut client, id)?, 2);
    assert!(delist_coin(&mut client, id).is_err());
    assert!(set_price(&mut client, id, 1).is_err());

    let coins = list_coins(&mut client, "sun", None, Some(false))?;
    assert_eq!(coins.first().map(|coin| coin.price), Some(1_234_567_890));
    let networks = list_networks(&mut client)?;
    assert_eq!(networks.len(), 1);
    for network in networks {
        assert_eq!(network.active_coin_count, 0);
        assert_eq!(network.delisted_coin_count, 1);
    }

    assert!(get_coin_holdings(&mut client, id)?.is_empty());
    assert!(
        client
            .query("SELECT id FROM money_transactions", &[])?
            .is_empty()
    );
    let prices = client.query("SELECT price FROM coin_prices", &[])?;
    assert_eq!(prices.len(), 2);
    let rows = client.query(
        "SELECT u.name, u.balance, t.total_cents FROM users u
         JOIN trade_transactions t ON t.user_id = u.id
         WHERE t.type = 'buy_back' AND t.coin_id = $1 AND t.price = 1234567890
         ORDER BY u.name",
        &[&id],
    )?;
    let mut payments: Vec<(String, i64, i64)> = Vec::new();
    for row in rows {
        payments.push((
            row.try_get("name")?,
            row.try_get("balance")?,
            row.try_get("total_cents")?,
        ));
    }
    assert_eq!(
        payments,
        vec![("Ada".to_string(), 1951, 1851), ("Lin".to_string(), 200, 0)]
    );
    Ok(())
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn second_owner_failure_rolls_back_everything() -> Result<(), AppError> {
    let mut client = test_db()?;
    let id = create_two_holdings(&mut client)?;
    // The first payout succeeds. Adding even one cent to Lin's balance would overflow.
    client.execute(
        "UPDATE users SET balance = $1 WHERE name = 'Lin'",
        &[&i64::MAX],
    )?;
    client.execute("UPDATE user_coins SET amount = 100000000 WHERE user_id = (SELECT id FROM users WHERE name = 'Lin')", &[])?;
    assert!(matches!(
        delist_coin(&mut client, id),
        Err(AppError::Input(InputError::AmountOutOfRange))
    ));

    let ada = client.query_one("SELECT balance FROM users WHERE name = 'Ada'", &[])?;
    assert_eq!(ada.try_get::<_, i64>("balance")?, 100);
    assert_eq!(get_coin_holdings(&mut client, id)?.len(), 2);
    assert!(
        client
            .query("SELECT id FROM trade_transactions", &[])?
            .is_empty()
    );
    assert_eq!(list_coins(&mut client, "", None, Some(true))?.len(), 1);
    Ok(())
}

#[test]
#[ignore = "requires local PostgreSQL"]
fn delist_coin_without_owners() -> Result<(), AppError> {
    let mut client = test_db()?;
    create_test_coin(&mut client)?;
    let id = test_coin_id(&mut client)?;
    assert_eq!(delist_coin(&mut client, id)?, 0);
    assert!(list_coins(&mut client, "", None, Some(true))?.is_empty());
    Ok(())
}
