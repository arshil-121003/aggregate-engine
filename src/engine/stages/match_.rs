use super::super::expr::eval_expr;
use super::super::value::{Doc, Value};
use serde_json::Value as J;

pub struct Match { query: J }

impl Match {
    pub fn new(query: J) -> Self { Self { query } }

    fn doc_matches(&self, doc: &Doc) -> bool {
        // Support direct predicates and $expr
        if let Some(expr) = self.query.get("$expr") {
            return matches!(eval_expr(expr, doc), Value::Bool(true));
        }
        // Basic field: { a: 5 } or { a: { $gt: 3 } }
        if let J::Object(o) = &self.query {
            for (k,v) in o {
                if k == "$and" || k=="$or" || k=="$nor" {
                    // could route via expr; for now use expr form
                    let wrapped = J::Object([(k.clone(), v.clone())].into_iter().collect());
                    if !matches!(eval_expr(&wrapped, doc), Value::Bool(true)) { return false; }
                } else {
                    let lhs = super::super::value::get_by_path(doc, k).cloned().unwrap_or(Value::Null);
                    match v {
                        J::Object(op) if op.len()==1 => {
                            let (name, arg) = op.iter().next().unwrap();
                            let wrapped = J::Object([(name.clone(), J::Array(vec![to_json(lhs.clone()), arg.clone()]))].into_iter().collect());
                            if !matches!(eval_expr(&wrapped, doc), Value::Bool(true)) { return false; }
                        }
                        _ => if to_json(lhs) != v.clone() { return false; }
                    }
                }
            }
            true
        } else { false }
    }
}

fn to_json(v: Value) -> J { serde_json::to_value(v).unwrap() }

impl super::super::super::engine::stages::Stage for Match {
    fn name(&self) -> &'static str { "$match" }
    fn apply(&self, input: Box<dyn Iterator<Item=Doc>>) -> Box<dyn Iterator<Item=Doc>> {
        let q = self.query.clone();
        Box::new(input.filter(move |d| {
            let m = Match::new(q.clone());
            m.doc_matches(d)
        }))
    }
}
