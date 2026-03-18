# Rust 示例工程

基于 `doc.md` 文档中的 Rust 代码示例构建的工程。

## 工程结构

```
rust_examples/
├── Cargo.toml              # Workspace 配置
├── ch01_zero_cost/         # 第1章：零成本抽象
├── ch02_memory_layout/     # 第2章 §2.0：内存布局基础
├── ch02_ownership/         # 第2章 §2.1：所有权系统
├── ch02_borrowing/         # 第2章 §2.2：借用与生命周期
├── ch02_smart_pointers/   # 第2章 §2.3：智能指针
├── ch02_memory_safety/    # 第2章 §2.4：内存安全保证
├── ch03_error_handling/   # 第3章：错误处理机制
├── ch04_oop/              # 第4章：面向对象设计
└── .vscode/               # VSCode 配置
```

## 快速开始

### 在 VSCode 中运行

1. 用 VSCode 打开 `rust_examples` 目录
2. 安装 Rust Analyzer 扩展
3. 按 `F5` 或点击"运行和调试"，选择要运行的示例：
   - `ch01: 零成本抽象`
   - `ch02: 内存布局`
   - `ch02: 所有权系统`
   - `ch02: 借用与生命周期`
   - `ch02: 智能指针`
   - `ch02: 内存安全保证`
   - `ch03: 错误处理`
   - `ch04: 面向对象设计`

### 命令行运行

```bash
# 进入工作目录
cd rust_examples

# 运行所有示例（需要分别运行）
cargo run --bin ch01_zero_cost
cargo run --bin ch02_memory_layout
cargo run --bin ch02_ownership
cargo run --bin ch02_borrowing
cargo run --bin ch02_smart_pointers
cargo run --bin ch02_memory_safety
cargo run --bin ch03_error_handling
cargo run --bin ch04_oop
```

## 运行结果示例

### ch01_zero_cost
```
=== 第1章：零成本抽象 ===

--- 示例1：迭代器 vs 手动循环 ---
迭代器结果: 501000  耗时: 36.583µs
手动循环结果: 501000  耗时: 17.959µs
✅ 两种写法结果完全一致，迭代器版本更易读、更安全

--- 示例2：惰性求值（对比 Kotlin 中间集合问题）---
激活项目的UI更新（惰性迭代器，无中间集合）:
  更新UI: [UI] A = 10
  更新UI: [UI] C = 30
✅ 整个链式调用只遍历一次，无中间集合，对比 Kotlin 的 GC 压力
```

## VSCode 调试

调试配置位于 `.vscode/launch.json`，每个示例都有独立的调试配置：

- **断点调试**：在代码行号左侧点击设置断点
- **变量查看**：调试时可在左侧面板查看变量值
- **调用堆栈**：查看函数调用链

## 编译项目

```bash
# 编译所有示例
cargo build

# 编译特定示例
cargo build --bin ch01_zero_cost
```
