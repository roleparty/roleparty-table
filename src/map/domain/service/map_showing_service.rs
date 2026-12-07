use std::sync::Arc;

use crate::map::domain::model::Map;
use crate::map::domain::port::primary::ShowMap;
use crate::map::domain::port::secondary::MapDisplay;

pub struct MapShowingService {
    pub display: Arc<dyn MapDisplay>,
}

impl ShowMap for MapShowingService {
    fn invoke(&self, map: Map) {
        self.display.show_map(map);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::map::domain::model::Camera;

    #[derive(Default)]
    struct RecordingDisplay {
        map: Mutex<Option<Map>>,
    }

    impl MapDisplay for RecordingDisplay {
        fn show_camera(&self, _: Camera) {}

        fn show_map(&self, map: Map) {
            *self.map.lock().unwrap() = Some(map);
        }
    }

    #[test]
    fn shows_the_map_it_receives() {
        let display = Arc::new(RecordingDisplay::default());
        let service = MapShowingService { display: display.clone() };

        let map = Map { content: vec![1, 2, 3, 4] };

        service.invoke(map.clone());

        assert_eq!(*display.map.lock().unwrap(), Some(map));
    }
}
