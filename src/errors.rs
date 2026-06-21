use thiserror::Error;

#[derive(Error, Debug)]
pub enum MergeError {
    #[error("[E1001] Failed to read base file '{path}': {source}")]
    ReadBaseFile {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("[E1002] Failed to read override file '{path}': {source}")]
    ReadOverrideFile {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("[E1003] Failed to read rules file '{path}': {source}")]
    ReadRulesFile {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("[E2001] Failed to parse base YAML file '{path}': {source}")]
    ParseBaseYaml {
        path: String,
        #[source]
        source: serde_yaml::Error,
    },

    #[error("[E2002] Failed to parse override JSON file '{path}': {source}")]
    ParseOverrideJson {
        path: String,
        #[source]
        source: serde_json::Error,
    },

    #[error("[E2003] Failed to parse rules YAML file '{path}': {source}")]
    ParseRulesYaml {
        path: String,
        #[source]
        source: serde_yaml::Error,
    },

    #[error("[E2004] Failed to serialize output TOML: {source}")]
    SerializeToml {
        #[from]
        source: toml::ser::Error,
    },

    #[error("[E3001] Rule validation failed: field '{field}' is marked as forbid_override but override value was provided")]
    ForbidOverrideViolation { field: String },

    #[error("[E3002] Rule validation failed: field '{field}' is marked as must_merge but missing from both base and override")]
    MustMergeMissing { field: String },

    #[error("[E3003] Rule validation failed: field '{field}' is marked as sum but base value is not a number")]
    SumBaseNotNumber { field: String },

    #[error("[E3004] Rule validation failed: field '{field}' is marked as sum but override value is not a number")]
    SumOverrideNotNumber { field: String },

    #[error("[E3005] Type conflict at field '{field}': base type is {base_type}, override type is {override_type}")]
    TypeConflict {
        field: String,
        base_type: String,
        override_type: String,
    },

    #[error("[E3006] Invalid rule definition: {message}")]
    InvalidRuleDefinition { message: String },

    #[error("[E4001] Failed to write output file '{path}': {source}")]
    WriteOutputFile {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("[E5001] Internal error: {message}")]
    InternalError { message: String },

    #[error("[E6001] Failed to read diff file '{path}': {source}")]
    ReadDiffFile {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("[E6002] Failed to parse diff YAML file '{path}': {source}")]
    ParseDiffYaml {
        path: String,
        #[source]
        source: serde_yaml::Error,
    },

    #[error("[E6003] Failed to parse diff JSON file '{path}': {source}")]
    ParseDiffJson {
        path: String,
        #[source]
        source: serde_json::Error,
    },

    #[error("[E6004] Unsupported file format for diff: '{path}', only YAML and JSON are supported")]
    UnsupportedDiffFormat { path: String },

    #[error("[E7001] Failed to write HTML report '{path}': {source}")]
    WriteHtmlReport {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

impl MergeError {
    pub fn code(&self) -> &'static str {
        match self {
            MergeError::ReadBaseFile { .. } => "E1001",
            MergeError::ReadOverrideFile { .. } => "E1002",
            MergeError::ReadRulesFile { .. } => "E1003",
            MergeError::ParseBaseYaml { .. } => "E2001",
            MergeError::ParseOverrideJson { .. } => "E2002",
            MergeError::ParseRulesYaml { .. } => "E2003",
            MergeError::SerializeToml { .. } => "E2004",
            MergeError::ForbidOverrideViolation { .. } => "E3001",
            MergeError::MustMergeMissing { .. } => "E3002",
            MergeError::SumBaseNotNumber { .. } => "E3003",
            MergeError::SumOverrideNotNumber { .. } => "E3004",
            MergeError::TypeConflict { .. } => "E3005",
            MergeError::InvalidRuleDefinition { .. } => "E3006",
            MergeError::WriteOutputFile { .. } => "E4001",
            MergeError::InternalError { .. } => "E5001",
            MergeError::ReadDiffFile { .. } => "E6001",
            MergeError::ParseDiffYaml { .. } => "E6002",
            MergeError::ParseDiffJson { .. } => "E6003",
            MergeError::UnsupportedDiffFormat { .. } => "E6004",
            MergeError::WriteHtmlReport { .. } => "E7001",
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            MergeError::ReadBaseFile { .. } => 1,
            MergeError::ReadOverrideFile { .. } => 2,
            MergeError::ReadRulesFile { .. } => 3,
            MergeError::ParseBaseYaml { .. } => 11,
            MergeError::ParseOverrideJson { .. } => 12,
            MergeError::ParseRulesYaml { .. } => 13,
            MergeError::SerializeToml { .. } => 14,
            MergeError::ForbidOverrideViolation { .. } => 21,
            MergeError::MustMergeMissing { .. } => 22,
            MergeError::SumBaseNotNumber { .. } => 23,
            MergeError::SumOverrideNotNumber { .. } => 24,
            MergeError::TypeConflict { .. } => 25,
            MergeError::InvalidRuleDefinition { .. } => 26,
            MergeError::WriteOutputFile { .. } => 31,
            MergeError::InternalError { .. } => 99,
            MergeError::ReadDiffFile { .. } => 41,
            MergeError::ParseDiffYaml { .. } => 42,
            MergeError::ParseDiffJson { .. } => 43,
            MergeError::UnsupportedDiffFormat { .. } => 44,
            MergeError::WriteHtmlReport { .. } => 51,
        }
    }
}
