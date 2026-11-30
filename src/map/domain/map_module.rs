use std::sync::Arc;

use super::port::primary::FollowCamera;
use super::port::secondary::MapDisplay;
use super::service::CameraFollowingService;

pub struct MapModule {
    pub follow_camera: Arc<dyn FollowCamera>,
}

impl MapModule {
    pub fn new(display: Arc<dyn MapDisplay>) -> Self {
        Self { follow_camera: Arc::new(CameraFollowingService { display }) }
    }
}
