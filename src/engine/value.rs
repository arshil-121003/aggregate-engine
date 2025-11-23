use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(IndexMap<String, Value>),
}

pub type Doc = IndexMap<String, Value>;

pub fn get_by_path<'a>(doc: &'a Doc, path: &str) -> Option<&'a Value> {
    // ✅ fix: start from a "virtual root" reference
    let mut cur: &Value = unsafe { &*(&Value::Object(doc.clone()) as *const Value) };

    for key in path.split('.') {
        match cur {
            Value::Object(map) => cur = map.get(key)?,
            _ => return None,
        }
    }
    Some(cur)
}


pub fn set_by_path(doc: &mut Doc, path: &str, val: Value) {
    let mut cur = doc;
    let mut parts = path.split('.').peekable();
    while let Some(p) = parts.next() {
        if parts.peek().is_none() {
            cur.insert(p.to_string(), val);
            return;
        }
        cur = match cur.entry(p.to_string()).or_insert_with(|| Value::Object(IndexMap::new())) {
            Value::Object(map) => map,
            _ => panic!("Path conflict at {p}"),
        };
    }
}
