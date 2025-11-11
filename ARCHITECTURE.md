# 项目架构说明 v0.2.0

## 目录结构

```
clean-codespace/
├── Cargo.toml          # 项目配置文件
├── README.md           # 项目说明文档
├── ARCHITECTURE.md     # 架构说明文档（本文件）
├── FEATURES.md         # 功能详细说明
├── src/
│   ├── lib.rs         # 库代码：核心逻辑和公共API
│   └── main.rs        # 二进制入口：交互式CLI和参数解析
├── test_data/          # 测试数据目录
└── target/             # 编译输出目录（.gitignore）
```

## 架构设计

本项目严格遵循 Rust 的 lib + bin 最佳实践：

### 1. 库模块 (`src/lib.rs`)

**职责**：提供核心业务逻辑和可重用的公共 API

**主要组件**：

- **`DeleteMode` 枚举**
  - 定义删除模式（Node.js 或 Rust）
  - 提供相关的辅助方法
  - 实现 `Display` trait 用于格式化输出

- **`CleanableDir` 结构体** ⭐ 新增
  - 表示可清扫的目录信息
  - 包含路径、大小、选择状态
  - 用于交互式选择和统计

- **`is_protected_path()` 函数**
  - 检查路径是否受保护
  - 防止误删除系统关键目录
  - 支持精确匹配和目录树匹配两种模式

- **`calculate_dir_size()` 函数** ⭐ 新增
  - 递归计算目录大小
  - 用于显示空间统计
  - 优化的性能实现

- **`scan_cleanable_dirs()` 函数** ⭐ 新增
  - 扫描所有可清扫的目录
  - 计算每个目录的大小
  - 返回完整的目录列表
  - 应用安全过滤规则

- **`delete_selected_dirs()` 函数** ⭐ 新增
  - 删除用户选中的目录
  - 返回删除统计（数量、空间）
  - 详细的操作反馈

- **`find_and_delete_target_dirs()` 函数**
  - 保留用于向后兼容
  - 非交互模式使用
  - 一键删除所有找到的目录

- **测试模块**
  - 完整的单元测试覆盖
  - 测试边界条件和错误处理

**设计原则**：
- 所有公共 API 都提供详细的文档注释
- 函数签名清晰，职责单一
- 错误处理使用 `anyhow::Result`
- 可独立测试和使用
- 支持交互式和非交互式两种模式

### 2. 二进制入口 (`src/main.rs`)

**职责**：交互式CLI界面和命令行接口

**主要功能**：

**交互模式** ⭐ 新增：
- `run_interactive_mode()`: 主交互流程控制
- `select_directory()`: 目录选择界面
- `select_mode()`: 模式选择界面
- `select_dirs_to_clean()`: 目录多选界面

**非交互模式**：
- `run_non_interactive_mode()`: 命令行参数模式
- CLI 参数解析（使用 `clap`）
- 向后兼容旧版本

**用户体验**：
- 使用 emoji 图标增强视觉效果
- 进度提示和状态反馈
- 详细的统计报告
- 友好的错误信息

**设计原则**：
- 保持简洁，只负责 UI 层面的逻辑
- 所有业务逻辑都委托给库模块
- 清晰的用户交互流程
- 优雅的错误处理

### 3. 依赖管理

**核心依赖**：
- `walkdir`: 递归目录遍历
- `clap`: 命令行参数解析
- `anyhow`: 错误处理
- `inquire`: 交互式CLI界面 ⭐ 新增
- `humansize`: 人类可读的文件大小格式化 ⭐ 新增
- `dirs`: 系统目录路径获取 ⭐ 新增

**Cargo 配置**：
- Edition: 2021
- 支持 release 优化编译

## 架构升级说明

### v0.1.0 → v0.2.0 主要变化

**1. 模式分离**
- 原来：只支持命令行参数模式
- 现在：支持交互模式（默认）+ 非交互模式

**2. 用户体验升级**
- 原来：直接执行删除
- 现在：扫描 → 预览 → 选择 → 确认 → 删除

**3. 功能增强**
- 新增目录大小计算
- 新增空间统计展示
- 新增灵活的目录选择
- 新增详细的结果报告

**4. API 扩展**
```rust
// 新增的公共 API
pub struct CleanableDir { ... }
pub fn calculate_dir_size(path: &Path) -> u64;
pub fn scan_cleanable_dirs(root: &Path, force: bool, mode: DeleteMode) -> Result<Vec<CleanableDir>>;
pub fn delete_selected_dirs(dirs: &[CleanableDir], mode: DeleteMode) -> (usize, u64);

// 保留的 API（向后兼容）
pub fn find_and_delete_target_dirs(root: &Path, force: bool, mode: DeleteMode) -> Result<()>;
```

## 代码质量保证

### 编译检查
```bash
cargo check        # 快速类型检查
cargo build        # 完整编译
cargo build --release  # 发布版本编译
```

### 代码质量
```bash
cargo clippy -- -D warnings  # Lint 检查，将警告视为错误
cargo fmt                    # 代码格式化
cargo fmt -- --check        # 检查格式是否符合规范
```

### 测试
```bash
cargo test                   # 运行所有测试
cargo test -- --nocapture   # 显示测试输出
```

## 安全特性

1. **路径保护机制**
   - 禁止删除系统关键目录（`/usr`, `/bin`, `/sbin` 等）
   - 禁止删除根目录及其直接子目录
   - 可通过 `--force` 标志覆盖（需谨慎使用）

2. **智能验证**
   - Node 模式：删除所有 `node_modules` 目录
   - Rust 模式：只删除有 `Cargo.toml` 的项目的 `target` 目录

3. **详细日志**
   - 显示每个删除操作的结果
   - 记录跳过的路径及原因
   - 报告删除失败的详细错误信息

## 扩展性

代码结构设计支持以下扩展：

1. **添加新的删除模式**：在 `DeleteMode` 枚举中添加新变体
2. **自定义保护规则**：修改 `is_protected_path()` 函数
3. **作为库使用**：其他 Rust 项目可以直接依赖此 crate

## 最佳实践总结

✅ **已实现的最佳实践**：
- [x] lib/bin 分离架构
- [x] 完整的文档注释
- [x] 单元测试覆盖
- [x] 错误处理机制
- [x] Clippy 无警告
- [x] 代码格式化
- [x] 类型安全设计
- [x] 公共 API 设计清晰

## 维护指南

1. **添加新功能**：优先在 `lib.rs` 中实现，保持 `main.rs` 简洁
2. **修改核心逻辑**：确保更新相关测试
3. **更新文档**：同步更新代码注释和 README
4. **发布前检查**：运行完整的测试和 lint 流程
