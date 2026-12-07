use crate::map::domain::model::Camera;
use crate::map::domain::model::Map;

pub trait MapDisplay: Send + Sync {
    fn show_map(&self, map: Map);
    fn show_camera(&self, camera: Camera);
}
