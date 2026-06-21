use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::errors::MergeError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MergeStrategy {
    Override,
    MustMerge,
    ForbidOverride,
    Sum,
    Append,
    KeepBase,
}

impl Default for MergeStrategy {
    fn default() -> Self {
        MergeStrategy::Override
    }
}

impl std::fmt::Display for MergeStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            MergeStrategy::Override => "override",
            MergeStrategy::MustMerge => "must_merge",
            MergeStrategy::ForbidOverride => "forbid_override",
            MergeStrategy::Sum => "sum",
            MergeStrategy::Append => "append",
            MergeStrategy::KeepBase => "keep_base",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for MergeStrategy {
    type Err = MergeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "override" => Ok(MergeStrategy::Override),
            "must_merge" => Ok(MergeStrategy::MustMerge),
            "forbid_override" => Ok(MergeStrategy::ForbidOverride),
            "sum" => Ok(MergeStrategy::Sum),
            "append" => Ok(MergeStrategy::Append),
            "keep_base" => Ok(MergeStrategy::KeepBase),
            other => Err(MergeError::InvalidRuleDefinition {
                message: format!("Unknown merge strategy: '{}'", other),
            }),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleEntry {
    pub strategy: MergeStrategy,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MergeRules {
    #[serde(default)]
    pub default_strategy: Option<MergeStrategy>,

    #[serde(default)]
    pub rules: HashMap<String, RuleEntry>,

    #[serde(default)]
    pub strict_mode: bool,
}

impl MergeRules {
    pub fn from_yaml_file(path: &str) -> Result<Self, MergeError> {
        let content = std::fs::read_to_string(path).map_err(|e| MergeError::ReadRulesFile {
            path: path.to_string(),
            source: e,
        })?;
        Self::from_yaml_str(&content, path)
    }

    pub fn from_yaml_str(content: &str, path: &str) -> Result<Self, MergeError> {
        let rules: MergeRules =
            serde_yaml::from_str(content).map_err(|e| MergeError::ParseRulesYaml {
                path: path.to_string(),
                source: e,
            })?;
        rules.validate()?;
        Ok(rules)
    }

    pub fn validate(&self) -> Result<(), MergeError> {
        for (field, entry) in &self.rules {
            if field.is_empty() {
                return Err(MergeError::InvalidRuleDefinition {
                    message: "Field path cannot be empty".to_string(),
                });
            }
            let _ = entry.strategy;
        }
        Ok(())
    }

    pub fn get_strategy(&self, field_path: &str) -> MergeStrategy {
        self.rules
            .get(field_path)
            .map(|e| e.strategy)
            .or_else(|| self.get_prefix_strategy(field_path))
            .unwrap_or_else(|| self.default_strategy.unwrap_or(MergeStrategy::Override))
    }

    fn get_prefix_strategy(&self, field_path: &str) -> Option<MergeStrategy> {
        let parts: Vec<&str> = field_path.split('.').collect();
        for i in (0..parts.len()).rev() {
            let prefix = parts[0..=i].join(".");
            if let Some(entry) = self.rules.get(&format!("{}.*", prefix)) {
                return Some(entry.strategy);
            }
        }
        None
    }

    pub fn is_sum_field(&self, field_path: &str) -> bool {
        matches!(self.get_strategy(field_path), MergeStrategy::Sum)
    }

    pub fn is_forbid_override_field(&self, field_path: &str) -> bool {
        matches!(
            self.get_strategy(field_path),
            MergeStrategy::ForbidOverride
        )
    }

    pub fn is_must_merge_field(&self, field_path: &str) -> bool {
        matches!(self.get_strategy(field_path), MergeStrategy::MustMerge)
    }

    pub fn sum_fields(&self) -> Vec<String> {
        self.rules
            .iter()
            .filter(|(_, e)| matches!(e.strategy, MergeStrategy::Sum))
            .map(|(k, _)| k.clone())
            .collect()
    }

    pub fn forbid_override_fields(&self) -> Vec<String> {
        self.rules
            .iter()
            .filter(|(_, e)| matches!(e.strategy, MergeStrategy::ForbidOverride))
            .map(|(k, _)| k.clone())
            .collect()
    }

    pub fn must_merge_fields(&self) -> Vec<String> {
        self.rules
            .iter()
            .filter(|(_, e)| matches!(e.strategy, MergeStrategy::MustMerge))
            .map(|(k, _)| k.clone())
            .collect()
    }
}
