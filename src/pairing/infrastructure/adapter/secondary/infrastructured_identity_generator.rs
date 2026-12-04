use roleparty_contract_screen_table::transport::Identity;

use crate::pairing::domain::model::{PairingError, TableIdentity};
use crate::pairing::domain::port::secondary::IdentityGenerator;

pub struct InfrastructuredIdentityGenerator;

impl IdentityGenerator for InfrastructuredIdentityGenerator {
    fn generate(&self) -> Result<TableIdentity, PairingError> {
        let identity = Identity::generate().map_err(|error| PairingError(error.to_string()))?;
        Ok(TableIdentity::from(&identity))
    }
}
