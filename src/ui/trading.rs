use crate::error::{AppError, InputError};
use crate::service::trading as trading_service;
use crate::ui::input::read_i64;
use postgres::Client;

fn format_eur(cents: i64) -> String {
    let abs = cents.abs();
    let sign = if cents < 0 { "-" } else { "" };
    format!("{sign}{}.{:02}", abs / 100, abs % 100)
}

pub fn run_buy_coin_ui(client: &mut Client, user_id: i64) -> Result<(), AppError> {
    let coin_id = read_i64("Enter coin ID: ")?;
    if coin_id <= 0 {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    let amount = read_i64("Enter amount (raw x10^8): ")?;
    if amount <= 0 {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    match trading_service::buy_coin(client, user_id, coin_id, amount) {
        Ok(total_cents) => {
            println!(
                "Bought successfully. Total paid: {} EUR ({total_cents} cents).",
                format_eur(total_cents)
            );
            Ok(())
        }
        Err(AppError::Input(e)) => {
            println!("{e:?}");
            Ok(())
        }
        Err(other) => Err(other),
    }
}

pub fn run_sell_coin_ui(client: &mut Client, user_id: i64) -> Result<(), AppError> {
    let coin_id = read_i64("Enter coin ID: ")?;
    if coin_id <= 0 {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    let amount = read_i64("Enter amount (raw x10^8): ")?;
    if amount <= 0 {
        return Err(AppError::Input(InputError::NegativeBalance));
    }

    match trading_service::sell_coin(client, user_id, coin_id, amount) {
        Ok(new_balance) => {
            println!(
                "Sold successfully. New balance: {} EUR ({new_balance} cents).",
                format_eur(new_balance)
            );
            Ok(())
        }
        Err(AppError::Input(e)) => {
            println!("{e:?}");
            Ok(())
        }
        Err(other) => Err(other),
    }
}