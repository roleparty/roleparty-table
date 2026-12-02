use std::error::Error;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use mdns_sd::ServiceDaemon;
use roleparty_contract_screen_table::transport::Server;
use roleparty_contract_screen_table::{PORT, PROTOCOL};
use slint::ComponentHandle;
use tokio::runtime::Runtime;

use super::adapter::primary::listen_for_cameras;
use super::adapter::secondary::InfrastructuredMapDisplay;
use super::{advertise_table, load_or_create_identity};
use crate::TableWindow;
use crate::map::domain::MapModule;

pub fn load_map_module(window: &TableWindow) -> Arc<MapModule> {
    Arc::new(MapModule::new(Arc::new(InfrastructuredMapDisplay { window: window.as_weak() })))
}

pub fn serve_cameras(runtime: &Runtime, module: Arc<MapModule>) -> Result<ServiceDaemon, Box<dyn Error>> {
    let _runtime = runtime.enter();
    let directory = dirs::data_dir().ok_or("no data directory")?.join("roleparty-table");
    let identity = load_or_create_identity(&directory)?;
    println!("Fingerprint: {}", identity.fingerprint());
    let server = Server::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, PORT)), &identity, PROTOCOL)?;
    runtime.spawn(listen_for_cameras(server, module.follow_camera.clone()));
    Ok(advertise_table(identity.fingerprint())?)
}
