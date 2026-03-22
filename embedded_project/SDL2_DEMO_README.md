# SDL2 Demo 实现说明

## 概述

本项目现在支持使用 SDL2 来显示 demo，使用 Rust + SDL2 实现。

### SDL2 简化版 (`sdl_simple_demo.rs`)
- **特点**: 纯 Rust 实现，使用 SDL2 进行窗口管理和渲染
- **依赖**: SDL2 会自动下载和编译（使用 `bundled` 特性）
- **状态**: ✅ 已完成

---

## 工程结构

```
embedded_project/
├── src/
│   └── sdl_simple_demo.rs      # SDL2 简化版 demo
├── Cargo.toml
├── build.rs
├── .cargo/
│   └── config.toml             # 包含 advapi32 链接配置
├── run_sdl_simple_demo.bat     # SDL2 简化版运行脚本
└── SDL2_DEMO_README.md         # 本文档
```

---

## 使用方法

### 使用批处理脚本（推荐）

```batch
run_sdl_simple_demo.bat
```

### 使用 Cargo 命令

```bash
# 设置 CMake 兼容性环境变量（如果需要）
set CMAKE_POLICY_VERSION_MINIMUM=3.5

# 编译并运行
cargo run --bin sdl_simple_demo --features sdl-simple-demo --target x86_64-pc-windows-msvc --release

# 仅编译
cargo build --bin sdl_simple_demo --features sdl-simple-demo --target x86_64-pc-windows-msvc --release
```

---

## 依赖说明

### 自动安装的依赖

使用 `bundled` 特性，SDL2 会自动下载源码并编译，无需手动安装：

- **SDL2**: 通过 `sdl2-sys` crate 的 `bundled` 特性自动编译
- **CMake**: 需要预先安装（用于编译 SDL2）

### 系统要求

1. **Rust 工具链**: `x86_64-pc-windows-msvc` 目标
2. **Visual Studio C++ 构建工具**: 用于编译 SDL2
3. **CMake 3.5+**: 用于配置 SDL2 编译

### 安装 CMake

如果 CMake 版本太旧，可以升级：

```bash
# 使用 Chocolatey
choco upgrade cmake -y

# 或从官网下载：https://cmake.org/download/
```

---

## 技术细节

### Cargo.toml 配置

```toml
[dependencies.sdl2]
version = "0.37"
optional = true
features = ["bundled", "static-link"]

[features]
sdl-simple-demo = ["sdl2"]
```

### .cargo/config.toml 配置

```toml
[target.x86_64-pc-windows-msvc]
rustflags = [
  "-l", "advapi32",  # SDL2 需要的 Windows API 库
]
```

### build.rs 配置

```rust
// 为 Windows MSVC 目标添加额外的链接库
if target.contains("windows-msvc") {
    println!("cargo:rustc-link-lib=advapi32");
}
```

---

## 控制方式

| 按键 | 功能 |
|------|------|
| **鼠标移动** | 控制鼠标位置 |
| **鼠标左键** | 点击交互 |
| **Q / ESC** | 退出程序 |

---

## 性能指标

| 配置 | FPS | 内存占用 |
|------|-----|---------|
| 800x600, Release | ~60 | ~60MB |

---

## 编译说明

### 第一次编译

第一次编译时会下载并编译 SDL2 源码，可能需要几分钟时间。

### 常见错误

#### 1. CMake 版本太旧

```
CMake Error at CMakeLists.txt:5 (cmake_minimum_required):
  Compatibility with CMake < 3.5 has been removed from CMake.
```

**解决**: 升级 CMake 到 3.5+ 版本

#### 2. 找不到 Visual Studio 编译器

```
error: failed to run custom build command for `sdl2-sys`
```

**解决**: 安装 Visual Studio C++ 构建工具

#### 3. 链接错误（缺少 advapi32）

```
error LNK2019: 无法解析的外部符号 __imp_RegCloseKey
```

**解决**: 确保 `.cargo/config.toml` 中包含 `advapi32` 链接配置

---

## 下一步计划

1. **集成 LVGL** - 在 SDL2 上运行完整的 LVGL UI
2. **添加 E-Bike 界面** - 移植 E-Bike Demo 到 SDL2
3. **优化渲染性能** - 使用 SDL2 硬件加速

---

## 参考资源

- [SDL2 官网](https://www.libsdl.org/)
- [sdl2 Rust Crate](https://crates.io/crates/sdl2)
- [sdl2-sys bundled 特性](https://docs.rs/sdl2-sys/latest/sdl2_sys/)

---

**更新日期**: 2026 年 3 月 22 日
**状态**: ✅ SDL2 简化版已完成，使用 bundled 特性自动编译 SDL2
