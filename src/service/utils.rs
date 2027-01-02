pub fn parse_eur(text: &str) -> Option<i64> {

    let (whole, fraction) = match text.split_once(".") {
        Some((w, f)) => (w, f),
        None => (text, ""), 
    };

    if whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    if fraction.len() > 2 || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    if text.contains(".") && fraction.is_empty() {
        return None;
    }

    let whole_num: i64 = whole.parse::<i64>().ok()?;

    let frac_num: i64 = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<i64>().ok()? * 10,
        _ => fraction.parse::<i64>().ok()?,
    };

    let result = whole_num.checked_mul(100)?.checked_add(frac_num);
    match result {
        Some(n) => {
            if n <= 0 {
                return None;
            }
            Some(n)
        },
        None => None
    }
}

pub fn is_iso_date(s: &str) -> bool {
    s.len() == 10
        && s.chars().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == '-' } else { c.is_ascii_digit() })
}