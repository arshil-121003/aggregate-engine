pub mod match_;
pub mod project;

use super::value::Doc;

pub trait Stage: Send + Sync {
    fn name(&self) -> &'static str;
    fn apply(&self, input: Box<dyn Iterator<Item=Doc>>) -> Box<dyn Iterator<Item=Doc>>;
}

use serde_json::Value as J;
use std::sync::Arc;

pub type StageFactory = Arc<dyn Fn(&serde_json::Map<String, J>) -> Box<dyn Stage> + Send + Sync>;

use std::collections::HashMap;
pub struct Registry { map: HashMap<&'static str, StageFactory> }

impl Registry {
    pub fn new() -> Self { Self { map: HashMap::new() } }
    pub fn register(mut self, name: &'static str, f: StageFactory) -> Self { self.map.insert(name, f); self }
    pub fn build(&self, stage: &J) -> Box<dyn Stage> {
        let (name, body) = stage.as_object().unwrap().iter().next().unwrap();
        let f = self.map.get(name.as_str()).expect("unknown stage");
        if let J::Object(m) = body { (f)(m) } else { panic!("stage body must be object") }
    }
}
