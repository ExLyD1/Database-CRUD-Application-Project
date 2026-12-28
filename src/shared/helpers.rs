// Store the digits as an integer. For example, 1.2 becomes 120 cents or 120000000 price units.
pub fn parse_eur(text: &str, decimal_places: usize) -> Option<i64> {
    let (whole, fraction) = match text.split_once('.') {
        Some((_, "")) => return None,
        Some(parts) => parts,
        None => (text, ""),
    };

    if whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if fraction.len() > decimal_places || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    let mut digits = whole.to_string();
    digits.push_str(fraction);
    for _ in fraction.len()..decimal_places {
        digits.push('0');
    }

    let amount = digits.parse::<i64>().ok()?;
    if amount <= 0 {
        return None;
    }
    Some(amount)
}

pub fn format_price(price: i64) -> String {
    let whole = price / 100_000_000;
    let fraction = price % 100_000_000;
    let text = format!("{whole}.{fraction:08}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}
