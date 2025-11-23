use super::stages::{Registry, Stage};
use super::value::Doc;
use serde_json::Value as J;



pub fn run_pipeline(reg: &Registry, data: Vec<Doc>, pipeline: Vec<J>) -> Vec<Doc> {
    let mut iter: Box<dyn Iterator<Item=Doc>> = Box::new(data.into_iter());
    for s in pipeline {
        let stage = reg.build(&s);
        iter = stage.apply(iter);
    }
    iter.collect()
}
