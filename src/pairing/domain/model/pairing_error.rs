use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct PairingError(pub String);

impl fmt::Display for PairingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for PairingError {}
