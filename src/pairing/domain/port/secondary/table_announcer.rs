use crate::pairing::domain::model::{PairingError, TableAnnouncement};

pub trait TableAnnouncer: Send + Sync {
    fn announce(&self, announcement: &TableAnnouncement) -> Result<(), PairingError>;
}
