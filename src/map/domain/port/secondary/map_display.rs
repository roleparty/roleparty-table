use crate::map::domain::model::Camera;

pub trait MapDisplay: Send + Sync {
    fn show_camera(&self, camera: Camera);
}
