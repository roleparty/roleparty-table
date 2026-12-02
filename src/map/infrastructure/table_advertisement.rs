use mdns_sd::{ServiceDaemon, ServiceInfo};
use roleparty_contract_screen_table::transport::Fingerprint;
use roleparty_contract_screen_table::{FINGERPRINT_PROPERTY, PORT, SERVICE_TYPE};

pub fn advertise_table(fingerprint: Fingerprint) -> Result<ServiceDaemon, mdns_sd::Error> {
    let fingerprint = fingerprint.to_string();
    let name = format!("roleparty-table-{}", &fingerprint[..8]);
    let service = ServiceInfo::new(SERVICE_TYPE, &name, &format!("{name}.local."), "", PORT, &[(FINGERPRINT_PROPERTY, fingerprint.as_str())][..])?
        .enable_addr_auto();
    let daemon = ServiceDaemon::new()?;
    daemon.register(service)?;
    Ok(daemon)
}
