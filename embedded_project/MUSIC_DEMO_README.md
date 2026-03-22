# LVGL Music Player Demo 集成指南

## 概述

本项目已集成 LVGL v8 的 Music Player Demo，可以在 PC 上运行并后续移植到 STM32。

## 已完成的工作

### 1. 配置 LVGL
- ✅ 在 `src/lv_conf.h` 中启用 `LV_USE_DEMO_MUSIC = 1`
- ✅ 配置 `LV_DEMO_MUSIC_LARGE = 1` 使用大尺寸资源
- ✅ 配置 `LV_DEMO_MUSIC_AUTO_PLAY = 1` 启用自动播放

### 2. 更新 build.rs
- ✅ 添加 Music Demo 源文件编译：
  - `lv_demo_music.c`
  - `lv_demo_music_main.c`
  - `lv_demo_music_list.c`
- ✅ 添加 Music Demo 图片资源（大尺寸版本）

### 3. 创建 PC 版入口
- ✅ 创建 `src/lvgl_music_demo.rs` - Rust 入口文件
- ✅ 实现 SDL2 窗口管理和渲染
- ✅ 实现 LVGL tick 和 timer 处理
- ✅ 实现鼠标输入处理

### 4. 更新 Cargo.toml
- ✅ 添加 `lvgl_music_demo` binary 目标
- ✅ 添加 `lvgl-music` 特性

## 使用方法

### PC 版编译命令

```bash
# 设置 CMake 兼容性环境变量
set CMAKE_POLICY_VERSION_MINIMUM=3.5

# 编译 Music Demo
cargo build --bin lvgl_music_demo --features lvgl-music --target x86_64-pc-windows-msvc --release

# 运行 Music Demo
cargo run --bin lvgl_music_demo --features lvgl-music --target x86_64-pc-windows-msvc --release
```

### 运行脚本

创建 `run_music_demo.bat`:

```batch
@echo off
set CMAKE_POLICY_VERSION_MINIMUM=3.5
cargo run --bin lvgl_music_demo --features lvgl-music --target x86_64-pc-windows-msvc --release
```

## 已知问题

### MSVC 编译问题

**问题**: 在 Windows MSVC 上编译 LVGL C 代码时失败。

**错误信息**:
```
error occurred in cc-rs: command did not execute successfully (status code exit code: 2)
```

**原因**:
1. `cc` crate 在 MSVC 上默认添加 `-W4` 标志，与手动添加的 `/w` 冲突
2. MSVC 需要 Windows SDK 头文件路径（stdint.h, stddef.h 等）
3. LVGL 使用 C99 特性，MSVC 支持不完整

**解决方案**:

#### 方案 1: 使用 GNU 工具链（推荐）

安装 MinGW 工具链：
```bash
rustup target add x86_64-pc-windows-gnu
```

然后使用 GNU 目标编译：
```bash
cargo build --bin lvgl_music_demo --features lvgl-music --target x86_64-pc-windows-gnu --release
```

#### 方案 2: 使用 clang-cl

安装 LLVM/Clang，然后设置环境变量：
```bash
set CC=clang-cl
set CXX=clang-cl
cargo build --bin lvgl_music_demo --features lvgl-music --target x86_64-pc-windows-msvc --release
```

#### 方案 3: 修复 MSVC 编译配置

需要修改 `cc` crate 的行为或等待上游修复。

## 工程结构

```
embedded_project/
├── src/
│   ├── lv_conf.h                 # LVGL 配置文件
│   ├── lvgl_music_demo.rs        # Music Demo Rust 入口
│   └── ...
├── vendor/
│   ├── lvgl_v8/                  # LVGL 核心库
│   └── lvgl_demos_v8/            # LVGL Demos
│       └── music/                # Music Demo
│           ├── lv_demo_music.c
│           ├── lv_demo_music_main.c
│           ├── lv_demo_music_list.c
│           └── assets/           # 图片资源
├── build.rs                      # 构建脚本
├── Cargo.toml                    # Rust 项目配置
└── .cargo/
    └── config.toml               # 目标特定配置
```

## Music Demo 功能

- 🎵 音乐播放器界面
- 📀 专辑封面显示
- 🎼 频谱动画
- 📝 播放列表
- 🎛️ 播放控制（播放/暂停/下一首/上一首）
- 🔄 循环/随机播放模式

## 下一步计划

1. **解决 MSVC 编译问题** - 使用 GNU 工具链或 clang-cl
2. **测试 PC 版功能** - 验证所有 UI 元素正常工作
3. **移植到 STM32** - 创建嵌入式版本
4. **优化性能** - 调整刷新率和动画
5. **添加中文支持** - 添加中文字体

## 参考资源

- [LVGL Music Demo 官方文档](https://github.com/lvgl/lv_demos/tree/master/music)
- [LVGL v8 文档](https://docs.lvgl.io/8.3/)
- [sdl2 Rust Crate](https://crates.io/crates/sdl2)

---

**更新日期**: 2026 年 3 月 22 日
**状态**: PC 版配置完成，MSVC 编译问题待解决
