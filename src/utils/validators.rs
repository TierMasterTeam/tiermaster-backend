use std::str::FromStr;

use palette::LinSrgb;
use validator::ValidationError;

pub fn validate_password(password: &str) -> Result<(), ValidationError> {
    let mut has_upper = false;
    let mut has_lower = false;
    let mut has_digit = false;
    let mut has_special = false;

    for c in password.chars() {
        if c.is_uppercase() {
            has_upper = true;
        } else if c.is_lowercase() {
            has_lower = true;
        } else if c.is_digit(10) {
            has_digit = true
        } else {
            has_special = true
        }
    }

    if has_digit && has_lower && has_upper && has_special  {
        return Ok(())
    }

    return Err(ValidationError::new("password"));
}

pub fn validate_color(color: &str) -> Result<(), ValidationError> {
    LinSrgb::from_str(color)
        .map_err(|_|ValidationError::new("color"))?;

    Ok(())
}