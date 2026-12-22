use postgres::error::SqlState;

#[derive(Debug)]
pub enum AppError {
    Database(postgres::Error),
    Input(InputError),
    DuplicateIsbn
}

#[derive(Debug)]
pub enum InputError {
    InvalidName,
    NegativeBalance,
    NameTaken,
}

impl From<postgres::Error> for AppError {
    fn from(e: postgres::Error) -> Self {
        map_db_error(e)
    }
}

fn map_db_error(e: postgres::Error) -> AppError {
    let code = e.code();
    if code == Some(&SqlState::UNIQUE_VIOLATION) {
        AppError::Input(InputError::NameTaken)
    } else if code == Some(&SqlState::CHECK_VIOLATION) {
        AppError::Input(InputError::InvalidName)
    } else {
        AppError::Database(e)
    }
}