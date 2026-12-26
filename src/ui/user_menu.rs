use crate::error::AppError;
use crate::model::User;
use crate::ui::input::read_choice;

fn format_eur(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

pub fn user_menu(user: &User) -> Result<(), AppError> {
    loop {
        println!("\n=== {} ===", user.name);
        println!("1. Show balance");
        println!("0. Back");

        match read_choice("Your input: ", 0, 1)? {
            1 => println!("Balance: {} EUR", format_eur(user.balance)),
            _ => return Ok(()),
        }
    }
}
