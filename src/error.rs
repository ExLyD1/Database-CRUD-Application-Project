#[derive(Debug)]
pub enum AppError {
    Database(postgres::Error),
    Input(InputError)
}

#[derive(Debug)]
enum InputError {
    InvalidName,
    NegativeBalance,
}
