use anyhow::Result;
use serde_json::Value;

pub fn sort_json(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut sorted = serde_json::Map::new();
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for key in keys {
                sorted.insert(key.clone(), sort_json(&map[key]));
            }
            Value::Object(sorted)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(sort_json).collect()),
        other => other.clone(),
    }
}

pub fn sort_json_file(content: &str) -> Result<String> {
    let value: Value = serde_json::from_str(content)?;
    let sorted = sort_json(&value);
    let output = serde_json::to_string_pretty(&sorted)?;
    Ok(format!("{}\n", output))
}
