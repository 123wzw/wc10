mod diff;
mod errors;
mod exporter;
mod html_report;
mod loader;
mod logger;
mod merger;
mod rules;

use clap::{Parser, Subcommand};

use crate::errors::MergeError;
use crate::exporter::write_toml_file;
use crate::loader::ConfigValue;
use crate::logger::MergeLogger;
use crate::merger::Merger;
use crate::rules::MergeRules;

#[derive(Parser, Debug)]
#[command(
    name = "config-merger",
    version,
    about = "跨平台配置文件工具 - 合并 & 差异对比",
    long_about = "配置文件智能合并与差异对比工具。\n支持 YAML + JSON 合并、diff 对比、HTML 报告生成。"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// 合并配置文件（YAML base + JSON override -> TOML）
    #[command(alias = "m")]
    Merge(MergeArgs),

    /// 对比两个配置文件的结构化差异
    #[command(alias = "d")]
    Diff(DiffArgs),
}

#[derive(Parser, Debug)]
struct MergeArgs {
    #[arg(
        short = 'b',
        long = "base",
        value_name = "FILE",
        help = "基础配置文件路径 (YAML 格式)",
        default_value = "base.yaml"
    )]
    base_file: String,

    #[arg(
        short = 'o',
        long = "override",
        value_name = "FILE",
        help = "覆盖配置文件路径 (JSON 格式)",
        default_value = "override.json"
    )]
    override_file: String,

    #[arg(
        short = 'r',
        long = "rules",
        value_name = "FILE",
        help = "合并规则文件路径 (YAML 格式)",
        default_value = "merge.rules"
    )]
    rules_file: String,

    #[arg(
        short = 'O',
        long = "output",
        value_name = "FILE",
        help = "输出合并结果文件路径 (TOML 格式)",
        default_value = "merged.toml"
    )]
    output_file: String,

    #[arg(
        short = 'l',
        long = "log",
        value_name = "FILE",
        help = "可选：将合并日志额外写入指定文件"
    )]
    log_file: Option<String>,

    #[arg(
        short = 'H',
        long = "html-report",
        value_name = "FILE",
        help = "可选：生成 HTML 格式的合并过程树状图报告"
    )]
    html_report: Option<String>,

    #[arg(
        long = "strict",
        help = "启用严格模式：类型不匹配直接报错而非警告"
    )]
    strict: bool,

    #[arg(
        short = 'q',
        long = "quiet",
        help = "静默模式：不打印合并日志到控制台"
    )]
    quiet: bool,

    #[arg(
        long = "print-result",
        help = "将合并结果同时打印到标准输出"
    )]
    print_result: bool,
}

#[derive(Parser, Debug)]
struct DiffArgs {
    #[arg(value_name = "FILE1", help = "第一个配置文件 (YAML 或 JSON 格式)")]
    file1: String,

    #[arg(value_name = "FILE2", help = "第二个配置文件 (YAML 或 JSON 格式)")]
    file2: String,

    #[arg(
        short = 'o',
        long = "output",
        value_name = "FILE",
        help = "可选：将差异结果写入文件 (默认输出到控制台)"
    )]
    output: Option<String>,

    #[arg(
        short = 'H',
        long = "html-report",
        value_name = "FILE",
        help = "可选：生成 HTML 格式的差异报告"
    )]
    html_report: Option<String>,

    #[arg(
        short = 'j',
        long = "json",
        help = "以 JSON 格式输出差异结果"
    )]
    json_output: bool,

    #[arg(
        short = 's',
        long = "summary",
        help = "仅显示差异统计摘要"
    )]
    summary_only: bool,

    #[arg(
        long = "no-color",
        help = "禁用彩色输出"
    )]
    no_color: bool,
}

fn main() {
    let cli = Cli::parse();

    let result = match &cli.command {
        Command::Merge(args) => run_merge(args),
        Command::Diff(args) => run_diff(args),
    };

    match result {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            eprintln!("\n{}", "=".repeat(80));
            eprintln!("❌ ERROR [{}]: {}", e.code(), e);
            eprintln!("{}", "=".repeat(80));
            eprintln!("\n退出码: {}", e.exit_code());
            std::process::exit(e.exit_code());
        }
    }
}

fn run_merge(args: &MergeArgs) -> Result<(), MergeError> {
    println!("🚀 config-merger v{} - 合并模式", env!("CARGO_PKG_VERSION"));
    println!("────────────────────────────────────────────────────────────────────────");

    let mut logger = MergeLogger::new();

    println!("[1/6] 加载基础配置文件: {}", args.base_file);
    let base = ConfigValue::from_yaml_file(&args.base_file)?;
    logger.info(
        "",
        &format!("Base file loaded successfully: {}", args.base_file),
    );

    println!("[2/6] 加载覆盖配置文件: {}", args.override_file);
    let override_val = ConfigValue::from_json_file(&args.override_file)?;
    logger.info(
        "",
        &format!(
            "Override file loaded successfully: {}",
            args.override_file
        ),
    );

    println!("[3/6] 加载合并规则文件: {}", args.rules_file);
    let mut rules = MergeRules::from_yaml_file(&args.rules_file)?;
    if args.strict {
        rules.strict_mode = true;
    }
    logger.info(
        "",
        &format!(
            "Rules file loaded successfully: {} (strict_mode={})",
            args.rules_file, rules.strict_mode
        ),
    );
    if !rules.rules.is_empty() {
        logger.info(
            "",
            &format!("{} custom rules defined:", rules.rules.len()),
        );
        for (field, entry) in &rules.rules {
            logger.info(
                "",
                &format!("  • {} → {} {}", field, entry.strategy, entry.description.as_deref().unwrap_or("")),
            );
        }
    }

    println!("[4/6] 执行合并操作...");
    let mut merger = Merger::new(&rules, &mut logger);
    let merged = merger.merge(base.as_json(), override_val.as_json())?;

    println!("[5/6] 写入输出文件: {}", args.output_file);
    write_toml_file(&merged, &args.output_file)?;
    logger.info(
        "",
        &format!("Output file written successfully: {}", args.output_file),
    );

    if !args.quiet {
        logger.print();
    }

    if let Some(log_path) = args.log_file.as_ref() {
        logger
            .write_to_file(log_path)
            .map_err(|e| MergeError::WriteOutputFile {
                path: log_path.clone(),
                source: e,
            })?;
        println!("\n📝 合并日志已写入: {}", log_path);
    }

    if let Some(html_path) = args.html_report.as_ref() {
        println!("[6/6] 生成 HTML 合并报告: {}", html_path);
        crate::html_report::generate_merge_html(
            html_path,
            base.as_json(),
            override_val.as_json(),
            &merged,
            &rules,
            &logger,
        )?;
        println!("   ✅ HTML 报告已生成: {}", html_path);
    } else {
        println!("[6/6] 跳过 HTML 报告生成");
    }

    if args.print_result {
        let toml_str = crate::exporter::json_to_toml_string(&merged)?;
        println!("\n{}", "=".repeat(80));
        println!("📄 合并结果预览 ({}):", args.output_file);
        println!("{}", "=".repeat(80));
        println!("{}", toml_str);
        println!("{}", "=".repeat(80));
    }

    println!("\n✅ 合并完成! 输出文件: {}", args.output_file);
    println!("   统计: {} 条日志记录", logger.entries.len());
    if logger.has_warnings() {
        let warn_count = logger
            .entries
            .iter()
            .filter(|e| matches!(e.level, crate::logger::LogLevel::Warn))
            .count();
        println!("   ⚠️  包含 {} 条警告，请检查日志", warn_count);
    }
    if logger.has_errors() {
        let err_count = logger
            .entries
            .iter()
            .filter(|e| matches!(e.level, crate::logger::LogLevel::Error))
            .count();
        println!("   ❌ 包含 {} 条错误", err_count);
    }

    Ok(())
}

fn run_diff(args: &DiffArgs) -> Result<(), MergeError> {
    println!("🔍 config-merger v{} - 差异对比模式", env!("CARGO_PKG_VERSION"));
    println!("────────────────────────────────────────────────────────────────────────");

    println!("[1/4] 加载文件 1: {}", args.file1);
    let file1 = ConfigValue::from_any_file(&args.file1)?;

    println!("[2/4] 加载文件 2: {}", args.file2);
    let file2 = ConfigValue::from_any_file(&args.file2)?;

    println!("[3/4] 执行差异对比...");
    let diff_result = crate::diff::diff_values(file1.as_json(), file2.as_json());

    println!("[4/4] 输出差异结果...");
    if args.json_output {
        let json_str = serde_json::to_string_pretty(&diff_result)
            .map_err(|e| MergeError::InternalError { message: format!("Failed to serialize diff: {}", e) })?;
        if let Some(output) = args.output.as_ref() {
            std::fs::write(output, &json_str).map_err(|e| MergeError::WriteOutputFile {
                path: output.clone(),
                source: e,
            })?;
            println!("   ✅ JSON 差异已写入: {}", output);
        } else {
            println!("\n{}", "=".repeat(80));
            println!("{}", json_str);
            println!("{}", "=".repeat(80));
        }
    } else {
        let formatted = if args.summary_only {
            diff_result.format_summary(args.no_color)
        } else {
            diff_result.format_detailed(args.no_color)
        };
        if let Some(output) = args.output.as_ref() {
            std::fs::write(output, &formatted).map_err(|e| MergeError::WriteOutputFile {
                path: output.clone(),
                source: e,
            })?;
            println!("   ✅ 差异已写入: {}", output);
        } else {
            println!("\n{}", formatted);
        }
    }

    if let Some(html_path) = args.html_report.as_ref() {
        println!("\n[5/5] 生成 HTML 差异报告: {}", html_path);
        crate::html_report::generate_diff_html(
            html_path,
            file1.as_json(),
            file2.as_json(),
            &diff_result,
            &args.file1,
            &args.file2,
        )?;
        println!("   ✅ HTML 差异报告已生成: {}", html_path);
    }

    let summary = diff_result.summary();
    println!("\n📊 差异统计:");
    println!("   新增字段 (added):    {} 个", summary.added);
    println!("   删除字段 (removed):  {} 个", summary.removed);
    println!("   值修改 (modified):   {} 个", summary.modified);
    println!("   类型变化 (type):     {} 个", summary.type_changed);
    println!("   未变化 (unchanged):  {} 个", summary.unchanged);
    println!("   ─────────────────────────────");
    println!("   总计差异: {} 处 (共 {} 个字段)", summary.total_changes(), summary.total_fields());

    Ok(())
}
