use crate::map::domain::model::Camera;

pub trait FollowCamera: Send + Sync {
    fn invoke(&self, camera: Camera);
}
