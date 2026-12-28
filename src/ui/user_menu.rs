use crate::error::AppError;
use crate::model::{User, MoneyOperation, HistoryFilter};
use crate::ui::input::{read_choice, read_eur, read_text};
use crate::service::money::{deposit, withdraw, list_history};
use crate::service::portfolio::view_portfolio;
use postgres::Client;

fn format_eur(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

fn format_signed_eur(cents: i64) -> String {
    if cents < 0 {
        format!("-{}", format_eur(-cents))
    } else {
        format!("+{}", format_eur(cents))
    }
}

fn read_optional_text(prompt: &str) -> Result<Option<String>, AppError> {
    let text = read_text(prompt)?;
    if text.is_empty() { Ok(None) } else { Ok(Some(text)) }
}

pub fn user_menu(client: &mut Client, user: &mut User) -> Result<(), AppError> {
    loop {
        println!("\n=== {} ===", user.name);
        println!("1. Show balance");
        println!("2. Deposit");
        println!("3. Withdraw");
        println!("4. History");
        println!("5. Portfolio");
        println!("0. Back");

        match read_choice("Your input: ", 0, 5)? {
            1 => println!("Balance: {} EUR", format_eur(user.balance)),
            2 => {
                println!("Your balance is: {} EUR.", format_eur(user.balance));
                let sum = read_eur("Enter deposit sum: ")?;
                let deposit_result = deposit(client, user.id, sum );
                match deposit_result {
                    Ok(Some(u)) => {
                        println!("You deposited {} EUR successfully! \nNow your balance is: {} EUR.", format_eur(sum), format_eur(u.balance));
                        user.balance = u.balance;
                    },
                    Ok(None) => println!("User was not found."),
                    Err(AppError::Input(e)) => println!("{e}"),
                    Err(AppError::Balance(e)) => println!("{e}"),
                    Err(other) => return Err(other), 
                }
                
            },
            3 => {
                println!("Your balance is: {} EUR.", format_eur(user.balance));
                let sum = read_eur("Enter withdraw sum: ")?;
                let withdraw_result = withdraw(client, user.id, sum );

                match withdraw_result {
                    Ok(Some(u)) => {
                        println!("You withdrew {} EUR successfully! \nNow your balance is: {} EUR.", format_eur(sum), format_eur(u.balance));
                        user.balance = u.balance;
                    },
                    Ok(None) => println!("User not found."),
                    Err(AppError::Input(e)) => println!("{e}"),
                    Err(AppError::Balance(e)) => println!("{e}"),
                    Err(other) => return Err(other), 
                }
            }, 
            4 => show_history(client, user.id)?,
            5 => show_portfolio(client, user.id)?,
            _ => return Ok(()),
        }
    }
}

fn format_amount_8(value: i64) -> String {
    format!("{}.{:08}", value / 100_000_000, value % 100_000_000)
}

fn show_portfolio(client: &mut Client, user_id: i64) -> Result<(), AppError> {
    match view_portfolio(client, user_id) {
        Ok(Some(p)) => {
            if p.entries.is_empty() {
                println!("You own no coins yet.");
            } else {
                println!("{:<6} {:<8} {:>20} {:>20} {:>14}", "Coin", "Network", "Amount", "Price EUR", "Value EUR");
                for e in &p.entries {
                    println!(
                        "{:<6} {:<8} {:>20} {:>20} {:>14}",
                        e.coin_code,
                        e.network_code,
                        format_amount_8(e.amount),
                        format_amount_8(e.price),
                        format_eur(e.value_cents)
                    );
                }
            }
            println!("Balance:     {} EUR", format_eur(p.balance_cents));
            println!("Total value: {} EUR", format_eur(p.total_cents));
        }
        Ok(None) => println!("User not found."),
        Err(AppError::Balance(e)) => println!("{e}"),
        Err(other) => return Err(other),
    }
    Ok(())
}

fn show_history(client: &mut Client, user_id: i64) -> Result<(), AppError> {
    println!("Kind of operations:\n1. Deposits\n2. Withdrawals\n3. Both");
    let kind = match read_choice("Your input: ", 1, 3)? {
        1 => Some(MoneyOperation::Deposit),
        2 => Some(MoneyOperation::Withdraw),
        _ => None,
    };
    let from = read_optional_text("From date (YYYY-MM-DD, Enter for no limit): ")?;
    let to = read_optional_text("To date (YYYY-MM-DD, Enter for no limit): ")?;

    match list_history(client, user_id, HistoryFilter { kind, from, to }) {
        Ok(entries) => {
            if entries.is_empty() {
                println!("No transactions found.");
            }
            for e in &entries {
                println!("{} | {:<8} | {} EUR", e.created_at, e.kind, format_signed_eur(e.balance_change_cents));
            }
        }
        Err(AppError::Input(e)) => println!("{e}"),
        Err(other) => return Err(other),
    }
    Ok(())
}