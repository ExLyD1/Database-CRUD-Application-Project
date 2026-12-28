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
