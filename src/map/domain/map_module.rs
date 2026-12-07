use std::sync::Arc;

use super::port::primary::FollowCamera;
use super::port::primary::ShowMap;
use super::port::secondary::MapDisplay;
use super::service::CameraFollowingService;
use super::service::MapShowingService;

pub struct MapModule {
    pub follow_camera: Arc<dyn FollowCamera>,
    pub show_map: Arc<dyn ShowMap>,
}

impl MapModule {
    pub fn new(display: Arc<dyn MapDisplay>) -> Self {
        Self { follow_camera: Arc::new(CameraFollowingService { display: display.clone() }), show_map: Arc::new(MapShowingService { display }) }
    }
}
