mod db;
mod error;
mod model;
mod repository;
mod service;
mod ui;

fn main() {

    let mut client = db::connect();
    match client {
        Ok(c) => {
            println!("Connected successfully!");
        },
        Err(e) => {
            println!("Error happened while connecting: {:?}", e);
        }
    }
    
}
