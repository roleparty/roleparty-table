use crate::TableWindow;
use crate::map::domain::model::Camera;
use crate::map::domain::port::secondary::MapDisplay;

pub struct InfrastructuredMapDisplay {
    pub window: slint::Weak<TableWindow>,
}

impl MapDisplay for InfrastructuredMapDisplay {
    fn show_camera(&self, camera: Camera) {
        let _ = self.window.upgrade_in_event_loop(move |window| {
            window.set_camera_x(camera.x);
            window.set_camera_y(camera.y);
            window.set_zoom(camera.zoom);
        });
    }
}
