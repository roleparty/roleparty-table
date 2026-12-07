use slint::Image;
use slint::Rgba8Pixel;
use slint::SharedPixelBuffer;

use crate::TableWindow;
use crate::map::domain::model::Camera;
use crate::map::domain::model::Map;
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

    fn show_map(&self, map: Map) {
        let window = self.window.clone();
        std::thread::spawn(move || match image::load_from_memory(&map.content).map(|image| image.to_rgba8()) {
            Ok(image) => {
                let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(image.as_raw(), image.width(), image.height());
                let _ = window.upgrade_in_event_loop(move |window| window.set_map(Image::from_rgba8(buffer)));
            }
            Err(error) => eprintln!("image can not be loaded from memory: {error}"),
        });
    }
}
