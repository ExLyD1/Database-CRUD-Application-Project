mod db;
mod error;
mod model;
mod repository;
mod service;
mod ui;
mod initialize_db;

fn main() {


    let mut client = db::connect();
    match client {
        Ok(mut c) => {
            if let Err(e) = initialize_db::initialize_db(&mut c) {
                println!("Cannot initialize db: {e:?}");
                return;
            }
            
            println!("Connected successfully!");
            
            match repository::account::insert_user(&mut c, "alice") {
                Ok(id) => println!("created user {id}"),
                Err(e) => println!("insert failde: {e:?}"),
            }

            

        },
        Err(e) => {
            println!("Error happened while connecting: {:?}", e);
        }
    }


    
}
