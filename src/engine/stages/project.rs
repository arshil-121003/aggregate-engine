use super::super::value::{Doc, Value, set_by_path};
use super::super::expr::eval_expr;
use serde_json::Value as J;

pub struct Project { spec: J }

impl Project {
    pub fn new(spec: J) -> Self { Self { spec } }
}

impl super::Stage for Project {
    fn name(&self) -> &'static str { "$project" }
    fn apply(&self, input: Box<dyn Iterator<Item=Doc>>) -> Box<dyn Iterator<Item=Doc>> {
        let spec = self.spec.clone();
        Box::new(input.map(move |doc| {
            // Only expression-style projections here (no include/exclude mix)
            let mut out = indexmap::IndexMap::new();
            if let J::Object(o) = &spec {
                for (k,v) in o {
                    let val = match v {
                        J::Bool(true) => doc.get(k).cloned().unwrap_or(Value::Null),
                        _ => eval_expr(v, &doc)
                    };
                    set_by_path(&mut out, k, val);
                }
            }
            out
        }))
    }
}
