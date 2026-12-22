mod db;
mod error;
mod model;
mod repository;
mod service;
mod ui;

fn main() {

    let mut client = db::connect();
    match client {
        Ok(mut c) => {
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
