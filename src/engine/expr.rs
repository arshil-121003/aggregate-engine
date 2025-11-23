use super::value::{Doc, Value, get_by_path};
use serde_json::Value as J;

pub fn eval_expr(expr: &J, doc: &Doc) -> Value {
    match expr {
        J::String(s) if s.starts_with('$') => {
            let path = &s[1..];
            get_by_path(doc, path).cloned().unwrap_or(Value::Null)
        }
        J::Object(map) if map.len()==1 => {
            let (op, arg) = map.iter().next().unwrap();
            match op.as_str() {
                "$eq" => bin_bool(arg, doc, |a,b| a==b),
                "$gt" => bin_bool(arg, doc, |a,b| num(a)>num(b)),
                "$gte"=> bin_bool(arg, doc, |a,b| num(a)>=num(b)),
                "$lt" => bin_bool(arg, doc, |a,b| num(a)<num(b)),
                "$lte"=> bin_bool(arg, doc, |a,b| num(a)<=num(b)),
                "$and"=> logical_array(arg, doc, true, false),
                "$or" => logical_array(arg, doc, false, true),
                "$add"=> fold_num(arg, doc, 0.0, |a,b| a+b),
                "$subtract"=> bin_num(arg, doc, |a,b| a-b),
                "$multiply"=> fold_num(arg, doc, 1.0, |a,b| a*b),
                "$divide"=> bin_num(arg, doc, |a,b| a/b),
                _ => Value::Null
            }
        }
        _ => to_value(expr.clone()),
    }
}

fn to_value(j: J) -> Value {
    match j {
        J::Null => Value::Null,
        J::Bool(b) => Value::Bool(b),
        J::Number(n) => Value::Number(n.as_f64().unwrap()),
        J::String(s) => Value::String(s),
        J::Array(a) => Value::Array(a.into_iter().map(to_value).collect()),
        J::Object(o) => {
            let mut m = indexmap::IndexMap::new();
            for (k,v) in o { m.insert(k, to_value(v)); }
            Value::Object(m)
        }
    }
}

fn num(v: Value) -> f64 { match v { Value::Number(n)=>n, Value::String(s)=>s.parse().unwrap_or(0.0), Value::Bool(b)=> if b {1.0} else {0.0}, _=>0.0 } }

fn eval_arg(a: &serde_json::Value, doc: &Doc) -> Value { eval_expr(a, doc) }

fn bin_bool(arg: &serde_json::Value, doc: &Doc, f: impl Fn(Value,Value)->bool) -> Value {
    let arr = arg.as_array().expect("binary op needs array");
    Value::Bool(f(eval_arg(&arr[0], doc), eval_arg(&arr[1], doc)))
}

fn bin_num(arg: &serde_json::Value, doc: &Doc, f: impl Fn(f64,f64)->f64) -> Value {
    let arr = arg.as_array().unwrap();
    Value::Number(f(num(eval_arg(&arr[0], doc)), num(eval_arg(&arr[1], doc))))
}

fn fold_num(arg: &serde_json::Value, doc: &Doc, init: f64, f: impl Fn(f64,f64)->f64) -> Value {
    let arr = arg.as_array().unwrap();
    let mut acc = init;
    for a in arr { acc = f(acc, num(eval_arg(a, doc))); }
    Value::Number(acc)
}

fn logical_array(arg: &serde_json::Value, doc: &Doc, all: bool, short: bool) -> Value {
    let arr = arg.as_array().unwrap();
    for a in arr {
        let v = eval_arg(a, doc);
        let b = matches!(v, Value::Bool(true));
        if short && b { return Value::Bool(true); }
        if all && !b { return Value::Bool(false); }
    }
    Value::Bool(all)
}
