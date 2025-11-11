# clean-codespace# clean-codespace



# clean-codespace

一个智能、安全、高效的项目构建目录清理工具。

可以快速扫描并清理 Rust 项目的 `target` 目录和 Node.js 项目的 `node_modules` 目录，释放磁盘空间。

## ✨ 功能特性

- **两种模式**：支持清理 Rust (`target`) 和 Node.js (`node_modules`) 项目。
- **智能扫描**：只识别真实的项目构建目录，避免误删用户创建的同名文件夹。
- **高效算法**：采用三阶段扫描策略和强剪枝技术，扫描速度极快。
- **交互界面**：提供清爽的交互式界面，让用户自由选择要清理的目录。
- **大小排序**：扫描结果按目录大小从高到低排列，方便优先清理大目录。
- **安全可靠**：内置多重保护机制，防止误删系统关键目录或因全盘扫描导致系统卡死。

## 🚀 使用方法

### 1. 安装

你可以通过以下两种方式安装：

**a) 从源码安装 (需要 Rust 环境)**

```bash
# 克隆仓库
git clone https://github.com/Actrue/clean-codespace
cd clean-codespace

# 编译并安装到你的 cargo bin 目录
cargo install --path .
```

**b) 从 Releases 下载**

直接从项目的 [Releases](https://github.com/Actrue/clean-codespace/releases) 页面下载对应系统的预编译可执行文件。

### 2. 运行

直接在终端运行 `clean-codespace` 即可进入交互模式。

```bash
clean-codespace
```

#### 交互模式示例

程序会引导你完成每一步操作：

```
🧹 欢迎使用 Clean Codespace - 项目清理工具

> 请选择要清扫的目录: /path/to/your/projects
✓ 已选择目录: /path/to/your/projects

> 请选择清扫模式: Rust (清理 target)
✓ 已选择模式: rust (清理 target 目录)

🔍 正在扫描目录...
✓ 找到 3 个 target 目录，总大小: 8.91 GiB
  ├─ 已验证: 3 个 (8.91 GiB)

? 请选择要清扫的目录 (✓=已验证 ?=用户创建，空格选择/取消，→全选 ←全不选，回车确认):
> [x] ✓ /path/to/project-a/target (6.25 GiB)
  [x] ✓ /path/to/project-b/target (1.93 GiB)
  [x] ✓ /path/to/project-c/target (757.89 MiB)

[↑↓ to move, space to select one, → to all, ← to none, type to filter]
```

#### 非交互模式

你也可以通过命令行参数直接运行，适合在脚本中使用。

```bash
# 清理指定路径下的所有 Rust target 目录
clean-codespace --path /path/to/projects --mode rust --yes

# 清理当前路径下的所有 node_modules 目录
clean-codespace --mode node --yes
```

---
*Made with ❤️ and Rust*