use serde_json::Value as JsonValue;
use std::collections::BTreeMap;

use crate::diff::{DiffEntry, DiffResult};
use crate::errors::MergeError;
use crate::logger::{LogLevel, MergeLogger};
use crate::rules::MergeRules;

pub fn generate_merge_html(
    output_path: &str,
    base: &JsonValue,
    override_val: &JsonValue,
    merged: &JsonValue,
    rules: &MergeRules,
    logger: &MergeLogger,
) -> Result<(), MergeError> {
    let now = chrono_like_timestamp();
    let summary = collect_merge_summary(logger);
    let tree_html = build_merge_tree_html(base, override_val, merged, rules, logger);
    let logs_html = build_logs_html(logger);
    let rules_html = build_rules_html(rules);

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>配置合并报告 - config-merger</title>
<style>
:root {{
    --bg-primary: #1a1a2e;
    --bg-secondary: #16213e;
    --bg-tertiary: #0f3460;
    --text-primary: #eaeaea;
    --text-secondary: #a0a0a0;
    --accent-blue: #00d9ff;
    --accent-green: #00ff88;
    --accent-yellow: #ffd93d;
    --accent-red: #ff4757;
    --accent-orange: #ff9f43;
    --accent-purple: #a55eea;
}}
* {{ margin: 0; padding: 0; box-sizing: border-box; }}
body {{
    font-family: 'Segoe UI', 'Microsoft YaHei', sans-serif;
    background: linear-gradient(135deg, var(--bg-primary), var(--bg-secondary));
    color: var(--text-primary);
    min-height: 100vh;
    line-height: 1.6;
}}
.container {{ max-width: 1400px; margin: 0 auto; padding: 20px; }}
.header {{
    background: linear-gradient(135deg, var(--bg-tertiary), var(--bg-secondary));
    border-radius: 16px;
    padding: 30px;
    margin-bottom: 30px;
    border: 1px solid rgba(0, 217, 255, 0.2);
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
}}
.header h1 {{
    font-size: 28px;
    margin-bottom: 8px;
    background: linear-gradient(90deg, var(--accent-blue), var(--accent-green));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
}}
.header .subtitle {{ color: var(--text-secondary); font-size: 14px; }}
.stats-grid {{
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 16px;
    margin: 20px 0;
}}
.stat-card {{
    background: rgba(255, 255, 255, 0.05);
    border-radius: 12px;
    padding: 20px;
    text-align: center;
    border: 1px solid rgba(255, 255, 255, 0.1);
    transition: transform 0.3s;
}}
.stat-card:hover {{ transform: translateY(-4px); border-color: var(--accent-blue); }}
.stat-card .number {{ font-size: 32px; font-weight: bold; margin-bottom: 8px; }}
.stat-card.added .number {{ color: var(--accent-green); }}
.stat-card.removed .number {{ color: var(--accent-red); }}
.stat-card.modified .number {{ color: var(--accent-yellow); }}
.stat-card.conflict .number {{ color: var(--accent-orange); }}
.stat-card.error .number {{ color: var(--accent-red); }}
.stat-card .label {{ color: var(--text-secondary); font-size: 13px; }}
.section {{
    background: rgba(255, 255, 255, 0.03);
    border-radius: 12px;
    padding: 24px;
    margin-bottom: 24px;
    border: 1px solid rgba(255, 255, 255, 0.08);
}}
.section-title {{
    font-size: 20px;
    margin-bottom: 16px;
    padding-bottom: 12px;
    border-bottom: 2px solid var(--accent-blue);
    display: flex;
    align-items: center;
    gap: 10px;
}}
.tree-node {{
    font-family: 'Consolas', 'Monaco', monospace;
    font-size: 14px;
}}
.tree ul {{ list-style: none; padding-left: 24px; position: relative; }}
.tree > ul {{ padding-left: 0; }}
.tree li {{
    position: relative;
    padding: 4px 0;
}}
.tree li::before, .tree li::after {{
    content: '';
    position: absolute;
    left: -16px;
}}
.tree li::before {{
    border-top: 1px solid rgba(255, 255, 255, 0.2);
    top: 14px;
    width: 12px;
    height: 0;
}}
.tree li::after {{
    border-left: 1px solid rgba(255, 255, 255, 0.2);
    height: 100%;
    top: 0;
}}
.tree li:only-child::after {{ height: 14px; }}
.tree li:last-child::after {{ height: 14px; }}
.tree > ul > li::before, .tree > ul > li::after {{ display: none; }}
.field-path {{ color: var(--accent-blue); font-weight: 600; }}
.field-value {{ color: var(--text-primary); }}
.badge {{
    display: inline-block;
    padding: 2px 8px;
    border-radius: 4px;
    font-size: 11px;
    font-weight: 600;
    margin: 0 4px;
    text-transform: uppercase;
}}
.badge-override {{ background: rgba(0, 217, 255, 0.2); color: var(--accent-blue); }}
.badge-sum {{ background: rgba(165, 94, 238, 0.2); color: var(--accent-purple); }}
.badge-keep_base {{ background: rgba(0, 255, 136, 0.2); color: var(--accent-green); }}
.badge-forbid {{ background: rgba(255, 71, 87, 0.2); color: var(--accent-red); }}
.badge-append {{ background: rgba(255, 217, 61, 0.2); color: var(--accent-yellow); }}
.badge-must {{ background: rgba(255, 159, 67, 0.2); color: var(--accent-orange); }}
.value-diff {{
    display: inline-block;
    padding: 2px 6px;
    border-radius: 4px;
    font-size: 12px;
    margin: 0 2px;
}}
.value-old {{ background: rgba(255, 71, 87, 0.15); color: var(--accent-red); text-decoration: line-through; }}
.value-new {{ background: rgba(0, 255, 136, 0.15); color: var(--accent-green); }}
.value-base {{ background: rgba(0, 217, 255, 0.15); color: var(--accent-blue); }}
.arrow {{ color: var(--text-secondary); margin: 0 6px; }}
.log-entry {{
    padding: 10px 14px;
    margin: 6px 0;
    border-radius: 8px;
    font-family: 'Consolas', monospace;
    font-size: 12px;
    background: rgba(0, 0, 0, 0.2);
    border-left: 4px solid transparent;
}}
.log-entry.info {{ border-left-color: var(--accent-blue); }}
.log-entry.warn {{ border-left-color: var(--accent-yellow); background: rgba(255, 217, 61, 0.08); }}
.log-entry.error {{ border-left-color: var(--accent-red); background: rgba(255, 71, 87, 0.08); }}
.log-time {{ color: var(--text-secondary); margin-right: 10px; }}
.log-level {{ font-weight: bold; margin-right: 10px; }}
.log-level.info {{ color: var(--accent-blue); }}
.log-level.warn {{ color: var(--accent-yellow); }}
.log-level.error {{ color: var(--accent-red); }}
.rule-item {{
    display: flex;
    align-items: center;
    padding: 10px 14px;
    margin: 6px 0;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 8px;
    font-family: 'Consolas', monospace;
}}
.rule-field {{ flex: 1; color: var(--accent-blue); }}
.rule-desc {{ color: var(--text-secondary); font-size: 12px; margin-left: 10px; }}
.tabs {{
    display: flex;
    gap: 4px;
    margin-bottom: 16px;
    border-bottom: 2px solid rgba(255, 255, 255, 0.1);
}}
.tab-btn {{
    padding: 10px 20px;
    background: transparent;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 14px;
    border-bottom: 2px solid transparent;
    margin-bottom: -2px;
    transition: all 0.3s;
}}
.tab-btn.active {{
    color: var(--accent-blue);
    border-bottom-color: var(--accent-blue);
}}
.tab-btn:hover {{ color: var(--text-primary); }}
.tab-content {{ display: none; }}
.tab-content.active {{ display: block; }}
.hidden {{ display: none; }}
.legend {{
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    padding: 12px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 8px;
    margin-bottom: 16px;
}}
.legend-item {{
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
}}
.dot {{
    width: 12px;
    height: 12px;
    border-radius: 50%;
}}
.dot-added {{ background: var(--accent-green); }}
.dot-removed {{ background: var(--accent-red); }}
.dot-modified {{ background: var(--accent-yellow); }}
.dot-unchanged {{ background: var(--text-secondary); }}
.dot-sum {{ background: var(--accent-purple); }}
</style>
</head>
<body>
<div class="container">
    <div class="header">
        <h1>🔄 配置合并报告</h1>
        <div class="subtitle">config-merger 合并过程完整记录</div>
        <div class="subtitle" style="margin-top: 4px;">生成时间: {now}</div>
    </div>

    <div class="stats-grid">
        <div class="stat-card modified">
            <div class="number">{total_fields}</div>
            <div class="label">总字段数</div>
        </div>
        <div class="stat-card added">
            <div class="number">{added_count}</div>
            <div class="label">新增字段</div>
        </div>
        <div class="stat-card removed">
            <div class="number">{removed_count}</div>
            <div class="label">删除字段</div>
        </div>
        <div class="stat-card modified">
            <div class="number">{modified_count}</div>
            <div class="label">修改字段</div>
        </div>
        <div class="stat-card conflict">
            <div class="number">{warn_count}</div>
            <div class="label">警告</div>
        </div>
        <div class="stat-card error">
            <div class="number">{error_count}</div>
            <div class="label">错误</div>
        </div>
    </div>

    <div class="section">
        <div class="tabs">
            <button class="tab-btn active" onclick="switchTab(event, 'tree')">🌳 合并树状图</button>
            <button class="tab-btn" onclick="switchTab(event, 'logs')">📋 合并日志</button>
            <button class="tab-btn" onclick="switchTab(event, 'rules')">📜 合并规则</button>
        </div>

        <div id="tree" class="tab-content active">
            <div class="legend">
                <div class="legend-item"><span class="dot dot-added"></span> 新增字段</div>
                <div class="legend-item"><span class="dot dot-removed"></span> 删除字段</div>
                <div class="legend-item"><span class="dot dot-modified"></span> 修改字段</div>
                <div class="legend-item"><span class="dot dot-sum"></span> 求和字段</div>
                <div class="legend-item"><span class="dot dot-unchanged"></span> 未变化</div>
            </div>
            <div class="tree">
                {tree_html}
            </div>
        </div>

        <div id="logs" class="tab-content">
            {logs_html}
        </div>

        <div id="rules" class="tab-content">
            {rules_html}
        </div>
    </div>

    <div class="section">
        <div class="section-title">📄 输入输出文件信息</div>
        <div style="font-family: 'Consolas', monospace; font-size: 13px; color: var(--text-secondary);">
            <p>📂 基础配置 (Base): <code>{base_info}</code></p>
            <p>📂 覆盖配置 (Override): <code>{override_info}</code></p>
            <p>📂 规则文件 (Rules): <code>{rules_info}</code></p>
            <p>📄 输出文件 (Output): <code>{output_info}</code></p>
        </div>
    </div>
</div>

<script>
function switchTab(evt, tabName) {{
    var i, tabcontent, tablinks;
    tabcontent = document.getElementsByClassName("tab-content");
    for (i = 0; i < tabcontent.length; i++) {{
        tabcontent[i].className = tabcontent[i].className.replace(" active", "");
    }}
    tablinks = document.getElementsByClassName("tab-btn");
    for (i = 0; i < tablinks.length; i++) {{
        tablinks[i].className = tablinks[i].className.replace(" active", "");
    }}
    document.getElementById(tabName).className += " active";
    evt.currentTarget.className += " active";
}}
function toggleNode(evt) {{
    var content = evt.currentTarget.nextElementSibling;
    if (content) {{
        content.classList.toggle('hidden');
        evt.currentTarget.style.opacity = content.classList.contains('hidden') ? 0.6 : 1;
    }}
}}
</script>
</body>
</html>"#,
        now = now,
        total_fields = summary.total_fields,
        added_count = summary.added,
        removed_count = summary.removed,
        modified_count = summary.modified,
        warn_count = summary.warnings,
        error_count = summary.errors,
        tree_html = tree_html,
        logs_html = logs_html,
        rules_html = rules_html,
        base_info = "base (YAML)",
        override_info = "override (JSON)",
        rules_info = "merge.rules (YAML)",
        output_info = "merged.toml (TOML)",
    );

    std::fs::write(output_path, html).map_err(|e| MergeError::WriteHtmlReport {
        path: output_path.to_string(),
        source: e,
    })?;
    Ok(())
}

pub fn generate_diff_html(
    output_path: &str,
    left: &JsonValue,
    right: &JsonValue,
    diff: &DiffResult,
    left_path: &str,
    right_path: &str,
) -> Result<(), MergeError> {
    let now = chrono_like_timestamp();
    let summary = diff.summary();
    let tree_html = build_diff_tree_html(diff);

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>配置差异报告 - config-merger</title>
<style>
:root {{
    --bg-primary: #1a1a2e;
    --bg-secondary: #16213e;
    --bg-tertiary: #0f3460;
    --text-primary: #eaeaea;
    --text-secondary: #a0a0a0;
    --accent-blue: #00d9ff;
    --accent-green: #00ff88;
    --accent-yellow: #ffd93d;
    --accent-red: #ff4757;
    --accent-orange: #ff9f43;
    --accent-purple: #a55eea;
}}
* {{ margin: 0; padding: 0; box-sizing: border-box; }}
body {{
    font-family: 'Segoe UI', 'Microsoft YaHei', sans-serif;
    background: linear-gradient(135deg, var(--bg-primary), var(--bg-secondary));
    color: var(--text-primary);
    min-height: 100vh;
    line-height: 1.6;
}}
.container {{ max-width: 1400px; margin: 0 auto; padding: 20px; }}
.header {{
    background: linear-gradient(135deg, var(--bg-tertiary), var(--bg-secondary));
    border-radius: 16px;
    padding: 30px;
    margin-bottom: 30px;
    border: 1px solid rgba(0, 217, 255, 0.2);
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
}}
.header h1 {{
    font-size: 28px;
    margin-bottom: 8px;
    background: linear-gradient(90deg, var(--accent-blue), var(--accent-purple));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
}}
.header .subtitle {{ color: var(--text-secondary); font-size: 14px; }}
.stats-grid {{
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 16px;
    margin: 20px 0;
}}
.stat-card {{
    background: rgba(255, 255, 255, 0.05);
    border-radius: 12px;
    padding: 20px;
    text-align: center;
    border: 1px solid rgba(255, 255, 255, 0.1);
    transition: transform 0.3s;
}}
.stat-card:hover {{ transform: translateY(-4px); }}
.stat-card .number {{ font-size: 32px; font-weight: bold; margin-bottom: 8px; }}
.stat-card.added .number {{ color: var(--accent-green); }}
.stat-card.removed .number {{ color: var(--accent-red); }}
.stat-card.modified .number {{ color: var(--accent-yellow); }}
.stat-card.type .number {{ color: var(--accent-purple); }}
.stat-card.unchanged .number {{ color: var(--text-secondary); }}
.stat-card .label {{ color: var(--text-secondary); font-size: 13px; }}
.section {{
    background: rgba(255, 255, 255, 0.03);
    border-radius: 12px;
    padding: 24px;
    margin-bottom: 24px;
    border: 1px solid rgba(255, 255, 255, 0.08);
}}
.section-title {{
    font-size: 20px;
    margin-bottom: 16px;
    padding-bottom: 12px;
    border-bottom: 2px solid var(--accent-blue);
    display: flex;
    align-items: center;
    gap: 10px;
}}
.tree {{ font-family: 'Consolas', 'Monaco', monospace; font-size: 14px; }}
.tree ul {{ list-style: none; padding-left: 24px; position: relative; }}
.tree > ul {{ padding-left: 0; }}
.tree li {{ position: relative; padding: 4px 0; }}
.tree li::before, .tree li::after {{
    content: '';
    position: absolute;
    left: -16px;
}}
.tree li::before {{
    border-top: 1px solid rgba(255, 255, 255, 0.2);
    top: 14px;
    width: 12px;
}}
.tree li::after {{
    border-left: 1px solid rgba(255, 255, 255, 0.2);
    height: 100%;
    top: 0;
}}
.tree li:only-child::after {{ height: 14px; }}
.tree li:last-child::after {{ height: 14px; }}
.tree > ul > li::before, .tree > ul > li::after {{ display: none; }}
.field-path {{ color: var(--accent-blue); font-weight: 600; }}
.badge {{
    display: inline-block;
    padding: 2px 8px;
    border-radius: 4px;
    font-size: 11px;
    font-weight: 600;
    margin: 0 4px;
    text-transform: uppercase;
}}
.badge-added {{ background: rgba(0, 255, 136, 0.2); color: var(--accent-green); }}
.badge-removed {{ background: rgba(255, 71, 87, 0.2); color: var(--accent-red); }}
.badge-modified {{ background: rgba(255, 217, 61, 0.2); color: var(--accent-yellow); }}
.badge-type {{ background: rgba(165, 94, 238, 0.2); color: var(--accent-purple); }}
.badge-unchanged {{ background: rgba(255, 255, 255, 0.1); color: var(--text-secondary); }}
.value-diff {{
    display: inline-block;
    padding: 2px 6px;
    border-radius: 4px;
    font-size: 12px;
    margin: 0 2px;
}}
.value-old {{ background: rgba(255, 71, 87, 0.15); color: var(--accent-red); text-decoration: line-through; }}
.value-new {{ background: rgba(0, 255, 136, 0.15); color: var(--accent-green); }}
.value-same {{ color: var(--text-secondary); }}
.arrow {{ color: var(--text-secondary); margin: 0 6px; }}
.legend {{
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    padding: 12px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 8px;
    margin-bottom: 16px;
}}
.legend-item {{
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
}}
.dot {{ width: 12px; height: 12px; border-radius: 50%; }}
.dot-added {{ background: var(--accent-green); }}
.dot-removed {{ background: var(--accent-red); }}
.dot-modified {{ background: var(--accent-yellow); }}
.dot-type {{ background: var(--accent-purple); }}
.dot-unchanged {{ background: var(--text-secondary); }}
.file-compare {{
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px;
    margin-top: 16px;
}}
.file-box {{
    background: rgba(0, 0, 0, 0.2);
    border-radius: 8px;
    padding: 16px;
}}
.file-box h3 {{ color: var(--accent-blue); margin-bottom: 8px; font-size: 14px; }}
.file-box code {{ color: var(--text-secondary); font-size: 12px; }}
</style>
</head>
<body>
<div class="container">
    <div class="header">
        <h1>🔍 配置差异报告</h1>
        <div class="subtitle">config-merger 结构化差异对比</div>
        <div class="subtitle" style="margin-top: 4px;">生成时间: {now}</div>
    </div>

    <div class="file-compare">
        <div class="file-box">
            <h3>📄 文件 1 (Left)</h3>
            <code>{left_path}</code>
        </div>
        <div class="file-box">
            <h3>📄 文件 2 (Right)</h3>
            <code>{right_path}</code>
        </div>
        </div>

    <div class="stats-grid">
        <div class="stat-card added">
            <div class="number">{added}</div>
            <div class="label">新增字段</div>
        </div>
        <div class="stat-card removed">
            <div class="number">{removed}</div>
            <div class="label">删除字段</div>
        </div>
        <div class="stat-card modified">
            <div class="number">{modified}</div>
            <div class="label">值修改</div>
        </div>
        <div class="stat-card type">
            <div class="number">{type_changed}</div>
            <div class="label">类型变化</div>
        </div>
        <div class="stat-card unchanged">
            <div class="number">{unchanged}</div>
            <div class="label">未变化</div>
        </div>
        <div class="stat-card modified">
            <div class="number">{total}</div>
            <div class="label">总计差异</div>
        </div>
    </div>

    <div class="section">
        <div class="section-title">🌳 差异树状图</div>
        <div class="legend">
            <div class="legend-item"><span class="dot dot-added"></span> 新增字段</div>
            <div class="legend-item"><span class="dot dot-removed"></span> 删除字段</div>
            <div class="legend-item"><span class="dot dot-modified"></span> 值修改</div>
            <div class="legend-item"><span class="dot dot-type"></span> 类型变化</div>
            <div class="legend-item"><span class="dot dot-unchanged"></span> 未变化</div>
        </div>
        <div class="tree">
            {tree_html}
        </div>
    </div>
</div>
</body>
</html>"#,
        now = now,
        left_path = left_path,
        right_path = right_path,
        added = summary.added,
        removed = summary.removed,
        modified = summary.modified,
        type_changed = summary.type_changed,
        unchanged = summary.unchanged,
        total = summary.total_changes(),
        tree_html = tree_html,
    );

    std::fs::write(output_path, html).map_err(|e| MergeError::WriteHtmlReport {
        path: output_path.to_string(),
        source: e,
    })?;
    Ok(())
}

struct MergeSummary {
    total_fields: usize,
    added: usize,
    removed: usize,
    modified: usize,
    warnings: usize,
    errors: usize,
}

fn collect_merge_summary(logger: &MergeLogger) -> MergeSummary {
    let mut s = MergeSummary {
        total_fields: 0,
        added: 0,
        removed: 0,
        modified: 0,
        warnings: 0,
        errors: 0,
    };
    for entry in &logger.entries {
        match entry.action.as_str() {
            "ADD" => s.added += 1,
            "OVERRIDE" | "SUM" | "APPEND" => s.modified += 1,
            "KEEP_BASE" => s.modified += 1,
            _ => {}
        }
        match entry.level {
            LogLevel::Warn => s.warnings += 1,
            LogLevel::Error => s.errors += 1,
            _ => {}
        }
    }
    s.total_fields = s.added + s.removed + s.modified;
    s
}

fn build_merge_tree_html(
    base: &JsonValue,
    override_val: &JsonValue,
    merged: &JsonValue,
    rules: &MergeRules,
    logger: &MergeLogger,
) -> String {
    let log_map: BTreeMap<String, _> = logger
        .entries
        .iter()
        .filter(|e| !e.field.is_empty())
        .map(|e| (e.field.clone(), e))
        .collect();

    let mut html = String::new();
    let mut result = build_object_merge_tree(base, override_val, merged, rules, &log_map, "");
    format!("<ul>{}</ul>", result)
}

fn build_object_merge_tree(
    base: &JsonValue,
    override_val: &JsonValue,
    merged: &JsonValue,
    rules: &MergeRules,
    log_map: &BTreeMap<String, &crate::logger::MergeLogEntry>,
    path: &str,
) -> String {
    let mut html = String::new();
    let mut all_keys = std::collections::BTreeSet::new();

    if let Some(obj) = base.as_object() {
        all_keys.extend(obj.keys().cloned());
    }
    if let Some(obj) = override_val.as_object() {
        all_keys.extend(obj.keys().cloned());
    }
    if let Some(obj) = merged.as_object() {
        all_keys.extend(obj.keys().cloned());
    }

    for key in all_keys {
        let child_path = if path.is_empty() {
            key.clone()
        } else {
            format!("{}.{}", path, key)
        };

        let base_val = base.get(&key);
        let over_val = override_val.get(&key);
        let merged_val = merged.get(&key);

        let strategy = rules.get_strategy(&child_path);
        let log_entry = log_map.get(&child_path);

        let badge = match strategy {
            crate::rules::MergeStrategy::Override => "<span class=\"badge badge-override\">override</span>",
            crate::rules::MergeStrategy::MustMerge => "<span class=\"badge badge-must\">must_merge</span>",
            crate::rules::MergeStrategy::ForbidOverride => "<span class=\"badge badge-forbid\">forbid</span>",
            crate::rules::MergeStrategy::Sum => "<span class=\"badge badge-sum\">sum</span>",
            crate::rules::MergeStrategy::Append => "<span class=\"badge badge-append\">append</span>",
            crate::rules::MergeStrategy::KeepBase => "<span class=\"badge badge-keep_base\">keep_base</span>",
        };

        let value_html = match (base_val, over_val, merged_val) {
            (Some(b), Some(o), Some(m)) => {
                if b.is_object() && o.is_object() && m.is_object() {
                    let children = build_object_merge_tree(b, o, m, rules, log_map, &child_path);
                    format!(
                        "<li><span class=\"field-path\" onclick=\"toggleNode(event)\">{}</span> {}{}<ul>{}</ul></li>",
                        key, badge,
                        if !children.is_empty() { "" } else { "" },
                        children
                    )
                } else if b.is_array() && o.is_array() && m.is_array() {
                    let children = build_array_merge_tree(
                        b.as_array().unwrap(),
                        o.as_array().unwrap(),
                        m.as_array().unwrap(),
                        rules,
                        log_map,
                        &child_path,
                    );
                    format!(
                        "<li><span class=\"field-path\" onclick=\"toggleNode(event)\">{}</span> {}{}<ul>{}</ul></li>",
                        key, badge, "", children
                    )
                } else {
                    let class = if log_entry.is_some() {
                        ""
                    } else {
                        ""
                    };
                    let val_display = if let Some(log) = log_entry {
                        match log.action.as_str() {
                            "SUM" => format!(
                                "<span class=\"value-diff value-old\">{}</span><span class=\"arrow\">+</span><span class=\"value-diff value-new\">{}</span><span class=\"arrow\">=</span><span class=\"field-value\">{}</span>",
                                log.old_value.as_deref().unwrap_or(""),
                                log.new_value.as_deref().unwrap_or(""),
                                crate::loader::value_to_string(m)
                            ),
                            "OVERRIDE" => format!(
                                "<span class=\"value-diff value-old\">{}</span><span class=\"arrow\">→</span><span class=\"value-diff value-new\">{}</span>",
                                log.old_value.as_deref().unwrap_or(""),
                                log.new_value.as_deref().unwrap_or("")
                            ),
                            "KEEP_BASE" => format!(
                                "<span class=\"value-diff value-base\">{}</span>",
                                log.new_value.as_deref().unwrap_or("")
                            ),
                            _ => format!("<span class=\"field-value\">{}</span>", crate::loader::value_to_string(m)),
                        }
                    } else {
                        format!("<span class=\"field-value\">{}</span>", crate::loader::value_to_string(m))
                    };
                    format!("<li {}><span class=\"field-path\">{}</span> {} {}</li>", class, key, badge, val_display)
                }
            }
            (None, Some(o), Some(m)) => {
                format!(
                    "<li class=\"diff-added\"><span class=\"field-path\">{}</span> {} <span class=\"badge badge-added\">+</span> <span class=\"value-diff value-new\">{}</span></li>",
                    key, badge,
                    crate::loader::value_to_string(m)
                )
            }
            (Some(b), None, Some(m)) => {
                format!(
                    "<li><span class=\"field-path\">{}</span> {} <span class=\"value-diff value-base\">{}</span></li>",
                    key, badge,
                    crate::loader::value_to_string(m)
                )
            }
            _ => String::new(),
        };
        html.push_str(&value_html);
    }
    html
}

fn build_array_merge_tree(
    base_arr: &[serde_json::Value],
    over_arr: &[serde_json::Value],
    merged_arr: &[serde_json::Value],
    rules: &MergeRules,
    log_map: &BTreeMap<String, &crate::logger::MergeLogEntry>,
    path: &str,
) -> String {
    let mut html = String::new();
    let max_len = base_arr.len().max(over_arr.len()).max(merged_arr.len());
    for i in 0..max_len {
        let child_path = format!("{}[{}]", path, i);
        let b = base_arr.get(i);
        let o = over_arr.get(i);
        let m = merged_arr.get(i);
        let log_entry = log_map.get(&child_path);

        let display = match (b, o, m) {
            (_, _, Some(m_val)) => {
                format!("<li><span class=\"field-path\">[{}]</span> <span class=\"field-value\">{}</span></li>", i, crate::loader::value_to_string(m_val))
            }
            _ => String::new(),
        };
        html.push_str(&display);
    }
    html
}

fn build_logs_html(logger: &MergeLogger) -> String {
    let mut html = String::new();
    for entry in &logger.entries {
        let level_class = match entry.level {
            LogLevel::Info => "info",
            LogLevel::Warn => "warn",
            LogLevel::Error => "error",
        };
        let level_str = match entry.level {
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        };
        let field_str = if entry.field.is_empty() {
            String::from("全局")
        } else {
            entry.field.clone()
        };
        let strategy_str = entry.strategy.as_deref().unwrap_or("");
        let strategy_html = if !strategy_str.is_empty() {
            format!(" <span style=\"color: var(--accent-purple)\">[{}]</span>", strategy_str)
        } else {
            String::new()
        };
        html.push_str(&format!(
            "<div class=\"log-entry {}\"><span class=\"log-time\">{}</span><span class=\"log-level {}\">{}</span><span style=\"color: var(--accent-blue)\">[{}]</span>{} {}</div>",
            level_class, entry.timestamp, level_class, level_str,
            field_str, strategy_html, entry.message
        ));
    }
    if logger.entries.is_empty() {
        html.push_str("<div style=\"color: var(--text-secondary); text-align: center; padding: 20px;\">暂无日志记录</div>");
    }
    html
}

fn build_rules_html(rules: &MergeRules) -> String {
    let mut html = String::new();
    html.push_str(&format!(
        "<div style=\"margin-bottom: 16px; padding: 12px; background: rgba(0,0,0,0.2); border-radius: 8px;\">
            <strong>默认策略:</strong> <span class=\"badge badge-override\">{}</span>
            &nbsp;&nbsp;
            <strong>严格模式:</strong> <span style=\"color: {}\">{}</span>
        </div>",
        rules.default_strategy.unwrap_or(crate::rules::MergeStrategy::Override),
        if rules.strict_mode { "var(--accent-red)" } else { "var(--text-secondary)" },
        if rules.strict_mode { "启用" } else { "禁用" }
    ));

    if rules.rules.is_empty() {
        html.push_str("<div style=\"color: var(--text-secondary); text-align: center; padding: 20px;\">未定义自定义规则，全部使用默认策略</div>");
        return html;
    }

    for (field, entry) in &rules.rules {
        let badge = match entry.strategy {
            crate::rules::MergeStrategy::Override => "<span class=\"badge badge-override\">override</span>",
            crate::rules::MergeStrategy::MustMerge => "<span class=\"badge badge-must\">must_merge</span>",
            crate::rules::MergeStrategy::ForbidOverride => "<span class=\"badge badge-forbid\">forbid_override</span>",
            crate::rules::MergeStrategy::Sum => "<span class=\"badge badge-sum\">sum</span>",
            crate::rules::MergeStrategy::Append => "<span class=\"badge badge-append\">append</span>",
            crate::rules::MergeStrategy::KeepBase => "<span class=\"badge badge-keep_base\">keep_base</span>",
        };
        let desc = entry.description.as_deref().unwrap_or("");
        html.push_str(&format!(
            "<div class=\"rule-item\"><span class=\"rule-field\">{}</span>{}<span class=\"rule-desc\">{}</span></div>",
            field, badge, desc
        ));
    }
    html
}

fn build_diff_tree_html(diff: &DiffResult) -> String {
    let mut html = String::new();
    for entry in &diff.entries {
        html.push_str(&format_diff_entry_html(entry, 0));
    }
    format!("<ul>{}</ul>", html)
}

fn format_diff_entry_html(entry: &DiffEntry, depth: usize) -> String {
    let badge = match entry.diff_type {
        crate::diff::DiffType::Added => "<span class=\"badge badge-added\">ADDED</span>",
        crate::diff::DiffType::Removed => "<span class=\"badge badge-removed\">REMOVED</span>",
        crate::diff::DiffType::Modified => "<span class=\"badge badge-modified\">MODIFIED</span>",
        crate::diff::DiffType::TypeChanged => "<span class=\"badge badge-type\">TYPE</span>",
        crate::diff::DiffType::Unchanged => "<span class=\"badge badge-unchanged\">SAME</span>",
    };

    let field_name = entry.path.split('.').last().unwrap_or(&entry.path);
    let value_display = if entry.is_leaf {
        match entry.diff_type {
            crate::diff::DiffType::Added => format!(
                " <span class=\"value-diff value-new\">{}</span>",
                entry.new_value.as_deref().unwrap_or("")
            ),
            crate::diff::DiffType::Removed => format!(
                " <span class=\"value-diff value-old\">{}</span>",
                entry.old_value.as_deref().unwrap_or("")
            ),
            crate::diff::DiffType::Modified => format!(
                " <span class=\"value-diff value-old\">{}</span><span class=\"arrow\">→</span><span class=\"value-diff value-new\">{}</span>",
                entry.old_value.as_deref().unwrap_or(""),
                entry.new_value.as_deref().unwrap_or("")
            ),
            crate::diff::DiffType::TypeChanged => format!(
                " <span style=\"color: var(--accent-purple)\">[{}:{}]</span> <span class=\"value-diff value-old\">{}</span><span class=\"arrow\">→</span><span class=\"value-diff value-new\">{}</span>",
                entry.old_type.as_deref().unwrap_or(""),
                entry.new_type.as_deref().unwrap_or(""),
                entry.old_value.as_deref().unwrap_or(""),
                entry.new_value.as_deref().unwrap_or("")
            ),
            crate::diff::DiffType::Unchanged => format!(
                " <span class=\"value-diff value-same\">{}</span>",
                entry.old_value.as_deref().unwrap_or("")
            ),
        }
    } else {
        String::new()
    };

    let children_html = if !entry.children.is_empty() {
        let mut children = String::new();
        for child in &entry.children {
            children.push_str(&format_diff_entry_html(child, depth + 1));
        }
        format!("<ul>{}</ul>", children)
    } else {
        String::new()
    };

    let clickable = if !entry.children.is_empty() {
        " onclick=\"toggleNode(event)\""
    } else {
        ""
    };

    format!(
        "<li {}><span class=\"field-path\"{}>{}</span> {}{}{}</li>",
        if entry.diff_type != crate::diff::DiffType::Unchanged {
            format!("class=\"diff-{}\"", entry.diff_type.to_string().to_lowercase())
        } else {
            String::new()
        },
        clickable,
        field_name,
        badge,
        value_display,
        children_html
    )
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
