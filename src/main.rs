mod db;
mod error;
mod initialize_db;
mod model;
mod repository;
mod service;
mod shared;
mod ui;

fn main() {
    let client = db::connect();
    match client {
        Ok(mut c) => {
            if let Err(e) = initialize_db::initialize_db(&mut c) {
                println!("Cannot initialize db: {e}");
                return;
            }

            if let Err(e) = ui::main_menu::main_menu(&mut c) {
                println!("Error: {e}");
            }
        }
        Err(e) => {
            println!("Cannot connect to the database: {e}");
        }
    }
}
