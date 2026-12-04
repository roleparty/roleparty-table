use crate::pairing::domain::model::{PairingError, TableIdentity};

pub trait IdentityGenerator: Send + Sync {
    fn generate(&self) -> Result<TableIdentity, PairingError>;
}
