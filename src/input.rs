use std::fmt;
use std::io::{self, Write};

#[derive(Debug)]
pub enum InputError {
    NotANumber(std::num::ParseIntError),
    EndOfInput,
    NotOnMenu,
    Io(io::Error),
}

impl From<io::Error> for InputError {
    fn from(e: io::Error) -> Self {
        InputError::Io(e)
    }
}

impl From<std::num::ParseIntError> for InputError {
    fn from(e: std::num::ParseIntError) -> Self {
        InputError::NotANumber(e)
    }
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputError::Io(e) => write!(f, "I/O error: {e}"),
            InputError::NotANumber(_) => write!(f, "that's not a valid number"),
            InputError::EndOfInput => write!(f, "no more input"),
            InputError::NotOnMenu => write!(f, "Item doesn't exist. Please choose from the menu."),
        }
    }
}

impl std::error::Error for InputError {}

pub struct Input;

impl Input {
    pub fn read_line() -> Result<String, InputError> {
        let mut buf = String::new();
        if io::stdin().read_line(&mut buf)? == 0 {
            return Err(InputError::EndOfInput);
        }
        Ok(buf.trim().to_string())
    }

    pub fn read_line_with_prompt(prompt: &str) -> Result<String, InputError> {
        print!("{}", prompt);
        io::stdout().flush()?;
        Self::read_line()
    }

    pub fn parse_input_to_u32(s: &str) -> Result<u32, InputError> {
        Ok(s.parse::<u32>()?)
    }

    pub fn read_u32(prompt: &str) -> Result<u32, InputError> {
        let line = Self::read_line_with_prompt(prompt)?;
        Self::parse_input_to_u32(&line)
    }

    pub fn read_yes_or_no_answer(prompt: &str) -> Result<String, InputError> {
        let answer = Self::read_line_with_prompt(prompt)?;
        Ok(answer)
    }

    pub fn parse_yes_no(s: &str) -> Option<bool> {
        match s.trim().to_lowercase().as_str() {
            "y" | "yes" => Some(true),
            "n" | "no" => Some(false),
            _ => None,
        }
    }

    pub fn read_u32_and_retry(prompt: &str) -> Result<u32, InputError> {
        loop {
            match Self::read_u32(prompt) {
                Ok(n) => return Ok(n),
                Err(InputError::NotANumber(_)) => {
                    println!("Please enter a whole number.");
                }
                Err(e) => return Err(e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_u32() {
        assert_eq!(Input::parse_input_to_u32("3").ok(), Some(3));
        assert_eq!(Input::parse_input_to_u32("7").ok(), Some(7));
    }

    #[test]
    fn rejects_invalid_u32() {
        assert!(matches!(
            Input::parse_input_to_u32("abc"),
            Err(InputError::NotANumber(_))
        ));
        assert!(matches!(
            Input::parse_input_to_u32("-1"),
            Err(InputError::NotANumber(_))
        ));
        assert!(matches!(
            Input::parse_input_to_u32("3.2"),
            Err(InputError::NotANumber(_))
        ));
        assert!(matches!(
            Input::parse_input_to_u32(""),
            Err(InputError::NotANumber(_))
        ));
    }

    #[test]
    fn parses_yes_no_answers() {
        assert_eq!(Input::parse_yes_no("YES"), Some(true));
        assert_eq!(Input::parse_yes_no("y"), Some(true));
        assert_eq!(Input::parse_yes_no("Yes"), Some(true));
        assert_eq!(Input::parse_yes_no("n"), Some(false));
        assert_eq!(Input::parse_yes_no("No"), Some(false));
        assert_eq!(Input::parse_yes_no("maybe"), None);
        assert_eq!(Input::parse_yes_no(""), None);
    }

    #[test]
    fn displays_friendly_error_messages() {
        let not_a_number = InputError::NotANumber("abc".parse::<u32>().unwrap_err());
        assert_eq!(not_a_number.to_string(), "that's not a valid number");
        assert_eq!(InputError::EndOfInput.to_string(), "no more input");
        assert_eq!(
            InputError::NotOnMenu.to_string(),
            "Item doesn't exist. Please choose from the menu."
        );
    }
}
