use std::sync::Arc;

use crate::pairing::domain::model::{PairingError, TableAnnouncement, TableIdentity};
use crate::pairing::domain::port::primary::PrepareTable;
use crate::pairing::domain::port::secondary::{IdentityGenerator, IdentityStore, TableAnnouncer};

pub struct TablePreparingService {
    pub store: Arc<dyn IdentityStore>,
    pub generator: Arc<dyn IdentityGenerator>,
    pub announcer: Arc<dyn TableAnnouncer>,
}

impl TablePreparingService {
    fn create_identity(&self) -> Result<TableIdentity, PairingError> {
        let identity = self.generator.generate()?;
        self.store.save(&identity)?;
        Ok(identity)
    }
}

impl PrepareTable for TablePreparingService {
    fn invoke(&self) -> Result<TableIdentity, PairingError> {
        let identity = match self.store.load() {
            Some(identity) => identity,
            None => self.create_identity()?,
        };
        let name = format!("roleparty-table-{}", identity.fingerprint.chars().take(8).collect::<String>());
        self.announcer.announce(&TableAnnouncement { name, fingerprint: identity.fingerprint.clone() })?;
        Ok(identity)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct InMemoryStore {
        identity: Mutex<Option<TableIdentity>>,
    }

    impl IdentityStore for InMemoryStore {
        fn load(&self) -> Option<TableIdentity> {
            self.identity.lock().unwrap().clone()
        }

        fn save(&self, identity: &TableIdentity) -> Result<(), PairingError> {
            *self.identity.lock().unwrap() = Some(identity.clone());
            Ok(())
        }
    }

    struct FixedGenerator(TableIdentity);

    impl IdentityGenerator for FixedGenerator {
        fn generate(&self) -> Result<TableIdentity, PairingError> {
            Ok(self.0.clone())
        }
    }

    #[derive(Default)]
    struct RecordingAnnouncer {
        announcements: Mutex<Vec<TableAnnouncement>>,
    }

    impl TableAnnouncer for RecordingAnnouncer {
        fn announce(&self, announcement: &TableAnnouncement) -> Result<(), PairingError> {
            self.announcements.lock().unwrap().push(announcement.clone());
            Ok(())
        }
    }

    fn identity(fingerprint: &str) -> TableIdentity {
        TableIdentity { certificate: vec![1], key: vec![2], fingerprint: fingerprint.to_string() }
    }

    fn service(store: Arc<InMemoryStore>, announcer: Arc<RecordingAnnouncer>) -> TablePreparingService {
        TablePreparingService { store, generator: Arc::new(FixedGenerator(identity("generated0000"))), announcer }
    }

    #[test]
    fn keeps_the_stored_identity() {
        let store = Arc::new(InMemoryStore { identity: Mutex::new(Some(identity("stored000000"))) });

        let prepared = service(store, Arc::default()).invoke().unwrap();

        assert_eq!(prepared, identity("stored000000"));
    }

    #[test]
    fn creates_and_stores_an_identity_when_none_is_stored() {
        let store = Arc::new(InMemoryStore::default());

        let prepared = service(store.clone(), Arc::default()).invoke().unwrap();

        assert_eq!(prepared, identity("generated0000"));
        assert_eq!(store.load(), Some(identity("generated0000")));
    }

    #[test]
    fn announces_the_table_under_a_name_derived_from_its_fingerprint() {
        let store = Arc::new(InMemoryStore { identity: Mutex::new(Some(identity("abcdef0123456789"))) });
        let announcer = Arc::new(RecordingAnnouncer::default());

        service(store, announcer.clone()).invoke().unwrap();

        let expected = TableAnnouncement { name: "roleparty-table-abcdef01".to_string(), fingerprint: "abcdef0123456789".to_string() };
        assert_eq!(*announcer.announcements.lock().unwrap(), vec![expected]);
    }
}
