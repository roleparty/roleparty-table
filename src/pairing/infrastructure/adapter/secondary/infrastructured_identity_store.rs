use std::fs;
use std::path::PathBuf;

use roleparty_contract_screen_table::transport::Identity;

use crate::pairing::domain::model::{PairingError, TableIdentity};
use crate::pairing::domain::port::secondary::IdentityStore;

pub struct InfrastructuredIdentityStore {
    pub directory: PathBuf,
}

impl InfrastructuredIdentityStore {
    fn certificate_path(&self) -> PathBuf {
        self.directory.join("certificate.der")
    }

    fn key_path(&self) -> PathBuf {
        self.directory.join("key.der")
    }
}

impl IdentityStore for InfrastructuredIdentityStore {
    fn load(&self) -> Option<TableIdentity> {
        let certificate = fs::read(self.certificate_path()).ok()?;
        let key = fs::read(self.key_path()).ok()?;
        let identity = Identity::from_der(certificate, key).ok()?;
        Some(TableIdentity::from(&identity))
    }

    fn save(&self, identity: &TableIdentity) -> Result<(), PairingError> {
        let write = || -> std::io::Result<()> {
            fs::create_dir_all(&self.directory)?;
            fs::write(self.certificate_path(), &identity.certificate)?;
            fs::write(self.key_path(), &identity.key)
        };
        write().map_err(|error| PairingError(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pairing::domain::port::secondary::IdentityGenerator;
    use crate::pairing::infrastructure::adapter::secondary::InfrastructuredIdentityGenerator;

    fn store(test: &str) -> InfrastructuredIdentityStore {
        InfrastructuredIdentityStore { directory: std::env::temp_dir().join(format!("roleparty-table-{}-{test}", std::process::id())) }
    }

    #[test]
    fn finds_nothing_in_an_empty_directory() {
        let store = store("finds_nothing_in_an_empty_directory");

        assert!(store.load().is_none());
    }

    #[test]
    fn reloads_a_saved_identity() {
        let store = store("reloads_a_saved_identity");
        let identity = InfrastructuredIdentityGenerator.generate().unwrap();

        store.save(&identity).unwrap();

        assert_eq!(store.load(), Some(identity));

        fs::remove_dir_all(&store.directory).unwrap();
    }

    #[test]
    fn rejects_a_corrupted_identity() {
        let store = store("rejects_a_corrupted_identity");
        store.save(&InfrastructuredIdentityGenerator.generate().unwrap()).unwrap();
        fs::write(store.key_path(), [1, 2, 3]).unwrap();

        assert!(store.load().is_none());

        fs::remove_dir_all(&store.directory).unwrap();
    }
}
