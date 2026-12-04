use crate::pairing::domain::model::{PairingError, TableIdentity};

pub trait PrepareTable: Send + Sync {
    fn invoke(&self) -> Result<TableIdentity, PairingError>;
}
