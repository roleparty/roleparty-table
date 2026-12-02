use std::error::Error;
use std::fs;
use std::path::Path;

use roleparty_contract_screen_table::transport::Identity;

pub fn load_or_create_identity(directory: &Path) -> Result<Identity, Box<dyn Error>> {
    let certificate_path = directory.join("certificate.der");
    let key_path = directory.join("key.der");

    match read_identity(&certificate_path, &key_path) {
        Some(identity) => Ok(identity),
        None => create_identity(directory, &certificate_path, &key_path),
    }
}

fn read_identity(certificate_path: &Path, key_path: &Path) -> Option<Identity> {
    let certificate = fs::read(certificate_path).ok()?;
    let key = fs::read(key_path).ok()?;
    Identity::from_der(certificate, key).ok()
}

fn create_identity(directory: &Path, certificate_path: &Path, key_path: &Path) -> Result<Identity, Box<dyn Error>> {
    let identity = Identity::generate()?;
    fs::create_dir_all(directory)?;
    fs::write(certificate_path, identity.certificate_der())?;
    fs::write(key_path, identity.key_der())?;
    Ok(identity)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::map::infrastructure::load_or_create_identity;
    use crate::map::infrastructure::table_identity::read_identity;

    #[test]
    fn creates_an_identity_when_none_exists() {
        let directory = temporary_directory("creates_an_identity_when_none_exists");
        let identity = load_or_create_identity(&directory).unwrap();
        let saved_identity = read_identity(&directory.join("certificate.der"), &directory.join("key.der")).unwrap();

        assert_eq!(identity.certificate_der(), saved_identity.certificate_der());
        assert_eq!(identity.key_der(), saved_identity.key_der());

        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn reloads_the_same_identity() {
        let directory = temporary_directory("reloads_the_same_identity");
        let created_identity = load_or_create_identity(&directory).unwrap();
        let loaded_identity = load_or_create_identity(&directory).unwrap();

        assert_eq!(created_identity.certificate_der(), loaded_identity.certificate_der());
        assert_eq!(created_identity.key_der(), loaded_identity.key_der());

        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn replaces_a_corrupted_identity() {
        let directory = temporary_directory("replaces_a_corrupted_identity");
        load_or_create_identity(&directory).unwrap();
        fs::write(directory.join("key.der"), [1, 2, 3]).unwrap();

        let can_read_identity = read_identity(&directory.join("certificate.der"), &directory.join("key.der")).is_some();

        assert!(!can_read_identity);

        let identity = load_or_create_identity(&directory).unwrap();

        let fixed_identity = read_identity(&directory.join("certificate.der"), &directory.join("key.der")).unwrap();

        assert_eq!(identity.certificate_der(), fixed_identity.certificate_der());
        assert_eq!(identity.key_der(), fixed_identity.key_der());

        fs::remove_dir_all(&directory).unwrap();
    }

    fn temporary_directory(test: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("roleparty-table-{}-{test}", std::process::id()))
    }
}
