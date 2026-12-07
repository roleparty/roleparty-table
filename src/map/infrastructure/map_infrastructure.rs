use std::error::Error;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use roleparty_contract_screen_table::transport::{Identity, Server};
use roleparty_contract_screen_table::{PORT, PROTOCOL};
use slint::ComponentHandle;
use tokio::runtime::Runtime;

use super::adapter::primary::listen_to_screens;
use super::adapter::secondary::InfrastructuredMapDisplay;
use crate::TableWindow;
use crate::map::domain::MapModule;

pub fn load_map_module(window: &TableWindow) -> Arc<MapModule> {
    Arc::new(MapModule::new(Arc::new(InfrastructuredMapDisplay { window: window.as_weak() })))
}

pub fn serve_screens(runtime: &Runtime, module: Arc<MapModule>, identity: &Identity) -> Result<(), Box<dyn Error>> {
    let _runtime = runtime.enter();
    let server = Server::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, PORT)), identity, PROTOCOL)?;
    runtime.spawn(listen_to_screens(server, module.follow_camera.clone(), module.show_map.clone()));
    Ok(())
}
