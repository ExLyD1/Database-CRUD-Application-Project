use super::helpers::{format_price, parse_eur};

#[test]
fn balances_use_cents() {
    assert_eq!(parse_eur("5", 2), Some(500));
    assert_eq!(parse_eur("1.2", 2), Some(120));
    assert_eq!(parse_eur("0.01", 2), Some(1));
    assert_eq!(parse_eur("0.001", 2), None);
    assert_eq!(parse_eur("92233720368547758.07", 2), Some(i64::MAX));
    assert_eq!(parse_eur("92233720368547758.08", 2), None);
}

#[test]
fn prices_allow_eight_decimal_places() {
    assert_eq!(parse_eur("1.2", 8), Some(120_000_000));
    assert_eq!(parse_eur("0.00000001", 8), Some(1));
    assert_eq!(parse_eur("92233720368.54775807", 8), Some(i64::MAX));
    assert_eq!(parse_eur("92233720368.54775808", 8), None);
    assert_eq!(parse_eur("1.000000001", 8), None);
}

#[test]
fn rejects_invalid_amounts() {
    for text in [
        "0", "-5", "1.", ".5", "+3", "1e4", "1.2.0", "€", "NaN", "0.00", "",
    ] {
        assert_eq!(parse_eur(text, 2), None);
        assert_eq!(parse_eur(text, 8), None);
    }
}

#[test]
fn format_and_read_prices() {
    assert_eq!(format_price(100_000_000), "1");
    assert_eq!(format_price(1), "0.00000001");
    for price in [1, 10, 123_456_789, 100_000_000, i64::MAX] {
        assert_eq!(parse_eur(&format_price(price), 8), Some(price));
    }
}
