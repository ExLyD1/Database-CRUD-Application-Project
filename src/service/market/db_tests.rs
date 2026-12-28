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
