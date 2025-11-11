//! # clean-codespace 命令行工具
//!
//! 用于安全删除 node_modules 或 target 目录的命令行工具

use anyhow::Result;
use clap::Parser;
use clean_codespace::{delete_selected_dirs, scan_cleanable_dirs, CleanableDir, DeleteMode};
use humansize::{format_size, BINARY};
use inquire::{Confirm, MultiSelect, Select};
use std::path::{Path, PathBuf};

/// 一个用于安全删除 node_modules 或 target 目录的工具
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    /// 非交互模式：直接使用命令行参数运行
    #[clap(long)]
    non_interactive: bool,

    /// 要搜索的目标目录（非交互模式）
    #[clap(long)]
    path: Option<String>,

    /// 强制删除受保护的路径（谨慎使用！）
    #[clap(long)]
    force: bool,

    /// 删除模式：node (删除 node_modules) 或 rust (删除 target)（非交互模式）
    #[clap(long, value_parser = ["node", "rust"])]
    mode: Option<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.non_interactive {
        run_non_interactive_mode(&args)
    } else {
        run_interactive_mode(args.force)
    }
}

/// 运行交互式模式
fn run_interactive_mode(force: bool) -> Result<()> {
    println!("🧹 欢迎使用 Clean Codespace - 项目清理工具\n");

    // 步骤 1: 选择要清扫的目录
    let search_path = select_directory()?;
    println!("✓ 已选择目录: {}\n", search_path.display());

    // 步骤 2: 选择清扫模式
    let mode = select_mode()?;
    println!(
        "✓ 已选择模式: {} (清理 {} 目录)\n",
        mode,
        mode.target_dir_name()
    );

    // 步骤 3: 扫描可清扫的目录
    println!("🔍 正在扫描目录...");
    
    let cleanable_dirs_result = scan_cleanable_dirs(&search_path, force, mode);
    
    // 处理扫描错误（包括超过限制的情况）
    let mut cleanable_dirs = match cleanable_dirs_result {
        Ok(dirs) => dirs,
        Err(e) => {
            eprintln!("\n❌ 扫描失败: {}", e);
            eprintln!("\n💡 建议:");
            eprintln!("  • 选择更具体的项目目录，而不是根目录或用户主目录");
            eprintln!("  • 如果需要扫描大范围目录，请分批次处理");
            return Err(e);
        }
    };

    if cleanable_dirs.is_empty() {
        println!("✓ 没有找到可清扫的 {} 目录！", mode.target_dir_name());
        return Ok(());
    }

    // 统计真实和用户创建的目录
    let genuine_count = cleanable_dirs.iter().filter(|d| d.is_genuine).count();
    let suspicious_count = cleanable_dirs.len() - genuine_count;
    let total_size: u64 = cleanable_dirs.iter().map(|d| d.size).sum();

    println!(
        "✓ 找到 {} 个 {} 目录，总大小: {}",
        cleanable_dirs.len(),
        mode.target_dir_name(),
        format_size(total_size, BINARY)
    );

    if genuine_count > 0 {
        let genuine_size: u64 = cleanable_dirs
            .iter()
            .filter(|d| d.is_genuine)
            .map(|d| d.size)
            .sum();
        println!(
            "  ├─ 已验证: {} 个 ({})",
            genuine_count,
            format_size(genuine_size, BINARY)
        );
    }

    if suspicious_count > 0 {
        let suspicious_size: u64 = cleanable_dirs
            .iter()
            .filter(|d| !d.is_genuine)
            .map(|d| d.size)
            .sum();
        println!(
            "  └─ 用户创建: {} 个 ({}) - 默认不选中",
            suspicious_count,
            format_size(suspicious_size, BINARY)
        );
    }

    println!();

    // 步骤 4: 让用户选择要清扫的目录
    select_dirs_to_clean(&mut cleanable_dirs)?;

    let selected_count = cleanable_dirs.iter().filter(|d| d.selected).count();
    if selected_count == 0 {
        println!("✓ 未选择任何目录，操作取消。");
        return Ok(());
    }

    let selected_size: u64 = cleanable_dirs
        .iter()
        .filter(|d| d.selected)
        .map(|d| d.size)
        .sum();

    println!(
        "\n📊 已选择 {} 个目录，预计释放空间: {}",
        selected_count,
        format_size(selected_size, BINARY)
    );

    // 步骤 5: 确认删除
    let confirm = Confirm::new("确定要删除选中的目录吗？")
        .with_default(false)
        .prompt()?;

    if !confirm {
        println!("✓ 操作已取消。");
        return Ok(());
    }

    // 步骤 6: 执行删除
    println!("\n🗑️  开始删除...\n");
    let (deleted_count, freed_space) = delete_selected_dirs(&cleanable_dirs, mode);

    // 步骤 7: 输出结果
    println!("\n✅ 清理完成！");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("删除目录数: {}", deleted_count);
    println!("释放空间:   {}", format_size(freed_space, BINARY));
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    Ok(())
}

/// 选择要搜索的目录
fn select_directory() -> Result<PathBuf> {
    let options = vec!["当前目录 (.)", "用户主目录 (~)", "自定义路径"];

    let selection = Select::new("请选择要清扫的目录:", options).prompt()?;

    let path = match selection {
        "当前目录 (.)" => PathBuf::from("."),
        "用户主目录 (~)" => {
            println!("\n⚠️  警告: 扫描用户主目录可能需要较长时间");
            println!("   如果目录数量超过 10000 个，扫描将自动终止");
            println!("   建议选择具体的项目目录以获得更好的性能\n");
            dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
        }
        "自定义路径" => {
            let custom_path = inquire::Text::new("请输入目录路径:")
                .with_default(".")
                .prompt()?;
            PathBuf::from(custom_path)
        }
        _ => PathBuf::from("."),
    };

    if !path.exists() {
        anyhow::bail!("目录不存在: {}", path.display());
    }

    if !path.is_dir() {
        anyhow::bail!("路径不是目录: {}", path.display());
    }

    Ok(path)
}

/// 选择清扫模式
fn select_mode() -> Result<DeleteMode> {
    let options = vec!["Node.js (清理 node_modules)", "Rust (清理 target)"];

    let selection = Select::new("请选择清扫模式:", options).prompt()?;

    let mode = match selection {
        "Node.js (清理 node_modules)" => DeleteMode::Node,
        "Rust (清理 target)" => DeleteMode::Rust,
        _ => DeleteMode::Node,
    };

    Ok(mode)
}

/// 让用户选择要清扫的目录
fn select_dirs_to_clean(dirs: &mut [CleanableDir]) -> Result<()> {
    // 统计真实和用户创建的目录
    let genuine_count = dirs.iter().filter(|d| d.is_genuine).count();
    let suspicious_count = dirs.len() - genuine_count;

    if suspicious_count > 0 {
        println!(
            "⚠️  注意: 找到 {} 个用户创建的目录（无法确认是构建目录），默认不选中",
            suspicious_count
        );
        println!();
    }

    // 准备选项列表
    let options: Vec<String> = dirs
        .iter()
        .map(|d| {
            let status = if d.is_genuine { "✓" } else { "?" };
            format!(
                "{} {} ({})",
                status,
                d.path.display(),
                format_size(d.size, BINARY)
            )
        })
        .collect();

    // 默认选中所有目录（已验证和用户创建的都选中）
    let default_selected: Vec<usize> = (0..dirs.len()).collect();

    let selected = MultiSelect::new(
        "请选择要清扫的目录 (✓=已验证 ?=用户创建，空格选择/取消，→全选 ←全不选，回车确认):",
        options,
    )
    .with_default(&default_selected)
    .prompt()?;

    // 创建选中项的集合
    let selected_set: std::collections::HashSet<String> = selected.into_iter().collect();

    // 更新选择状态
    for dir in dirs.iter_mut() {
        let status = if dir.is_genuine { "✓" } else { "?" };
        let display_str = format!(
            "{} {} ({})",
            status,
            dir.path.display(),
            format_size(dir.size, BINARY)
        );
        dir.selected = selected_set.contains(&display_str);
    }

    Ok(())
}

/// 运行非交互模式（保持向后兼容）
fn run_non_interactive_mode(args: &Args) -> Result<()> {
    let path = args
        .path
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let mode_str = args.mode.as_deref().unwrap_or("node");
    let mode = DeleteMode::parse_mode(mode_str).ok_or_else(|| anyhow::anyhow!("无效的模式参数"))?;

    let target_path = Path::new(&path);

    if !target_path.exists() {
        anyhow::bail!("目标目录不存在: {}", target_path.display());
    }

    if !target_path.is_dir() {
        anyhow::bail!("目标路径不是目录: {}", target_path.display());
    }

    println!(
        "开始在 {} 中查找并删除 {} 目录...",
        target_path.display(),
        mode.target_dir_name()
    );

    // 扫描
    let cleanable_dirs = scan_cleanable_dirs(target_path, args.force, mode)?;

    if cleanable_dirs.is_empty() {
        println!("没有找到可清扫的目录。");
        return Ok(());
    }

    // 删除所有找到的目录
    let (deleted_count, freed_space) = delete_selected_dirs(&cleanable_dirs, mode);

    println!("\n操作完成！");
    println!("删除目录数: {}", deleted_count);
    println!("释放空间: {}", format_size(freed_space, BINARY));

    Ok(())
}
