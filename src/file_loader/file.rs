use std::fs;
use serde_json::Value;

pub fn load_json(path: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(path)?;

    let json: Value = serde_json::from_str(&contents)?;

    Ok(json)
}
