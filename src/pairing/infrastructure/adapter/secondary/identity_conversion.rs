use roleparty_contract_screen_table::transport::Identity;

use crate::pairing::domain::model::TableIdentity;

impl From<&Identity> for TableIdentity {
    fn from(identity: &Identity) -> Self {
        Self { certificate: identity.certificate_der().to_vec(), key: identity.key_der().to_vec(), fingerprint: identity.fingerprint().to_string() }
    }
}
