use crate::collections::invocation::CollectionInvocation;

pub fn interpolate(value: &str, invocation: &CollectionInvocation) -> anyhow::Result<String> {
    let mut result = value.to_string();
    for (key, val) in &invocation.params {
        result = result.replace(&format!("{{{key}}}"), val);
    }
    Ok(result)
}

pub fn interpolate_body(
    body: &serde_json::Value,
    invocation: &CollectionInvocation,
) -> anyhow::Result<serde_json::Value> {
    match body {
        serde_json::Value::String(s) => {
            Ok(serde_json::Value::String(interpolate(s, invocation)?))
        }
        serde_json::Value::Object(map) => {
            let mut result = serde_json::Map::new();
            for (key, val) in map {
                result.insert(key.clone(), interpolate_body(val, invocation)?);
            }
            Ok(serde_json::Value::Object(result))
        }
        serde_json::Value::Array(arr) => {
            let result: anyhow::Result<Vec<_>> = arr
                .iter()
                .map(|v| interpolate_body(v, invocation))
                .collect();
            Ok(serde_json::Value::Array(result?))
        }
        other => Ok(other.clone()),
    }
}