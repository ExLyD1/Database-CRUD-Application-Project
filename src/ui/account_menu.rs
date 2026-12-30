use crate::error::AppError;
use crate::model::User;
use crate::service::account::{list_accounts, register_account};
use crate::ui::input::{read_choice, read_text};
use postgres::Client;

pub fn pick_account(client: &mut Client) -> Result<Option<User>, AppError> {
    loop {
        let mut users = list_accounts(client)?;

        println!("\nSelect an account:");
        for (i, user) in users.iter().enumerate() {
            println!("{}. {}", i + 1, user.name);
        }
        let create_option = users.len() as i64 + 1;
        println!("{create_option}. Create a new account");
        println!("0. Back");

        let choice = read_choice("Your input: ", 0, create_option)?;

        if choice == 0 {
            return Ok(None);
        }
        if choice < create_option {
            return Ok(Some(users.remove((choice - 1) as usize)));
        }

        let name = read_text("New account name: ")?;
        match register_account(client, &name) {
            Ok(user) => {
                println!("Account '{}' created.", user.name);
                return Ok(Some(user));
            }
            Err(AppError::Input(e)) => println!("{e}"),
            Err(other) => return Err(other),
        }
    }
}
