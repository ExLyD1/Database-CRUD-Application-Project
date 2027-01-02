use crate::error::{AppError, InputError};

pub fn validate_label(label: &str) -> Result<(), AppError> {
    if label.trim().is_empty() || label.chars().any(|c| c.is_control()) {
        return Err(AppError::Input(InputError::InvalidLabel));
    }
    Ok(())
}

pub fn validate_code(code: &str) -> Result<(), AppError> {
    if !(2..=6).contains(&code.len()) || !code.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(AppError::Input(InputError::InvalidCode));
    }
    Ok(())
}
