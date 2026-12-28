use super::*;

#[test]
fn network_and_coin_names() {
    assert!(validate_label("Bitcoin Cash").is_ok());
    assert!(validate_label("  ").is_err());
    assert!(validate_label("Foo\tBar").is_err());
}

#[test]
fn network_and_coin_codes() {
    assert!(validate_code("AU").is_ok());
    assert!(validate_code("ABCDEF").is_ok());
    for code in ["", "A", "ABCDEFG", "btc", "BT1", "ÄB", "US D"] {
        assert!(validate_code(code).is_err());
    }
}

#[test]
fn rounds_each_buy_back_down_to_cents() -> Result<(), AppError> {
    assert_eq!(calculate_buy_back_cents(100_000_000, 100_999_999)?, 100);
    assert_eq!(calculate_buy_back_cents(1, 1)?, 0);
    assert_eq!(calculate_buy_back_cents(50_000_000, 200_000_000)?, 100);
    assert_eq!(calculate_buy_back_cents(150_000_000, 1_234_567_890)?, 1851);
    assert!(calculate_buy_back_cents(i64::MAX, i64::MAX).is_err());
    Ok(())
}
