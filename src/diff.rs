use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::collections::BTreeMap;

use crate::loader::{get_value_type, value_to_string};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffType {
    Added,
    Removed,
    Modified,
    TypeChanged,
    Unchanged,
}

impl std::fmt::Display for DiffType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            DiffType::Added => "ADDED",
            DiffType::Removed => "REMOVED",
            DiffType::Modified => "MODIFIED",
            DiffType::TypeChanged => "TYPE_CHANGED",
            DiffType::Unchanged => "UNCHANGED",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffEntry {
    pub path: String,
    pub diff_type: DiffType,
    pub old_type: Option<String>,
    pub new_type: Option<String>,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub children: Vec<DiffEntry>,
    pub is_leaf: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiffResult {
    pub entries: Vec<DiffEntry>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DiffSummary {
    pub added: usize,
    pub removed: usize,
    pub modified: usize,
    pub type_changed: usize,
    pub unchanged: usize,
}

impl DiffSummary {
    pub fn total_changes(&self) -> usize {
        self.added + self.removed + self.modified + self.type_changed
    }

    pub fn total_fields(&self) -> usize {
        self.total_changes() + self.unchanged
    }
}

pub fn diff_values(left: &JsonValue, right: &JsonValue) -> DiffResult {
    let mut entries = Vec::new();
    diff_recursive(left, right, "", &mut entries);
    DiffResult { entries }
}

fn diff_recursive(left: &JsonValue, right: &JsonValue, path: &str, out: &mut Vec<DiffEntry>) {
    match (left, right) {
        (JsonValue::Object(left_obj), JsonValue::Object(right_obj)) => {
            let mut all_keys = std::collections::BTreeSet::new();
            all_keys.extend(left_obj.keys().cloned());
            all_keys.extend(right_obj.keys().cloned());

            let mut children = Vec::new();
            let mut has_changes = false;

            for key in all_keys {
                let child_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{}.{}", path, key)
                };

                match (left_obj.get(&key), right_obj.get(&key)) {
                    (Some(l), Some(r)) => {
                        let child = diff_value(l, r, &child_path);
                        has_changes = has_changes || child.diff_type != DiffType::Unchanged;
                        children.push(child);
                    }
                    (Some(l), None) => {
                        has_changes = true;
                        children.push(DiffEntry {
                            path: child_path.clone(),
                            diff_type: DiffType::Removed,
                            old_type: Some(get_value_type(l).to_string()),
                            new_type: None,
                            old_value: Some(value_to_string(l)),
                            new_value: None,
                            children: Vec::new(),
                            is_leaf: true,
                        });
                    }
                    (None, Some(r)) => {
                        has_changes = true;
                        children.push(DiffEntry {
                            path: child_path.clone(),
                            diff_type: DiffType::Added,
                            old_type: None,
                            new_type: Some(get_value_type(r).to_string()),
                            old_value: None,
                            new_value: Some(value_to_string(r)),
                            children: Vec::new(),
                            is_leaf: true,
                        });
                    }
                    (None, None) => unreachable!(),
                }
            }

            if !path.is_empty() {
                out.push(DiffEntry {
                    path: path.to_string(),
                    diff_type: if has_changes {
                        DiffType::Modified
                    } else {
                        DiffType::Unchanged
                    },
                    old_type: Some("object".to_string()),
                    new_type: Some("object".to_string()),
                    old_value: None,
                    new_value: None,
                    children,
                    is_leaf: false,
                });
            } else {
                out.extend(children);
            }
        }
        (JsonValue::Array(left_arr), JsonValue::Array(right_arr)) => {
            let mut children = Vec::new();
            let max_len = left_arr.len().max(right_arr.len());

            for i in 0..max_len {
                let child_path = format!("{}[{}]", path, i);
                match (left_arr.get(i), right_arr.get(i)) {
                    (Some(l), Some(r)) => {
                        children.push(diff_value(l, r, &child_path));
                    }
                    (Some(l), None) => {
                        children.push(DiffEntry {
                            path: child_path,
                            diff_type: DiffType::Removed,
                            old_type: Some(get_value_type(l).to_string()),
                            new_type: None,
                            old_value: Some(value_to_string(l)),
                            new_value: None,
                            children: Vec::new(),
                            is_leaf: true,
                        });
                    }
                    (None, Some(r)) => {
                        children.push(DiffEntry {
                            path: child_path,
                            diff_type: DiffType::Added,
                            old_type: None,
                            new_type: Some(get_value_type(r).to_string()),
                            old_value: None,
                            new_value: Some(value_to_string(r)),
                            children: Vec::new(),
                            is_leaf: true,
                        });
                    }
                    (None, None) => unreachable!(),
                }
            }

            let has_changes = children.iter().any(|c| c.diff_type != DiffType::Unchanged);
            out.push(DiffEntry {
                path: path.to_string(),
                diff_type: if has_changes {
                    DiffType::Modified
                } else {
                    DiffType::Unchanged
                },
                old_type: Some("array".to_string()),
                new_type: Some("array".to_string()),
                old_value: Some(format!("[{} items]", left_arr.len())),
                new_value: Some(format!("[{} items]", right_arr.len())),
                children,
                is_leaf: false,
            });
        }
        _ => {
            out.push(diff_value(left, right, path));
        }
    }
}

fn diff_value(left: &JsonValue, right: &JsonValue, path: &str) -> DiffEntry {
    if left.is_object() && right.is_object() {
        let mut out = Vec::new();
        diff_recursive(left, right, path, &mut out);
        return out.into_iter().next().unwrap_or_else(|| DiffEntry {
            path: path.to_string(),
            diff_type: DiffType::Unchanged,
            old_type: Some("object".to_string()),
            new_type: Some("object".to_string()),
            old_value: None,
            new_value: None,
            children: Vec::new(),
            is_leaf: false,
        });
    }

    if left.is_array() && right.is_array() {
        let mut out = Vec::new();
        diff_recursive(left, right, path, &mut out);
        return out.into_iter().next().unwrap_or_else(|| DiffEntry {
            path: path.to_string(),
            diff_type: DiffType::Unchanged,
            old_type: Some("array".to_string()),
            new_type: Some("array".to_string()),
            old_value: Some("[0 items]".to_string()),
            new_value: Some("[0 items]".to_string()),
            children: Vec::new(),
            is_leaf: false,
        });
    }

    let left_type = get_value_type(left);
    let right_type = get_value_type(right);

    if left_type != right_type {
        return DiffEntry {
            path: path.to_string(),
            diff_type: DiffType::TypeChanged,
            old_type: Some(left_type.to_string()),
            new_type: Some(right_type.to_string()),
            old_value: Some(value_to_string(left)),
            new_value: Some(value_to_string(right)),
            children: Vec::new(),
            is_leaf: true,
        };
    }

    if left == right {
        DiffEntry {
            path: path.to_string(),
            diff_type: DiffType::Unchanged,
            old_type: Some(left_type.to_string()),
            new_type: Some(right_type.to_string()),
            old_value: Some(value_to_string(left)),
            new_value: Some(value_to_string(right)),
            children: Vec::new(),
            is_leaf: true,
        }
    } else {
        DiffEntry {
            path: path.to_string(),
            diff_type: DiffType::Modified,
            old_type: Some(left_type.to_string()),
            new_type: Some(right_type.to_string()),
            old_value: Some(value_to_string(left)),
            new_value: Some(value_to_string(right)),
            children: Vec::new(),
            is_leaf: true,
        }
    }
}

impl DiffResult {
    pub fn summary(&self) -> DiffSummary {
        let mut s = DiffSummary::default();
        self.count_recursive(&self.entries, &mut s);
        s
    }

    fn count_recursive(&self, entries: &[DiffEntry], s: &mut DiffSummary) {
        for entry in entries {
            if entry.is_leaf {
                match entry.diff_type {
                    DiffType::Added => s.added += 1,
                    DiffType::Removed => s.removed += 1,
                    DiffType::Modified => s.modified += 1,
                    DiffType::TypeChanged => s.type_changed += 1,
                    DiffType::Unchanged => s.unchanged += 1,
                }
            }
            self.count_recursive(&entry.children, s);
        }
    }

    pub fn format_detailed(&self, no_color: bool) -> String {
        let mut out = String::new();
        let bar = "═".repeat(80);
        out.push_str(&format!("{}\n", bar));
        out.push_str(&format!("{} 结构化差异报告\n", if no_color { "📋" } else { "\x1b[1;36m📋\x1b[0m" }));
        out.push_str(&format!("{}\n", bar));

        if self.entries.is_empty() {
            out.push_str("  两个文件完全相同，没有差异。\n");
            out.push_str(&format!("{}\n", bar));
            return out;
        }

        let mut added_count = 0;
        let mut removed_count = 0;
        let mut modified_count = 0;
        let mut type_changed_count = 0;

        self.format_entries_recursive(&self.entries, "", &mut out, no_color, &mut added_count, &mut removed_count, &mut modified_count, &mut type_changed_count);

        out.push_str(&format!("{}\n", bar));
        out.push_str(&format!(
            "{} 统计: {}新增{}个 | {}删除{}个 | {}修改{}个 | {}类型变化{}个\n",
            if no_color { "📊" } else { "\x1b[1;35m📊\x1b[0m" },
            if no_color { "" } else { "\x1b[32m" }, added_count,
            if no_color { "" } else { "\x1b[0m\x1b[31m" }, removed_count,
            if no_color { "" } else { "\x1b[0m\x1b[33m" }, modified_count,
            if no_color { "" } else { "\x1b[0m\x1b[35m" }, type_changed_count,
        ));
        if !no_color {
            out.push_str("\x1b[0m");
        }
        out.push_str(&format!("{}\n", bar));
        out
    }

    fn format_entries_recursive(
        &self,
        entries: &[DiffEntry],
        prefix: &str,
        out: &mut String,
        no_color: bool,
        added_count: &mut usize,
        removed_count: &mut usize,
        modified_count: &mut usize,
        type_changed_count: &mut usize,
    ) {
        for (i, entry) in entries.iter().enumerate() {
            let is_last = i == entries.len() - 1;
            let connector = if is_last { "└── " } else { "├── " };
            let child_prefix = format!("{}{}", prefix, if is_last { "    " } else { "│   " });

            let (symbol, color) = match entry.diff_type {
                DiffType::Added => {
                    *added_count += 1;
                    ("+ ", if no_color { "" } else { "\x1b[32m" })
                }
                DiffType::Removed => {
                    *removed_count += 1;
                    ("- ", if no_color { "" } else { "\x1b[31m" })
                }
                DiffType::Modified => {
                    if entry.is_leaf {
                        *modified_count += 1;
                    }
                    ("~ ", if no_color { "" } else { "\x1b[33m" })
                }
                DiffType::TypeChanged => {
                    *type_changed_count += 1;
                    ("⚠ ", if no_color { "" } else { "\x1b[35m" })
                }
                DiffType::Unchanged => {
                    ("  ", if no_color { "" } else { "\x1b[90m" })
                }
            };

            let reset = if no_color { "" } else { "\x1b[0m" };

            let field_name = entry.path.split('.').last().unwrap_or(&entry.path);
            let field_display = if field_name.contains('[') {
                field_name.to_string()
            } else if entry.path.contains('.') {
                field_name.to_string()
            } else {
                entry.path.clone()
            };

            out.push_str(&format!("{}{}{}{}{}{}", reset, prefix, connector, color, symbol, reset));

            if !no_color && entry.diff_type != DiffType::Unchanged {
                out.push_str(&format!("\x1b[1m{}\x1b[0m", field_display));
            } else {
                out.push_str(&field_display);
            }

            if entry.is_leaf {
                match entry.diff_type {
                    DiffType::Added => {
                        out.push_str(&format!(" {}→ {}{}",
                            if no_color { "" } else { "\x1b[90m" },
                            if no_color { "" } else { "\x1b[0m\x1b[32m" },
                            entry.new_value.as_deref().unwrap_or("")
                        ));
                    }
                    DiffType::Removed => {
                        out.push_str(&format!(" {}← {}{}",
                            if no_color { "" } else { "\x1b[90m" },
                            if no_color { "" } else { "\x1b[0m\x1b[31m" },
                            entry.old_value.as_deref().unwrap_or("")
                        ));
                    }
                    DiffType::Modified => {
                        out.push_str(&format!(" {}[{} → {}]{}",
                            if no_color { "" } else { "\x1b[90m" },
                            entry.old_value.as_deref().unwrap_or(""),
                            entry.new_value.as_deref().unwrap_or(""),
                            reset
                        ));
                    }
                    DiffType::TypeChanged => {
                        out.push_str(&format!(" {}[{}:{} → {}:{}]{}",
                            if no_color { "" } else { "\x1b[90m" },
                            entry.old_type.as_deref().unwrap_or(""),
                            entry.old_value.as_deref().unwrap_or(""),
                            entry.new_type.as_deref().unwrap_or(""),
                            entry.new_value.as_deref().unwrap_or(""),
                            reset
                        ));
                    }
                    DiffType::Unchanged => {
                        out.push_str(&format!(" {}= {}{}",
                            if no_color { "" } else { "\x1b[90m" },
                            entry.old_value.as_deref().unwrap_or(""),
                            reset
                        ));
                    }
                }
            } else {
                if let (Some(old), Some(new)) = (&entry.old_value, &entry.new_value) {
                    out.push_str(&format!(" {}({} → {}){}",
                        if no_color { "" } else { "\x1b[90m" },
                        old, new, reset
                    ));
                }
            }
            if !no_color {
                out.push_str("\x1b[0m");
            }
            out.push('\n');

            self.format_entries_recursive(
                &entry.children,
                &child_prefix,
                out,
                no_color,
                added_count,
                removed_count,
                modified_count,
                type_changed_count,
            );
        }
    }

    pub fn format_summary(&self, no_color: bool) -> String {
        let s = self.summary();
        let bar = "═".repeat(80);
        let mut out = String::new();
        out.push_str(&format!("{}\n", bar));
        out.push_str(&format!("{} 差异统计摘要\n", if no_color { "📊" } else { "\x1b[1;36m📊\x1b[0m" }));
        out.push_str(&format!("{}\n\n", bar));

        out.push_str(&format!(
            "  {} 新增字段 (ADDED):       {}{} 个{}",
            if no_color { "➕" } else { "\x1b[32m➕\x1b[0m" },
            if no_color { "" } else { "\x1b[1;32m" }, s.added,
            if no_color { "" } else { "\x1b[0m" }
        ));
        if s.added > 0 {
            self.list_fields_by_type(&DiffType::Added, &mut out, no_color);
        }
        out.push('\n');

        out.push_str(&format!(
            "  {} 删除字段 (REMOVED):     {}{} 个{}",
            if no_color { "➖" } else { "\x1b[31m➖\x1b[0m" },
            if no_color { "" } else { "\x1b[1;31m" }, s.removed,
            if no_color { "" } else { "\x1b[0m" }
        ));
        if s.removed > 0 {
            self.list_fields_by_type(&DiffType::Removed, &mut out, no_color);
        }
        out.push('\n');

        out.push_str(&format!(
            "  {} 值修改 (MODIFIED):      {}{} 个{}",
            if no_color { "✏️ " } else { "\x1b[33m✏️ \x1b[0m" },
            if no_color { "" } else { "\x1b[1;33m" }, s.modified,
            if no_color { "" } else { "\x1b[0m" }
        ));
        if s.modified > 0 {
            self.list_fields_by_type(&DiffType::Modified, &mut out, no_color);
        }
        out.push('\n');

        out.push_str(&format!(
            "  {} 类型变化 (TYPE_CHANGED): {}{} 个{}",
            if no_color { "⚠️ " } else { "\x1b[35m⚠️ \x1b[0m" },
            if no_color { "" } else { "\x1b[1;35m" }, s.type_changed,
            if no_color { "" } else { "\x1b[0m" }
        ));
        if s.type_changed > 0 {
            self.list_fields_by_type(&DiffType::TypeChanged, &mut out, no_color);
        }
        out.push('\n');

        out.push_str(&format!(
            "  {} 未变化 (UNCHANGED):     {}{} 个{}\n",
            if no_color { "✅" } else { "\x1b[32m✅\x1b[0m" },
            if no_color { "" } else { "\x1b[1;32m" }, s.unchanged,
            if no_color { "" } else { "\x1b[0m" }
        ));

        out.push_str(&format!("\n{}", bar));
        out.push_str(&format!(
            "\n{} 总计差异: {}{} 处{} (共 {} 个字段)\n",
            if no_color { "📝" } else { "\x1b[1;36m📝\x1b[0m" },
            if no_color { "" } else { "\x1b[1;31m" }, s.total_changes(),
            if no_color { "" } else { "\x1b[0m" },
            s.total_fields()
        ));
        out.push_str(&format!("{}\n", bar));

        out
    }

    fn list_fields_by_type(&self, diff_type: &DiffType, out: &mut String, no_color: bool) {
        let fields: Vec<&DiffEntry> = self.find_by_type(diff_type);
        if fields.is_empty() {
            return;
        }
        out.push('\n');
        for field in &fields {
            let (color, symbol) = match diff_type {
                DiffType::Added => (if no_color { "" } else { "\x1b[32m" }, "+"),
                DiffType::Removed => (if no_color { "" } else { "\x1b[31m" }, "-"),
                DiffType::Modified => (if no_color { "" } else { "\x1b[33m" }, "~"),
                DiffType::TypeChanged => (if no_color { "" } else { "\x1b[35m" }, "⚠"),
                _ => ("", " "),
            };
            let reset = if no_color { "" } else { "\x1b[0m" };
            out.push_str(&format!("      {}{} {}{}", color, symbol, field.path, reset));
            if let (Some(old), Some(new)) = (&field.old_value, &field.new_value) {
                out.push_str(&format!(" {}[{} → {}]{}",
                    if no_color { "" } else { "\x1b[90m" }, old, new, reset
                ));
            } else if let Some(new) = &field.new_value {
                out.push_str(&format!(" {}→ {}{}",
                    if no_color { "" } else { "\x1b[90m" }, new, reset
                ));
            } else if let Some(old) = &field.old_value {
                out.push_str(&format!(" {}← {}{}",
                    if no_color { "" } else { "\x1b[90m" }, old, reset
                ));
            }
            out.push('\n');
        }
    }

    fn find_by_type(&self, diff_type: &DiffType) -> Vec<&DiffEntry> {
        let mut result = Vec::new();
        self.find_recursive(&self.entries, diff_type, &mut result);
        result
    }

    fn find_recursive<'a>(
        &'a self,
        entries: &'a [DiffEntry],
        diff_type: &DiffType,
        result: &mut Vec<&'a DiffEntry>,
    ) {
        for entry in entries {
            if entry.is_leaf && &entry.diff_type == diff_type {
                result.push(entry);
            }
            self.find_recursive(&entry.children, diff_type, result);
        }
    }

    pub fn to_tree_map(&self) -> BTreeMap<String, &DiffEntry> {
        let mut map = BTreeMap::new();
        self.map_recursive(&self.entries, &mut map);
        map
    }

    fn map_recursive<'a>(&'a self, entries: &'a [DiffEntry], map: &mut BTreeMap<String, &'a DiffEntry>) {
        for entry in entries {
            if entry.is_leaf {
                map.insert(entry.path.clone(), entry);
            }
            self.map_recursive(&entry.children, map);
        }
    }
}
