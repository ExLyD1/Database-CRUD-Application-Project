// PostgreSQL stores cents and 10^-8 coin/price units as BIGINT.
// Parse the two parts separately to avoid binary floating point.
pub fn parse_price(text: &str) -> Option<i64> {
    let places = 8_u32;
    let (whole, fraction) = match text.split_once('.') {
        Some((_, "")) => return None,
        Some(parts) => parts,
        None => (text, ""),
    };
    if whole.is_empty()
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let padding = places.checked_sub(u32::try_from(fraction.len()).ok()?)?;
    let base = whole
        .parse::<i64>()
        .ok()?
        .checked_mul(10_i64.checked_pow(places)?)?;
    let digits = if fraction.is_empty() {
        0
    } else {
        fraction.parse::<i64>().ok()?
    };
    let units = base.checked_add(digits.checked_mul(10_i64.checked_pow(padding)?)?)?;
    (units > 0).then_some(units)
}

pub fn format_price(units: i64) -> String {
    let n = units.unsigned_abs();
    let sign = if units < 0 { "-" } else { "" };
    let value = format!("{sign}{}.{:08}", n / 100_000_000, n % 100_000_000);
    value.trim_end_matches('0').trim_end_matches('.').to_owned()
}

// 8 decimals for quantity + 8 for price, minus the 2 decimals kept for cents.
// For positive operands, integer division rounds down. A sub-cent payout is zero.
pub(super) fn payout(amount: i64, price: i64) -> Option<i64> {
    if amount <= 0 || price <= 0 {
        return None;
    }
    let product = i128::from(amount) * i128::from(price);
    i64::try_from(product / 100_000_000_000_000).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_eight_places() {
        assert_eq!(parse_price("1.2"), Some(120_000_000));
        assert_eq!(parse_price("0.00000001"), Some(1));
        assert_eq!(parse_price("92233720368.54775807"), Some(i64::MAX));
        assert_eq!(parse_price("92233720368.54775808"), None);
    }
    #[test]
    fn rejects_invalid_prices() {
        for x in [
            "0",
            "-5",
            "1.",
            ".5",
            "+3",
            "1.000000001",
            "1e4",
            "1.2.0",
            "€",
            "NaN",
            "0.00",
            "",
        ] {
            assert_eq!(parse_price(x), None, "{x}");
        }
    }
    #[test]
    fn floors_each_payout_to_cents() {
        assert_eq!(payout(100_000_000, 100_999_999), Some(100));
        assert_eq!(payout(1, 1), Some(0));
        assert_eq!(payout(50_000_000, 200_000_000), Some(100));
        assert_eq!(payout(150_000_000, 1_234_567_890), Some(1851));
        assert_eq!(payout(i64::MAX, i64::MAX), None);
    }
    #[test]
    fn display_round_trip() {
        for x in [1, 10, 123456789, 100000000, i64::MAX] {
            assert_eq!(parse_price(&format_price(x)), Some(x));
        }
    }
}
