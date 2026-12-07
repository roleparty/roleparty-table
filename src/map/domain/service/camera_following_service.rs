use std::sync::Arc;

use crate::map::domain::model::Camera;
use crate::map::domain::port::primary::FollowCamera;
use crate::map::domain::port::secondary::MapDisplay;

pub struct CameraFollowingService {
    pub display: Arc<dyn MapDisplay>,
}

impl FollowCamera for CameraFollowingService {
    fn invoke(&self, camera: Camera) {
        self.display.show_camera(camera);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::map::domain::model::Map;

    #[derive(Default)]
    struct RecordingDisplay {
        cameras: Mutex<Vec<Camera>>,
    }

    impl MapDisplay for RecordingDisplay {
        fn show_camera(&self, camera: Camera) {
            self.cameras.lock().unwrap().push(camera);
        }

        fn show_map(&self, _: Map) {}
    }

    #[test]
    fn shows_the_camera_it_follows() {
        let display = Arc::new(RecordingDisplay::default());
        let service = CameraFollowingService { display: display.clone() };
        let camera = Camera { x: 1500.0, y: 1236.0, zoom: 0.5 };

        service.invoke(camera);

        assert_eq!(*display.cameras.lock().unwrap(), vec![camera]);
    }
}
