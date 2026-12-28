use postgres::error::SqlState;
use std::fmt;

#[derive(Debug)]
pub enum AppError {
    Database(postgres::Error),
    Input(InputError),
    Io(std::io::Error),
    InputClosed,
    Market(MarketError),
    Balance(BalanceError),
}

#[derive(Debug)]
pub enum InputError {
    AmountOutOfRange,
    NetworkNotFound,
    InvalidPrice,
    LabelOrCodeTaken,
    InvalidCode,
    InvalidLabel,
    InvalidName,
    NegativeBalance,
    NameTaken,
    InvalidAmount,
    InvalidDate,
    InvalidPeriod,
}

#[derive(Debug)]
pub enum BalanceError {
    InsufficientMoney
}

#[derive(Debug)]
pub enum MarketError {
    BuyBackOutOfRange,
    HoldingChanged,
    CoinNotActive,
    UnknownConsensus,
}

impl fmt::Display for MarketError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MarketError::BuyBackOutOfRange => write!(f, "The buy-back amount is out of range."),
            MarketError::HoldingChanged => write!(f, "The holding changed. No buy-backs were saved."),
            MarketError::CoinNotActive => write!(f, "This coin is no longer active."),
            MarketError::UnknownConsensus => write!(f, "Unknown network consensus type."),
        }
    }
}

impl From<postgres::Error> for AppError {
    fn from(e: postgres::Error) -> Self {
        map_db_error(e)
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e)
    }
}


impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            InputError::AmountOutOfRange => write!(f, "The amount is too large. No changes were saved."),
            InputError::NetworkNotFound => write!(f, "Select an existing network."),
            InputError::InvalidPrice => write!(f, "Enter a positive EUR price with up to 8 decimals, like 0.125."),
            InputError::LabelOrCodeTaken => write!(f, "That name or code is already taken."),
            InputError::InvalidCode => write!(f, "Use 2 to 6 uppercase letters, for example BTC."),
            InputError::InvalidLabel => write!(f, "Enter a non-empty name without control characters."),
            InputError::InvalidName => write!(f, "The name must have 3-20 characters: letters, digits or _."),
            InputError::NegativeBalance => write!(f, "The balance cannot be negative."),
            InputError::NameTaken => write!(f, "That name is already taken."),
            InputError::InvalidAmount => write!(f, "Enter a positive amount with at most 2 decimals, like 5 or 12.50"),
            InputError::InvalidDate => write!(f, "Enter a real date in the format YYYY-MM-DD, like 2026-12-26."),
            InputError::InvalidPeriod => write!(f, "The 'from' date must not be after the 'to' date.")
        }
    }
}

impl fmt::Display for BalanceError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BalanceError::InsufficientMoney => write!(f, "Insufficient money on your balance to procedure the following operation."),
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::Database(_) => write!(f, "A database error happened. Is the database running?"),
            AppError::Market(e) => write!(f, "{e}"),
            AppError::Input(e) => write!(f, "{e}"),
            AppError::Io(_) => write!(f, "Cannot read from or write to the terminal."),
            AppError::InputClosed => write!(f, "Input was closed. Bye!"),
            AppError::Balance(e) => write!(f, "{e}"),
        }
    }
}

fn map_db_error(e: postgres::Error) -> AppError {
    let code = e.code();
    if code == Some(&SqlState::UNIQUE_VIOLATION) {
        match e.as_db_error().and_then(|error| error.table()) {
            Some("networks" | "coins") => AppError::Input(InputError::LabelOrCodeTaken),
            Some("users") => AppError::Input(InputError::NameTaken),
            _ => AppError::Database(e),
        }
    } else if code == Some(&SqlState::FOREIGN_KEY_VIOLATION)
        && e.as_db_error().and_then(|error| error.constraint()) == Some("coins_network_id_fkey")
    {
        AppError::Input(InputError::NetworkNotFound)
    } else if code == Some(&SqlState::NUMERIC_VALUE_OUT_OF_RANGE) {
        AppError::Input(InputError::AmountOutOfRange)
    } else if code == Some(&SqlState::CHECK_VIOLATION) {
        AppError::Input(InputError::InvalidName)
    } else if code == Some(&SqlState::DATETIME_FIELD_OVERFLOW)
        || code == Some(&SqlState::INVALID_DATETIME_FORMAT)
    {
        AppError::Input(InputError::InvalidDate)
    } else {
        AppError::Database(e)
    }
}
