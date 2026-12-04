use crate::pairing::domain::model::{PairingError, TableIdentity};

pub trait IdentityStore: Send + Sync {
    fn load(&self) -> Option<TableIdentity>;
    fn save(&self, identity: &TableIdentity) -> Result<(), PairingError>;
}
