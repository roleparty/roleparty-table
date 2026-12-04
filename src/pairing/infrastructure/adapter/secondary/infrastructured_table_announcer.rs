use mdns_sd::{ServiceDaemon, ServiceInfo};
use roleparty_contract_screen_table::{FINGERPRINT_PROPERTY, PORT, SERVICE_TYPE};

use crate::pairing::domain::model::{PairingError, TableAnnouncement};
use crate::pairing::domain::port::secondary::TableAnnouncer;

pub struct InfrastructuredTableAnnouncer {
    pub daemon: ServiceDaemon,
}

impl TableAnnouncer for InfrastructuredTableAnnouncer {
    fn announce(&self, announcement: &TableAnnouncement) -> Result<(), PairingError> {
        let name = &announcement.name;
        let properties = [(FINGERPRINT_PROPERTY, announcement.fingerprint.as_str())];
        let service = ServiceInfo::new(SERVICE_TYPE, name, &format!("{name}.local."), "", PORT, &properties[..])
            .map_err(|error| PairingError(error.to_string()))?
            .enable_addr_auto();
        self.daemon.register(service).map_err(|error| PairingError(error.to_string()))
    }
}
