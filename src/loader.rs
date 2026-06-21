use serde_json::Value as JsonValue;
use serde_yaml::Value as YamlValue;

use crate::errors::MergeError;

#[derive(Debug, Clone)]
pub struct ConfigValue(pub JsonValue);

impl ConfigValue {
    pub fn from_yaml_file(path: &str) -> Result<Self, MergeError> {
        let content = std::fs::read_to_string(path).map_err(|e| MergeError::ReadBaseFile {
            path: path.to_string(),
            source: e,
        })?;
        Self::from_yaml_str(&content, path)
    }

    pub fn from_json_file(path: &str) -> Result<Self, MergeError> {
        let content = std::fs::read_to_string(path).map_err(|e| MergeError::ReadOverrideFile {
            path: path.to_string(),
            source: e,
        })?;
        Self::from_json_str(&content, path)
    }

    pub fn from_any_file(path: &str) -> Result<Self, MergeError> {
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        let content = std::fs::read_to_string(path).map_err(|e| MergeError::ReadDiffFile {
            path: path.to_string(),
            source: e,
        })?;

        match ext.as_str() {
            "yaml" | "yml" => {
                let yaml_val: YamlValue =
                    serde_yaml::from_str(&content).map_err(|e| MergeError::ParseDiffYaml {
                        path: path.to_string(),
                        source: e,
                    })?;
                Ok(ConfigValue(yaml_to_json(yaml_val)))
            }
            "json" => {
                let json_val: JsonValue =
                    serde_json::from_str(&content).map_err(|e| MergeError::ParseDiffJson {
                        path: path.to_string(),
                        source: e,
                    })?;
                Ok(ConfigValue(json_val))
            }
            _ => Err(MergeError::UnsupportedDiffFormat {
                path: path.to_string(),
            }),
        }
    }

    pub fn from_yaml_str(content: &str, path: &str) -> Result<Self, MergeError> {
        let yaml_val: YamlValue =
            serde_yaml::from_str(content).map_err(|e| MergeError::ParseBaseYaml {
                path: path.to_string(),
                source: e,
            })?;
        let json_val = yaml_to_json(yaml_val);
        Ok(ConfigValue(json_val))
    }

    pub fn from_json_str(content: &str, path: &str) -> Result<Self, MergeError> {
        let json_val: JsonValue =
            serde_json::from_str(content).map_err(|e| MergeError::ParseOverrideJson {
                path: path.to_string(),
                source: e,
            })?;
        Ok(ConfigValue(json_val))
    }

    pub fn as_json(&self) -> &JsonValue {
        &self.0
    }

    pub fn into_json(self) -> JsonValue {
        self.0
    }

    pub fn get_type_name(&self) -> &'static str {
        get_value_type(&self.0)
    }
}

pub fn yaml_to_json(yaml_val: YamlValue) -> JsonValue {
    match yaml_val {
        YamlValue::Null => JsonValue::Null,
        YamlValue::Bool(b) => JsonValue::Bool(b),
        YamlValue::Number(n) => {
            if let Some(i) = n.as_i64() {
                JsonValue::from(i)
            } else if let Some(f) = n.as_f64() {
                normalize_json_number_from_float(f)
            } else {
                JsonValue::String(n.to_string())
            }
        }
        YamlValue::String(s) => JsonValue::String(s),
        YamlValue::Sequence(seq) => {
            JsonValue::Array(seq.into_iter().map(yaml_to_json).collect())
        }
        YamlValue::Mapping(map) => {
            let mut obj = serde_json::Map::new();
            for (k, v) in map {
                let key_str = match k {
                    YamlValue::String(s) => s,
                    YamlValue::Number(n) => n.to_string(),
                    YamlValue::Bool(b) => b.to_string(),
                    YamlValue::Null => "null".to_string(),
                    _ => serde_yaml::to_string(&k).unwrap_or_else(|_| "unknown_key".to_string()).trim().to_string(),
                };
                obj.insert(key_str, yaml_to_json(v));
            }
            JsonValue::Object(obj)
        }
        YamlValue::Tagged(t) => yaml_to_json(t.value),
    }
}

fn normalize_json_number_from_float(f: f64) -> JsonValue {
    if f.is_finite() && f.fract() == 0.0 && f.abs() < (i64::MAX as f64) {
        JsonValue::from(f as i64)
    } else {
        JsonValue::from(f)
    }
}

pub fn get_value_type(v: &JsonValue) -> &'static str {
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

pub fn value_to_string(v: &JsonValue) -> String {
    match v {
        JsonValue::Null => "null".to_string(),
        JsonValue::Bool(b) => b.to_string(),
        JsonValue::Number(n) => n.to_string(),
        JsonValue::String(s) => s.clone(),
        JsonValue::Array(arr) => format!("[array with {} items]", arr.len()),
        JsonValue::Object(obj) => format!("[object with {} keys]", obj.len()),
    }
}

pub fn get_nested_value<'a>(value: &'a JsonValue, path: &str) -> Option<&'a JsonValue> {
    if path.is_empty() {
        return Some(value);
    }
    let parts: Vec<&str> = path.split('.').collect();
    let mut current = value;
    for part in parts {
        match current {
            JsonValue::Object(obj) => {
                current = obj.get(part)?;
            }
            JsonValue::Array(arr) => {
                let idx: usize = part.parse().ok()?;
                current = arr.get(idx)?;
            }
            _ => return None,
        }
    }
    Some(current)
}
