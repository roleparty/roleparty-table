use std::error::Error;
use std::sync::Arc;

use mdns_sd::ServiceDaemon;
use roleparty_contract_screen_table::transport::Identity;

use super::adapter::secondary::{InfrastructuredIdentityGenerator, InfrastructuredIdentityStore, InfrastructuredTableAnnouncer};
use crate::pairing::domain::PairingModule;

pub fn load_pairing_module() -> Result<Arc<PairingModule>, Box<dyn Error>> {
    let directory = dirs::data_dir().ok_or("no data directory")?.join("roleparty-table");
    Ok(Arc::new(PairingModule::new(
        Arc::new(InfrastructuredIdentityStore { directory }),
        Arc::new(InfrastructuredIdentityGenerator),
        Arc::new(InfrastructuredTableAnnouncer { daemon: ServiceDaemon::new()? }),
    )))
}

pub fn prepare_table(module: &PairingModule) -> Result<Identity, Box<dyn Error>> {
    let identity = module.prepare_table.invoke()?;
    println!("Fingerprint: {}", identity.fingerprint);
    Ok(Identity::from_der(identity.certificate, identity.key)?)
}
