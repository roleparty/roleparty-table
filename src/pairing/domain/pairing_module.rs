use std::sync::Arc;

use super::port::primary::PrepareTable;
use super::port::secondary::{IdentityGenerator, IdentityStore, TableAnnouncer};
use super::service::TablePreparingService;

pub struct PairingModule {
    pub prepare_table: Arc<dyn PrepareTable>,
}

impl PairingModule {
    pub fn new(store: Arc<dyn IdentityStore>, generator: Arc<dyn IdentityGenerator>, announcer: Arc<dyn TableAnnouncer>) -> Self {
        Self { prepare_table: Arc::new(TablePreparingService { store, generator, announcer }) }
    }
}
