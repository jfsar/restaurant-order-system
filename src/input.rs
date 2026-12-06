use std::fmt::{self, write};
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
