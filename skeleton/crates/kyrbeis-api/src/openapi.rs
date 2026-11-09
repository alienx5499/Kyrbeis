//! OpenAPI document built from the route table (API-6.1).
use crate::routes::table::RouteDef;
use serde_json::{Map, Value, json};

pub fn document(table: &[RouteDef]) -> Value {
    let mut paths: Map<String, Value> = Map::new();
    for def in table {
        let method = def.method.as_str().to_lowercase();
        let op = json!({
            "summary": def.summary,
            "x-requires-write-token": def.write,
            "responses": { "default": { "description": "JSON result or error body" } },
        });
        let entry = paths
            .entry(def.path.to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(obj) = entry.as_object_mut() {
            obj.insert(method, op);
        }
    }
    json!({
        "openapi": "3.0.3",
        "info": { "title": "Kyrbeis API", "version": "0.1.0" },
        "paths": paths,
    })
}
