# 更新日志 - Clean Codespace

## v0.3.0 (2025-11-11) - 智能验证版本

### 🎯 新增功能

#### 1. **智能目录验证系统**

程序现在会深度检查目录结构和特征，确保只删除真正的构建目录，而不是用户自己创建的同名目录。

##### Rust Target 验证

验证 `target` 目录是否是真实的 Rust 编译目录，通过以下特征：

- ✅ 父目录必须包含 `Cargo.toml`
- ✅ 包含 `debug/` 或 `release/` 子目录
- ✅ 包含 `.rustc_info.json` 文件
- ✅ 包含 `CACHEDIR.TAG` 文件
- ✅ 包含典型的 Cargo 结构（`debug/deps`、`debug/build` 等）

**示例：**
```
✓ /project/target          # 真实的 Rust target
✗ /my_files/target         # 用户自建的 target 目录
```

##### Node.js node_modules 验证

验证 `node_modules` 目录是否是真实的 npm/yarn/pnpm 包管理器生成的目录，通过以下特征：

- ✅ 父目录必须包含 `package.json`
- ✅ 包含 `.bin/` 目录（npm 的可执行文件链接）
- ✅ 包含 `.cache/` 目录
- ✅ 包含超过 3 个包目录
- ✅ 包含 npm 作用域包（`@scope/package`）

**示例：**
```
✓ /project/node_modules    # 真实的 npm 依赖目录
✗ /backup/node_modules     # 用户自建的备份目录
```

#### 2. **智能默认选择**

- ✅ **已验证的目录**：默认选中，可以安全删除
- ⚠️ **可疑的目录**：默认不选中，需要用户手动确认

#### 3. **增强的状态显示**

扫描结果现在会明确区分：

```
✓ 找到 5 个 target 目录，总大小: 2.5 GiB
  ├─ 已验证: 4 个 (2.3 GiB)
  └─ 可疑: 1 个 (200 MiB) - 默认不选中
```

#### 4. **可视化标记**

在选择界面中，每个目录都有清晰的状态标记：

```
? 请选择要清扫的目录 (✓=已验证 ?=可疑，空格选择/取消，回车确认):
❯ ✓ /projects/rust-app/target (500 MiB)
  ✓ /projects/web-app/node_modules (300 MiB)
  ? /backup/target (200 MiB)          # 可疑，默认不选
```

### 🔄 改进的功能

#### 安全性提升

1. **双重验证**：不仅检查父目录的配置文件，还验证目录内部结构
2. **默认保守**：可疑目录默认不选中，避免误删
3. **明确提示**：清楚告知用户哪些目录已验证，哪些需要谨慎

#### 用户体验优化

1. **分层统计**：区分显示已验证和可疑的目录数量
2. **清晰标记**：使用 ✓ 和 ? 符号直观显示验证状态
3. **智能默认**：根据验证结果自动设置默认选择

### 📊 技术实现

#### 新增 API

```rust
// CleanableDir 结构增加字段
pub struct CleanableDir {
    pub path: PathBuf,
    pub size: u64,
    pub selected: bool,
    pub is_genuine: bool,  // 新增：是否是真实的构建目录
}

// 新增验证函数
fn is_genuine_rust_target(path: &Path) -> bool;
fn is_genuine_node_modules(path: &Path) -> bool;
fn is_genuine_build_dir(path: &Path, mode: DeleteMode) -> bool;
```

#### 验证逻辑流程

```
扫描目录
    ↓
检查目录名称匹配
    ↓
检查受保护路径
    ↓
验证目录特征 ← 新增
    ↓
标记验证状态
    ↓
根据状态设置默认选择
```

### 🧪 测试覆盖

新增测试用例：

- `test_rust_target_validation`: 验证 Rust target 识别
- `test_node_modules_validation`: 验证 node_modules 识别
- `test_cleanable_dir_structure`: 验证数据结构

总测试数：7 个（新增 3 个）

### 📝 使用示例

#### 示例 1：全选已验证的目录

```bash
$ clean-codespace

🔍 正在扫描目录...
✓ 找到 3 个 node_modules 目录，总大小: 800 MiB
  ├─ 已验证: 2 个 (600 MiB)
  └─ 可疑: 1 个 (200 MiB) - 默认不选中

? 是否全选所有已验证的目录? › yes

📊 已选择 2 个目录，预计释放空间: 600 MiB
```

#### 示例 2：手动选择包含可疑目录

```bash
? 是否全选所有已验证的目录? › no

? 请选择要清扫的目录 (✓=已验证 ?=可疑，空格选择/取消，回车确认):
❯ ✓ /projects/app1/node_modules (300 MiB)  # 默认选中
  ✓ /projects/app2/node_modules (300 MiB)  # 默认选中
  ? /backup/node_modules (200 MiB)         # 默认不选，需手动选择
```

### ⚡ 性能影响

- 扫描速度：轻微下降（增加了目录内容检查）
- 准确性：大幅提升（显著减少误删风险）
- 内存使用：基本无影响

### 🔧 向后兼容

- ✅ 完全兼容 v0.2.0 的所有功能
- ✅ 非交互模式保持不变
- ✅ API 向后兼容（新增字段有默认值）

### 📚 文档更新

- 更新了 README.md
- 新增了本更新日志
- 更新了架构文档

### 🐛 已知问题

无

### 🎯 未来计划

- [ ] 添加自定义验证规则配置
- [ ] 支持更多构建工具的目录识别
- [ ] 添加 `.gitignore` 规则集成
- [ ] 支持并行扫描提升性能

---

## v0.2.0 (2025-11-11) - 交互式版本

### 新增功能
- 完整的交互式CLI界面
- 目录大小实时计算
- 灵活的目录选择
- 详细的统计报告

---

## v0.1.0 (初始版本)

### 基础功能
- 命令行参数删除
- 双模式支持（Node/Rust）
- 安全防护机制
