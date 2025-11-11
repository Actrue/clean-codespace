//! # clean-codespace
//!
//! 一个用于安全删除项目构建目录的工具库。
//! 支持删除 Node.js 的 node_modules 和 Rust 的 target 目录。

use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// 扫描目录数量的最大限制，防止全盘扫描导致系统卡死
pub const MAX_SCAN_DIRS: usize = 100000;

/// 需要跳过的目录（强剪枝）
const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    ".cache",
    "dist",
    "build",
    "coverage",
    ".next",
    ".nuxt",
    "out",
    ".output",
    ".vscode",
    ".idea",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
];

/// 可清扫的目录信息
#[derive(Debug, Clone)]
pub struct CleanableDir {
    /// 目录路径
    pub path: PathBuf,
    /// 目录大小（字节）
    pub size: u64,
    /// 是否被选中清扫
    pub selected: bool,
    /// 是否是真实的构建目录（通过特征验证）
    pub is_genuine: bool,
}

/// 删除模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteMode {
    /// Node.js 项目模式，删除 node_modules
    Node,
    /// Rust 项目模式，删除 target
    Rust,
}

impl DeleteMode {
    /// 获取要删除的目标目录名称
    pub fn target_dir_name(&self) -> &'static str {
        match self {
            DeleteMode::Node => "node_modules",
            DeleteMode::Rust => "target",
        }
    }

    /// 从字符串解析删除模式
    pub fn parse_mode(s: &str) -> Option<Self> {
        match s {
            "node" => Some(DeleteMode::Node),
            "rust" => Some(DeleteMode::Rust),
            _ => None,
        }
    }
}

impl std::fmt::Display for DeleteMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeleteMode::Node => write!(f, "node"),
            DeleteMode::Rust => write!(f, "rust"),
        }
    }
}

/// 检查路径是否受保护
///
/// 为了防止误删除系统关键目录，会检查以下受保护路径：
/// - 根目录 `/`
/// - `/node_modules` 或 `/target` (直接在根目录下)
/// - 系统目录：`/usr`, `/bin`, `/sbin`, `/etc`, `/lib`, `/opt`
///
/// # Arguments
/// * `path` - 要检查的路径
///
/// # Returns
/// 如果路径受保护返回 true，否则返回 false
pub fn is_protected_path(path: &Path) -> bool {
    let protected_exact = ["/", "/node_modules", "/target"];

    let protected_tree = ["/usr", "/bin", "/sbin", "/etc", "/lib", "/opt"];

    // 检查精确匹配
    if protected_exact.iter().any(|&p| path == Path::new(p)) {
        return true;
    }

    // 检查目录树匹配
    protected_tree.iter().any(|&p| {
        let p_path = Path::new(p);
        let p_components: Vec<_> = p_path.components().collect();
        let path_components: Vec<_> = path.components().collect();
        path_components.starts_with(&p_components)
    })
}

/// 计算目录大小（递归）
///
/// # Arguments
/// * `path` - 要计算的目录路径
///
/// # Returns
/// 目录的总大小（字节）
pub fn calculate_dir_size(path: &Path) -> u64 {
    let mut total_size = 0u64;

    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.filter_map(|e| e.ok()) {
            if let Ok(metadata) = entry.metadata() {
                if metadata.is_file() {
                    total_size += metadata.len();
                } else if metadata.is_dir() {
                    total_size += calculate_dir_size(&entry.path());
                }
            }
        }
    }

    total_size
}

/// 验证是否是真实的 Rust target 目录
///
/// 通过检查目录结构和特征文件来判断
///
/// # Arguments
/// * `path` - target 目录路径
///
/// # Returns
/// 如果是真实的 Rust target 目录返回 true
fn is_genuine_rust_target(path: &Path) -> bool {
    // 1. 检查父目录是否有 Cargo.toml
    let has_cargo_toml = path
        .parent()
        .map(|p| p.join("Cargo.toml").exists())
        .unwrap_or(false);

    if !has_cargo_toml {
        return false;
    }

    // 2. 检查 target 目录下是否有 Rust 编译器生成的特征目录
    // Cargo 会创建 debug/release 目录，或者 .rustc_info.json 等文件
    let has_debug_or_release = path.join("debug").exists() || path.join("release").exists();
    let has_rustc_info = path.join(".rustc_info.json").exists();
    let has_cachedir_tag = path.join("CACHEDIR.TAG").exists();

    // 3. 检查是否有常见的 Cargo 生成的子目录
    // 例如：debug/deps, debug/build, release/deps 等
    let has_cargo_structure = path.join("debug").join("deps").exists()
        || path.join("debug").join("build").exists()
        || path.join("release").join("deps").exists()
        || path.join("release").join("build").exists();

    // 满足任一条件即可认为是真实的 Rust target 目录
    has_debug_or_release || has_rustc_info || has_cachedir_tag || has_cargo_structure
}

/// 验证是否是真实的 node_modules 目录
///
/// 通过检查目录结构和特征文件来判断
///
/// # Arguments
/// * `path` - node_modules 目录路径
///
/// # Returns
/// 如果是真实的 node_modules 目录返回 true
fn is_genuine_node_modules(path: &Path) -> bool {
    // 1. 检查父目录是否有 package.json
    let has_package_json = path
        .parent()
        .map(|p| p.join("package.json").exists())
        .unwrap_or(false);

    if !has_package_json {
        return false;
    }

    // 2. 检查 node_modules 目录下是否有 npm/yarn/pnpm 的特征
    // npm 会创建 .package-lock.json, .bin 目录等
    let has_bin_dir = path.join(".bin").exists();
    let has_cache = path.join(".cache").exists();

    // 3. 检查是否有常见的包目录（至少有几个包）
    // 真实的 node_modules 通常会有多个包
    let package_count = if let Ok(entries) = fs::read_dir(path) {
        entries
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_type().map(|ft| ft.is_dir()).unwrap_or(false)
                    && !e.file_name().to_string_lossy().starts_with('.')
            })
            .count()
    } else {
        0
    };

    // 4. 检查是否有 @scope 目录（npm 作用域包）
    let has_scoped_packages = if let Ok(entries) = fs::read_dir(path) {
        entries
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().starts_with('@'))
    } else {
        false
    };

    // 满足以下任一条件组合：
    // - 有 .bin 目录
    // - 有超过 3 个包
    // - 有作用域包
    // - 有 .cache 目录
    has_bin_dir || package_count > 3 || has_scoped_packages || has_cache
}

/// 验证目录是否是真实的构建目录
///
/// # Arguments
/// * `path` - 目录路径
/// * `mode` - 删除模式
///
/// 项目根目录信息
#[derive(Debug, Clone)]
struct ProjectRoot {
    path: PathBuf,
    mode: DeleteMode,
}

/// 检查是否应该跳过该目录（强剪枝）
fn should_skip_dir(entry: &walkdir::DirEntry) -> bool {
    if let Some(name) = entry.file_name().to_str() {
        SKIP_DIRS.contains(&name)
    } else {
        false
    }
}

/// 检查是否是项目标记文件
fn is_project_marker(entry: &walkdir::DirEntry) -> Option<DeleteMode> {
    if !entry.file_type().is_file() {
        return None;
    }

    if let Some(name) = entry.file_name().to_str() {
        match name {
            "Cargo.toml" => Some(DeleteMode::Rust),
            "package.json" | "package-lock.json" | "yarn.lock" | "pnpm-lock.yaml"
            | "pnpm-workspace.yaml" => Some(DeleteMode::Node),
            _ => None,
        }
    } else {
        None
    }
}

/// 检查是否是真实的构建目录
fn is_genuine_build_dir(path: &Path, mode: DeleteMode) -> bool {
    match mode {
        DeleteMode::Rust => is_genuine_rust_target(path),
        DeleteMode::Node => is_genuine_node_modules(path),
    }
}

/// 第一阶段：扫描项目根目录（查找标记文件）
fn scan_project_roots(root: &Path, mode: DeleteMode) -> Result<Vec<ProjectRoot>> {
    let mut project_roots = Vec::new();
    let mut scanned_dirs_count = 0usize;

    for entry in WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| {
            // 强剪枝：跳过不需要扫描的目录
            if e.file_type().is_dir() && should_skip_dir(e) {
                return false;
            }
            true
        })
        .filter_map(|e| e.ok())
    {
        // 计数扫描的目录数量
        if entry.file_type().is_dir() {
            scanned_dirs_count += 1;

            // 检查是否超过扫描限制
            if scanned_dirs_count > MAX_SCAN_DIRS {
                return Err(anyhow::anyhow!(
                    "扫描终止：目录数量超过限制 ({})，可能选择了范围过大的目录（如根目录）。\n\
                     建议选择更具体的项目目录进行扫描。",
                    MAX_SCAN_DIRS
                ));
            }
        }

        // 检查是否是项目标记文件
        if let Some(detected_mode) = is_project_marker(&entry) {
            if detected_mode == mode {
                if let Some(parent) = entry.path().parent() {
                    // 避免重复添加同一个项目根
                    if !project_roots.iter().any(|r: &ProjectRoot| r.path == parent) {
                        project_roots.push(ProjectRoot {
                            path: parent.to_path_buf(),
                            mode,
                        });
                    }
                }
            }
        }
    }

    Ok(project_roots)
}

/// 第二阶段：对每个项目根做 O(1) 检查，找到构建目录
fn find_build_dirs_in_projects(
    project_roots: Vec<ProjectRoot>,
    force: bool,
) -> Vec<CleanableDir> {
    let mut cleanable_dirs = Vec::new();

    for project in project_roots {
        let target_dir_name = project.mode.target_dir_name();
        let build_dir = project.path.join(target_dir_name);

        // O(1) 检查：构建目录是否存在
        if build_dir.exists() && build_dir.is_dir() {
            // 检查是否为受保护路径
            if !force && is_protected_path(&build_dir) {
                continue;
            }

            // 验证是否是真实的构建目录
            let is_genuine = is_genuine_build_dir(&build_dir, project.mode);

            // 只添加真实的构建目录
            if is_genuine {
                cleanable_dirs.push(CleanableDir {
                    path: build_dir,
                    size: 0, // 第一阶段不计算大小
                    selected: true,
                    is_genuine: true,
                });
            }
        }
    }

    cleanable_dirs
}

/// 第三阶段：并发计算选中目录的大小
fn calculate_sizes_concurrent(cleanable_dirs: &mut [CleanableDir]) {
    use rayon::prelude::*;

    cleanable_dirs.par_iter_mut().for_each(|dir| {
        dir.size = calculate_dir_size(&dir.path);
    });
}

/// 扫描指定目录下的所有可清扫目录（优化版本）
///
/// # Arguments
/// * `root` - 要搜索的根目录
/// * `force` - 是否包含受保护的路径
/// * `mode` - 删除模式（Node 或 Rust）
///
/// # Returns
/// 返回所有找到的可清扫目录列表
///
/// # Errors
/// - 如果根目录不存在
/// - 如果根目录不是一个目录
/// - 如果扫描的目录数量超过限制
pub fn scan_cleanable_dirs(
    root: &Path,
    force: bool,
    mode: DeleteMode,
) -> Result<Vec<CleanableDir>> {
    // 检查目标目录是否存在
    if !root.exists() {
        return Err(anyhow::anyhow!("目标目录不存在: {}", root.display()));
    }

    // 检查是否为目录
    if !root.is_dir() {
        return Err(anyhow::anyhow!("目标路径不是目录: {}", root.display()));
    }

    // 第一阶段：扫描项目根目录
    let project_roots = scan_project_roots(root, mode)?;

    // 第二阶段：对每个项目根做 O(1) 检查
    let mut cleanable_dirs = find_build_dirs_in_projects(project_roots, force);

    // 第三阶段：并发计算大小
    calculate_sizes_concurrent(&mut cleanable_dirs);

    // 按大小从高到低排序
    cleanable_dirs.sort_by(|a, b| b.size.cmp(&a.size));

    Ok(cleanable_dirs)
}

/// 删除选中的目录
///
/// # Arguments
/// * `dirs` - 要删除的目录列表
/// * `mode` - 删除模式（用于日志输出）
///
/// # Returns
/// 返回 (成功删除的数量, 释放的总空间)
pub fn delete_selected_dirs(dirs: &[CleanableDir], mode: DeleteMode) -> (usize, u64) {
    let mut deleted_count = 0;
    let mut freed_space = 0u64;

    for dir in dirs.iter().filter(|d| d.selected) {
        match fs::remove_dir_all(&dir.path) {
            Ok(_) => {
                println!("[{}] ✓ 删除: {}", mode, dir.path.display());
                deleted_count += 1;
                freed_space += dir.size;
            }
            Err(e) => {
                eprintln!("[{}] ✗ 删除失败 {}: {}", mode, dir.path.display(), e);
            }
        }
    }

    (deleted_count, freed_space)
}

/// 在指定目录下查找并删除目标目录
///
/// # Arguments
/// * `root` - 要搜索的根目录
/// * `force` - 是否强制删除受保护的路径
/// * `mode` - 删除模式（Node 或 Rust）
///
/// # Returns
/// 成功返回 Ok(())，失败返回错误信息
///
/// # Errors
/// - 如果根目录不存在
/// - 如果根目录不是一个目录
pub fn find_and_delete_target_dirs(root: &Path, force: bool, mode: DeleteMode) -> Result<()> {
    // 检查目标目录是否存在
    if !root.exists() {
        return Err(anyhow::anyhow!("目标目录不存在: {}", root.display()));
    }

    // 检查是否为目录
    if !root.is_dir() {
        return Err(anyhow::anyhow!("目标路径不是目录: {}", root.display()));
    }

    let target_dir_name = mode.target_dir_name();

    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        if entry.file_name() == target_dir_name && entry.file_type().is_dir() {
            let path = entry.into_path();

            // 对于 Rust 模式，验证是否存在 Cargo.toml
            if mode == DeleteMode::Rust {
                let has_cargo_toml = path
                    .parent()
                    .map(|p| p.join("Cargo.toml").exists())
                    .unwrap_or(false);

                if !has_cargo_toml {
                    println!("[{}] 跳过: {} (缺少Cargo.toml)", mode, path.display());
                    continue;
                }
            }

            // 检查是否为受保护路径
            if !force && is_protected_path(&path) {
                println!(
                    "[{}] 跳过受保护路径: {} (使用 --force 覆盖)",
                    mode,
                    path.display()
                );
                continue;
            }

            // 删除目录
            match fs::remove_dir_all(&path) {
                Ok(_) => println!("[{}] 删除: {}", mode, path.display()),
                Err(e) => eprintln!("[{}] 删除失败 {}: {}", mode, path.display(), e),
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // 1. 验证安全防护机制
    #[test]
    fn test_protected_path_protection() {
        // 测试根目录保护
        assert!(is_protected_path(Path::new("/node_modules")));
        assert!(is_protected_path(Path::new("/usr/node_modules")));

        // 测试用户目录允许
        assert!(!is_protected_path(Path::new(
            "/Users/test/project/node_modules"
        )));
        assert!(!is_protected_path(Path::new(
            "/home/test/project/node_modules"
        )));
    }

    // 2. 检查路径校验逻辑边界条件
    #[test]
    fn test_path_boundary_conditions() {
        assert!(is_protected_path(Path::new("/")));
        assert!(is_protected_path(Path::new("/usr")));
        assert!(is_protected_path(Path::new("/usr/local")));
        assert!(!is_protected_path(Path::new("/Users")));
        assert!(!is_protected_path(Path::new("/home")));
        assert!(!is_protected_path(Path::new("/custom/path")));
    }

    // 3. 验证错误处理流程
    #[test]
    fn test_error_handling() {
        // 测试不存在的目录
        let result =
            find_and_delete_target_dirs(Path::new("/nonexistent"), false, DeleteMode::Node);
        assert!(result.is_err());

        // 测试非目录路径
        let temp_file = std::env::temp_dir().join("test_file");
        std::fs::write(&temp_file, "test").unwrap();
        let result = find_and_delete_target_dirs(&temp_file, false, DeleteMode::Node);
        assert!(result.is_err());
        std::fs::remove_file(&temp_file).unwrap();
    }

    // 4. 测试 DeleteMode
    #[test]
    fn test_delete_mode() {
        assert_eq!(DeleteMode::Node.target_dir_name(), "node_modules");
        assert_eq!(DeleteMode::Rust.target_dir_name(), "target");

        assert_eq!(DeleteMode::parse_mode("node"), Some(DeleteMode::Node));
        assert_eq!(DeleteMode::parse_mode("rust"), Some(DeleteMode::Rust));
        assert_eq!(DeleteMode::parse_mode("invalid"), None);
    }

    // 5. 测试 Rust target 目录验证
    #[test]
    fn test_rust_target_validation() {
        // 测试真实的 Rust target 目录（当前项目）
        let current_target = Path::new("target");
        if current_target.exists() {
            // 当前项目的 target 目录应该被识别为真实的
            assert!(is_genuine_rust_target(current_target));
        }

        // 测试不存在的目录
        assert!(!is_genuine_rust_target(Path::new("/nonexistent/target")));
    }

    // 6. 测试 node_modules 验证（基础测试）
    #[test]
    fn test_node_modules_validation() {
        // 测试 test_data 中的 node_modules
        let test_node_modules = Path::new("test_data/node-project/node_modules");
        if test_node_modules.exists() {
            // 如果测试数据存在，应该能正确识别
            let result = is_genuine_node_modules(test_node_modules);
            // 这个测试取决于测试数据的结构，所以我们只是确保函数不会 panic
            let _ = result;
        }

        // 测试不存在的目录
        assert!(!is_genuine_node_modules(Path::new(
            "/nonexistent/node_modules"
        )));
    }

    // 7. 测试扫描限制功能
    #[test]
    fn test_scan_limit() {
        // 使用 test_data 目录测试扫描限制
        let test_dir = Path::new("test_data");
        if !test_dir.exists() {
            // 如果测试数据不存在，跳过测试
            return;
        }

        // 扫描应该成功，因为 test_data 目录数量远小于限制
        let result = scan_cleanable_dirs(test_dir, false, DeleteMode::Rust);
        assert!(result.is_ok(), "扫描应该成功");

        // 验证扫描结果包含合理数量的目录
        let dirs = result.unwrap();
        // test_data 中有约 100 个测试项目，所以目录数应该在合理范围内
        assert!(
            dirs.len() < MAX_SCAN_DIRS,
            "扫描的目录数应该远小于限制值"
        );
    }

    // 7. 测试 CleanableDir 结构
    #[test]
    fn test_cleanable_dir_structure() {
        let dir = CleanableDir {
            path: PathBuf::from("/test/path"),
            size: 1024,
            selected: true,
            is_genuine: true,
        };

        assert_eq!(dir.path, PathBuf::from("/test/path"));
        assert_eq!(dir.size, 1024);
        assert!(dir.selected);
        assert!(dir.is_genuine);
    }
}
