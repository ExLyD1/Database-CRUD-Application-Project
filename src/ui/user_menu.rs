use crate::error::AppError;
use crate::model::User;
use crate::ui::input::read_choice;
use crate::ui::input::read_eur;
use crate::service::money::{deposit, withdraw};
use postgres::Client;

fn format_eur(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

pub fn user_menu(client: &mut Client, user: &mut User) -> Result<(), AppError> {
    loop {
        println!("\n=== {} ===", user.name);
        println!("1. Show balance");
        println!("2. Deposit");
        println!("3. Withdraw");
        println!("0. Back");

        match read_choice("Your input: ", 0, 3)? {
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
            _ => return Ok(()),
        }
    }
}
