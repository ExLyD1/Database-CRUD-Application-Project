use crate::error::{AppError, InputError};
use std::io::{self, Write};
use crate::shared::helpers::parse_eur;

pub fn read_text(prompt: &str) -> Result<String, AppError> {
    print!("{}", prompt);
    io::stdout().flush()?;

    let mut line = String::new();
    let bytes = io::stdin().read_line(&mut line)?;

    if bytes == 0 {
        return Err(AppError::InputClosed);
    }
    Ok(line.trim().to_string())

}

pub fn read_choice(prompt: &str, min: i64, max: i64) -> Result<i64, AppError> {
    loop {
        let n = read_i64(prompt)?;
        if n >= min && n <= max {
            return Ok(n);
        }
        println!("Please choose a number from {min} to {max}.");
    }
}

pub fn read_i64(prompt: &str) -> Result<i64, AppError> {
    loop {
        let text = read_text(prompt)?;

        match text.parse::<i64>() {
            Ok(n) => return Ok(n),
            Err(_) => println!("Please type a whole number."),
        }
    }
}

pub fn read_eur(prompt: &str) -> Result<i64, AppError> {
    read_eur_amount(prompt, 2, InputError::InvalidAmount)
}

pub fn read_price_eur(prompt: &str) -> Result<i64, AppError> {
    read_eur_amount(prompt, 8, InputError::InvalidPrice)
}

fn read_eur_amount(prompt: &str, decimal_places: usize, error: InputError) -> Result<i64, AppError> {
    loop {
        let text = read_text(prompt)?;
        match parse_eur(&text, decimal_places) {
            Some(amount) => return Ok(amount),
            None => println!("{error}"),
        }
    }
}
