use crate::map::domain::model::Map;

pub trait ShowMap: Send + Sync {
    fn invoke(&self, map: Map);
}
