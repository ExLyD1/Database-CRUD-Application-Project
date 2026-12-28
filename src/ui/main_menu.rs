use crate::error::AppError;
use crate::ui::account_menu::pick_account;
use crate::ui::admin_menu::admin_menu;
use crate::ui::input::read_choice;
use crate::ui::user_menu::user_menu;
use postgres::Client;

pub fn main_menu(client: &mut Client) -> Result<(), AppError> {
    loop {
        println!("\n=== CryptoSim Exchange ===");
        println!("1. User");
        println!("2. Admin");
        println!("3. Analyst");
        println!("0. Exit");

        match read_choice("Your input: ", 0, 3)? {
            1 => {
                if let Some(mut user) = pick_account(client)? {
                    user_menu(client, &mut user)?;
                }
            }
            2 => {
                admin_menu(client)?;
            }
            3 => println!("Coming soon... the developers are still on a coffee break."),
            _ => {
                println!("Bye!");
                return Ok(());
            }
        }
    }
}
