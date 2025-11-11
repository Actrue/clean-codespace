# Quick Start Guide - Clean Codespace

## 🚀 快速开始

### 安装

```bash
# 克隆并构建
git clone https://github.com/yourusername/clean-codespace.git
cd clean-codespace
cargo build --release

# 可选：安装到系统路径
sudo cp target/release/clean-codespace /usr/local/bin/
```

或者使用 Cargo 直接安装：

```bash
cargo install --path .
```

## 📖 使用示例

### 示例 1：清理当前项目的 node_modules

**场景**：你正在一个前端项目目录中，想要清理 node_modules

```bash
$ clean-codespace

🧹 欢迎使用 Clean Codespace - 项目清理工具

? 请选择要清扫的目录: 
❯ 当前目录 (.)
  用户主目录 (~)
  自定义路径

# 选择 "当前目录 (.)"

✓ 已选择目录: .

? 请选择清扫模式:
❯ Node.js (清理 node_modules)
  Rust (清理 target)

# 选择 "Node.js (清理 node_modules)"

✓ 已选择模式: node (清理 node_modules 目录)

🔍 正在扫描目录...
✓ 找到 1 个 node_modules 目录，总大小: 250.3 MiB

? 是否全选所有目录? › yes

📊 已选择 1 个目录，预计释放空间: 250.3 MiB
? 确定要删除选中的目录吗? › yes

🗑️  开始删除...

[node] ✓ 删除: ./node_modules

✅ 清理完成！
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
删除目录数: 1
释放空间:   250.3 MiB
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
```

### 示例 2：清理整个工作空间的 Rust target 目录

**场景**：你有多个 Rust 项目，想要一次性清理所有 target 目录

```bash
$ clean-codespace

? 请选择要清扫的目录: 
  当前目录 (.)
❯ 用户主目录 (~)
  自定义路径

# 选择 "用户主目录 (~)"

✓ 已选择目录: /Users/username

? 请选择清扫模式:
  Node.js (清理 node_modules)
❯ Rust (清理 target)

# 选择 "Rust (清理 target)"

🔍 正在扫描目录...
✓ 找到 5 个 target 目录，总大小: 2.5 GiB

? 是否全选所有目录? › yes

📊 已选择 5 个目录，预计释放空间: 2.5 GiB
? 确定要删除选中的目录吗? › yes

🗑️  开始删除...

[rust] ✓ 删除: /Users/username/projects/project1/target
[rust] ✓ 删除: /Users/username/projects/project2/target
[rust] ✓ 删除: /Users/username/projects/project3/target
[rust] ✓ 删除: /Users/username/projects/project4/target
[rust] ✓ 删除: /Users/username/projects/project5/target

✅ 清理完成！
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
删除目录数: 5
释放空间:   2.5 GiB
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
```

### 示例 3：选择性清理特定目录

**场景**：你想要选择性地清理某些 node_modules，而保留其他的

```bash
$ clean-codespace

? 请选择要清扫的目录: 
  当前目录 (.)
  用户主目录 (~)
❯ 自定义路径

# 选择 "自定义路径"

? 请输入目录路径: ~/projects/frontend-projects

✓ 已选择目录: /Users/username/projects/frontend-projects

? 请选择清扫模式:
❯ Node.js (清理 node_modules)
  Rust (清理 target)

🔍 正在扫描目录...
✓ 找到 3 个 node_modules 目录，总大小: 850.5 MiB

? 是否全选所有目录? › no

# 选择 "no" 来自定义选择

? 请选择要清扫的目录 (空格选择/取消，回车确认):
❯ ✓ /Users/username/projects/frontend-projects/old-project/node_modules (300 MiB)
  ✗ /Users/username/projects/frontend-projects/current-project/node_modules (350 MiB)
  ✓ /Users/username/projects/frontend-projects/demo-project/node_modules (200 MiB)

# 使用空格选择/取消，上下箭头移动，回车确认

📊 已选择 2 个目录，预计释放空间: 500 MiB
? 确定要删除选中的目录吗? › yes

🗑️  开始删除...

[node] ✓ 删除: /Users/username/projects/frontend-projects/old-project/node_modules
[node] ✓ 删除: /Users/username/projects/frontend-projects/demo-project/node_modules

✅ 清理完成！
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
删除目录数: 2
释放空间:   500 MiB
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
```

### 示例 4：非交互模式（用于脚本）

**场景**：在 CI/CD 或定时任务中自动清理

```bash
# 清理当前目录的 node_modules
$ clean-codespace --non-interactive --mode node

开始在 . 中查找并删除 node_modules 目录...
[node] ✓ 删除: ./project1/node_modules
[node] ✓ 删除: ./project2/node_modules

操作完成！
删除目录数: 2
释放空间: 500 MiB

# 清理指定目录的 Rust target
$ clean-codespace --non-interactive --mode rust --path ~/rust-projects

开始在 /Users/username/rust-projects 中查找并删除 target 目录...
[rust] ✓ 删除: /Users/username/rust-projects/project1/target
[rust] ✓ 删除: /Users/username/rust-projects/project2/target

操作完成！
删除目录数: 2
释放空间: 1.2 GiB
```

### 示例 5：取消操作

**场景**：在任何步骤都可以安全取消

```bash
$ clean-codespace

🧹 欢迎使用 Clean Codespace - 项目清理工具

? 请选择要清扫的目录: 
❯ 当前目录 (.)
  用户主目录 (~)
  自定义路径

# 按 Esc 或 Ctrl+C 取消

✓ 操作已取消。

# 或者在最终确认时选择 no

? 确定要删除选中的目录吗? › no

✓ 操作已取消。
```

## 💡 实用技巧

### 1. 创建快捷命令

在 `~/.bashrc` 或 `~/.zshrc` 中添加：

```bash
# 快速清理当前目录的 node_modules
alias clean-node="clean-codespace --non-interactive --mode node"

# 快速清理当前目录的 Rust target
alias clean-rust="clean-codespace --non-interactive --mode rust"

# 清理整个用户空间的 node_modules
alias clean-all-node="clean-codespace --non-interactive --mode node --path ~"
```

使用：
```bash
$ clean-node
$ clean-rust
$ clean-all-node
```

### 2. 定时清理脚本

创建 `~/bin/weekly-cleanup.sh`：

```bash
#!/bin/bash

echo "开始每周清理任务..."

# 清理所有项目的 node_modules
clean-codespace --non-interactive --mode node --path ~/projects

# 清理所有 Rust target
clean-codespace --non-interactive --mode rust --path ~/rust-projects

echo "清理完成！"
```

使用 cron 定时执行：
```bash
# 每周日凌晨 2 点执行
0 2 * * 0 ~/bin/weekly-cleanup.sh
```

### 3. 只查看不删除

可以先运行交互模式查看统计，在最后确认时选择 "no" 取消：

```bash
$ clean-codespace
# 跟随提示查看统计信息
# 在最终确认时选择 no 取消操作
```

### 4. 清理前备份重要项目

```bash
# 对重要项目的 node_modules 进行备份
tar -czf node_modules_backup.tar.gz node_modules/

# 然后再清理
clean-codespace
```

### 5. 批量清理多个目录

创建一个脚本：

```bash
#!/bin/bash

DIRS=(
    "~/projects/frontend"
    "~/projects/backend"
    "~/projects/mobile"
)

for dir in "${DIRS[@]}"; do
    echo "清理 $dir ..."
    clean-codespace --non-interactive --mode node --path "$dir"
done
```

## 🔧 故障排查

### 权限错误

```bash
# 如果遇到权限问题
[node] ✗ 删除失败 ./node_modules: Permission denied

# 解决方案：使用 sudo（谨慎）
sudo clean-codespace --non-interactive --mode node
```

### 目录不存在

```bash
# 确保路径正确
$ clean-codespace --non-interactive --path /wrong/path
Error: 目标目录不存在: /wrong/path

# 使用绝对路径或相对路径
$ clean-codespace --non-interactive --path ~/projects
```

### 没有找到目录

```bash
✓ 没有找到可清扫的 node_modules 目录！

# 这是正常的，说明该目录下没有对应的目录
# 可以尝试切换模式或更换搜索路径
```

## 📚 更多信息

- 完整文档：查看 `README.md`
- 功能详解：查看 `FEATURES.md`
- 架构说明：查看 `ARCHITECTURE.md`
- 获取帮助：`clean-codespace --help`
