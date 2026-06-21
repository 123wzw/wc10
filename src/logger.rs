use serde::{Deserialize, Serialize};
use std::io::Write;

use crate::rules::MergeStrategy;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeLogEntry {
    pub level: LogLevel,
    pub timestamp: String,
    pub field: String,
    pub action: String,
    pub strategy: Option<String>,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub message: String,
}

impl std::fmt::Display for MergeLogEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let strategy_str = self
            .strategy
            .as_ref()
            .map(|s| format!(" [strategy:{}]", s))
            .unwrap_or_default();
        write!(
            f,
            "[{}] [{}] {}{}: {}",
            self.timestamp, self.level, self.action, strategy_str, self.message
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct MergeLogger {
    pub entries: Vec<MergeLogEntry>,
}

impl MergeLogger {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn timestamp() -> String {
        let now = chrono_like_timestamp();
        now
    }

    pub fn field_overridden(
        &mut self,
        field: &str,
        strategy: MergeStrategy,
        old_value: &str,
        new_value: &str,
    ) {
        self.entries.push(MergeLogEntry {
            level: LogLevel::Info,
            timestamp: Self::timestamp(),
            field: field.to_string(),
            action: "OVERRIDE".to_string(),
            strategy: Some(strategy.to_string()),
            old_value: Some(old_value.to_string()),
            new_value: Some(new_value.to_string()),
            message: format!(
                "Field '{}' overridden from '{}' to '{}'",
                field, old_value, new_value
            ),
        });
    }

    pub fn field_kept_base(&mut self, field: &str, strategy: MergeStrategy, value: &str) {
        self.entries.push(MergeLogEntry {
            level: LogLevel::Info,
            timestamp: Self::timestamp(),
            field: field.to_string(),
            action: "KEEP_BASE".to_string(),
            strategy: Some(strategy.to_string()),
            old_value: Some(value.to_string()),
            new_value: Some(value.to_string()),
            message: format!(
                "Field '{}' kept base value '{}' (forbid_override/keep_base)",
                field, value
            ),
        });
    }

    pub fn field_summed(
        &mut self,
        field: &str,
        base_value: &str,
        override_value: &str,
        result: &str,
    ) {
        self.entries.push(MergeLogEntry {
            level: LogLevel::Info,
            timestamp: Self::timestamp(),
            field: field.to_string(),
            action: "SUM".to_string(),
            strategy: Some("sum".to_string()),
            old_value: Some(base_value.to_string()),
            new_value: Some(result.to_string()),
            message: format!(
                "Field '{}' summed: {} + {} = {}",
                field, base_value, override_value, result
            ),
        });
    }

    pub fn field_appended(
        &mut self,
        field: &str,
        base_len: usize,
        override_len: usize,
        result_len: usize,
    ) {
        self.entries.push(MergeLogEntry {
            level: LogLevel::Info,
            timestamp: Self::timestamp(),
            field: field.to_string(),
            action: "APPEND".to_string(),
            strategy: Some("append".to_string()),
            old_value: Some(format!("[{} items]", base_len)),
            new_value: Some(format!("[{} items]", result_len)),
            message: format!(
                "Field '{}' appended: {} + {} = {} items",
                field, base_len, override_len, result_len
            ),
        });
    }

    pub fn field_added(&mut self, field: &str, value: &str, source: &str) {
        self.entries.push(MergeLogEntry {
            level: LogLevel::Info,
            timestamp: Self::timestamp(),
            field: field.to_string(),
            action: "ADD".to_string(),
            strategy: None,
            old_value: None,
            new_value: Some(value.to_string()),
            message: format!("Field '{}' added with value '{}' from {}", field, value, source),
        });
    }

    pub fn field_skipped(&mut self, field: &str, reason: &str) {
        self.entries.push(MergeLogEntry {
            level: LogLevel::Info,
            timestamp: Self::timestamp(),
            field: field.to_string(),
            action: "SKIP".to_string(),
            strategy: None,
            old_value: None,
            new_value: None,
            message: format!("Field '{}' skipped: {}", field, reason),
        });
    }

    pub fn warn_conflict(&mut self, field: &str, message: &str) {
        self.entries.push(MergeLogEntry {
            level: LogLevel::Warn,
            timestamp: Self::timestamp(),
            field: field.to_string(),
            action: "CONFLICT".to_string(),
            strategy: None,
            old_value: None,
            new_value: None,
            message: format!("Conflict at field '{}': {}", field, message),
        });
    }

    pub fn warn_type_mismatch(&mut self, field: &str, base_type: &str, override_type: &str) {
        self.entries.push(MergeLogEntry {
            level: LogLevel::Warn,
            timestamp: Self::timestamp(),
            field: field.to_string(),
            action: "TYPE_MISMATCH".to_string(),
            strategy: None,
            old_value: None,
            new_value: None,
            message: format!(
                "Type mismatch at field '{}': base={}, override={}",
                field, base_type, override_type
            ),
        });
    }

    pub fn error_violation(&mut self, field: &str, message: &str) {
        self.entries.push(MergeLogEntry {
            level: LogLevel::Error,
            timestamp: Self::timestamp(),
            field: field.to_string(),
            action: "RULE_VIOLATION".to_string(),
            strategy: None,
            old_value: None,
            new_value: None,
            message: format!("Rule violation at field '{}': {}", field, message),
        });
    }

    pub fn info(&mut self, field: &str, message: &str) {
        self.entries.push(MergeLogEntry {
            level: LogLevel::Info,
            timestamp: Self::timestamp(),
            field: field.to_string(),
            action: "INFO".to_string(),
            strategy: None,
            old_value: None,
            new_value: None,
            message: message.to_string(),
        });
    }

    pub fn print(&self) {
        println!("\n{}", "=".repeat(80));
        println!("{}", "MERGE LOG REPORT");
        println!("{}", "=".repeat(80));
        for entry in &self.entries {
            let prefix = match entry.level {
                LogLevel::Info => "  ℹ️",
                LogLevel::Warn => "  ⚠️",
                LogLevel::Error => "  ❌",
            };
            println!("{} {}", prefix, entry);
        }
        println!("{}", "=".repeat(80));
        println!(
            "Summary: {} entries ({} info, {} warn, {} error)",
            self.entries.len(),
            self.entries.iter().filter(|e| e.level == LogLevel::Info).count(),
            self.entries.iter().filter(|e| e.level == LogLevel::Warn).count(),
            self.entries.iter().filter(|e| e.level == LogLevel::Error).count()
        );
        println!("{}", "=".repeat(80));
    }

    pub fn write_to_file(&self, path: &str) -> Result<(), std::io::Error> {
        let mut file = std::fs::File::create(path)?;
        writeln!(file, "# Merge Log Report")?;
        writeln!(file, "# Generated: {}", Self::timestamp())?;
        writeln!(file)?;
        for entry in &self.entries {
            writeln!(file, "{}", entry)?;
        }
        Ok(())
    }

    pub fn has_errors(&self) -> bool {
        self.entries.iter().any(|e| e.level == LogLevel::Error)
    }

    pub fn has_warnings(&self) -> bool {
        self.entries.iter().any(|e| e.level == LogLevel::Warn)
    }
}

fn chrono_like_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    let millis = duration.subsec_millis();
    let year = 1970 + secs / 31536000;
    let rem = secs % 31536000;
    let month = (rem / 2592000) + 1;
    let day = ((rem % 2592000) / 86400) + 1;
    let hour = (rem % 86400) / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
        year, month, day, hour, min, sec, millis
    )
}
