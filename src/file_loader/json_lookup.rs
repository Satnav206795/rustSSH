use serde_json::Value;

pub fn to_string(json_obj: &Value, lookup_values: Vec<&str>) -> String {
    let mut current = json_obj;

    for key in lookup_values {
        current = &current[key];
    }

    current.as_str().unwrap().to_string()
}

pub fn to_u16(json_obj: &Value, lookup_values: Vec<&str>) -> u16 {
    let mut current = json_obj;

    for key in lookup_values {
        current = &current[key];
    }

    current.as_u64().unwrap() as u16
}