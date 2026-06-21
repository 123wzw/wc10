use serde_json::Value as JsonValue;

use crate::errors::MergeError;

pub fn json_to_toml(json_val: &JsonValue) -> Result<toml::Value, MergeError> {
    Ok(convert_value(json_val))
}

pub fn json_to_toml_string(json_val: &JsonValue) -> Result<String, MergeError> {
    let toml_val = json_to_toml(json_val)?;
    let serialized = toml::to_string_pretty(&toml_val)?;
    Ok(serialized)
}

pub fn write_toml_file(json_val: &JsonValue, path: &str) -> Result<(), MergeError> {
    let toml_str = json_to_toml_string(json_val)?;
    std::fs::write(path, toml_str).map_err(|e| MergeError::WriteOutputFile {
        path: path.to_string(),
        source: e,
    })?;
    Ok(())
}

fn convert_value(v: &JsonValue) -> toml::Value {
    match v {
        JsonValue::Null => toml::Value::String("".to_string()),
        JsonValue::Bool(b) => toml::Value::Boolean(*b),
        JsonValue::Number(n) => {
            if let Some(i) = n.as_i64() {
                toml::Value::Integer(i)
            } else if let Some(u) = n.as_u64() {
                if u <= i64::MAX as u64 {
                    toml::Value::Integer(u as i64)
                } else {
                    toml::Value::String(u.to_string())
                }
            } else if let Some(f) = n.as_f64() {
                if f.is_finite() && f.fract() == 0.0 && f.abs() < (i64::MAX as f64) {
                    toml::Value::Integer(f as i64)
                } else {
                    toml::Value::Float(f)
                }
            } else {
                toml::Value::String(n.to_string())
            }
        }
        JsonValue::String(s) => toml::Value::String(s.clone()),
        JsonValue::Array(arr) => convert_array(arr),
        JsonValue::Object(obj) => convert_object(obj),
    }
}

fn convert_array(arr: &[JsonValue]) -> toml::Value {
    if arr.is_empty() {
        return toml::Value::Array(Vec::new());
    }

    let all_objects = arr.iter().all(|v| v.is_object());

    if all_objects {
        let tables: Vec<toml::value::Table> = arr
            .iter()
            .filter_map(|v| match convert_value(v) {
                toml::Value::Table(t) => Some(t),
                _ => None,
            })
            .collect();
        toml::Value::Array(
            tables
                .into_iter()
                .map(toml::Value::Table)
                .collect(),
        )
    } else {
        let homogenous = check_homogenous_array(arr);
        if homogenous {
            toml::Value::Array(arr.iter().map(convert_value).collect())
        } else {
            let converted: Vec<toml::Value> = arr
                .iter()
                .map(|v| match v {
                    JsonValue::Object(_) | JsonValue::Array(_) => convert_value(v),
                    JsonValue::Null => toml::Value::String("".to_string()),
                    other => toml::Value::String(json_value_to_toml_string_fallback(other)),
                })
                .collect();
            toml::Value::Array(converted)
        }
    }
}

fn check_homogenous_array(arr: &[JsonValue]) -> bool {
    if arr.is_empty() {
        return true;
    }

    let first_type = get_json_value_type(&arr[0]);
    arr.iter().all(|v| get_json_value_type(v) == first_type)
}

fn get_json_value_type(v: &JsonValue) -> &'static str {
    match v {
        JsonValue::Null => "null",
        JsonValue::Bool(_) => "bool",
        JsonValue::Number(n) => {
            if n.is_i64() || n.is_u64() {
                "integer"
            } else {
                "float"
            }
        }
        JsonValue::String(_) => "string",
        JsonValue::Array(_) => "array",
        JsonValue::Object(_) => "object",
    }
}

fn json_value_to_toml_string_fallback(v: &JsonValue) -> String {
    match v {
        JsonValue::Null => "".to_string(),
        JsonValue::Bool(b) => b.to_string(),
        JsonValue::Number(n) => n.to_string(),
        JsonValue::String(s) => s.clone(),
        JsonValue::Array(_) | JsonValue::Object(_) => {
            serde_json::to_string(v).unwrap_or_default()
        }
    }
}

fn convert_object(obj: &serde_json::Map<String, JsonValue>) -> toml::Value {
    let mut table = toml::value::Table::new();
    for (key, value) in obj {
        let toml_key = sanitize_toml_key(key);
        match value {
            JsonValue::Object(nested_obj) => {
                let nested_table = match convert_object(nested_obj) {
                    toml::Value::Table(t) => t,
                    _ => toml::value::Table::new(),
                };
                table.insert(toml_key, toml::Value::Table(nested_table));
            }
            JsonValue::Array(arr) => {
                table.insert(toml_key, convert_array(arr));
            }
            other => {
                table.insert(toml_key, convert_value(other));
            }
        }
    }
    toml::Value::Table(table)
}

fn sanitize_toml_key(key: &str) -> String {
    if key.is_empty() {
        return "empty_key".to_string();
    }

    let starts_valid = key
        .chars()
        .next()
        .map(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        .unwrap_or(false);

    let all_valid = key.chars().all(|c| {
        c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.'
    });

    if starts_valid && all_valid {
        key.to_string()
    } else {
        format!("\"{}\"", escape_toml_string(key))
    }
}

fn escape_toml_string(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            c if (c as u32) < 0x20 => result.push_str(&format!("\\u{:04x}", c as u32)),
            c => result.push(c),
        }
    }
    result
}
