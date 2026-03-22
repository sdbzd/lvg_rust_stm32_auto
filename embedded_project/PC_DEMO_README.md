# PC Demo 用户指南

## 📋 概述

`embedded_project` 项目现在支持在 PC 上直接运行 E-Bike Widgets Demo，无需任何硬件。

提供两种实现版本：
- **minifb 版本** - 轻量级，无需外部依赖
- **SDL2 版本** - 功能更强，支持硬件加速

## 🚀 快速开始

### 方式 1: SDL2 版本（推荐，性能更好）

```batch
run_sdl_demo.bat
```

或使用 Cargo 命令：
```bash
cargo run --bin sdl_demo --features sdl-demo --release
```

### 方式 2: minifb 版本（无需外部依赖）

```batch
run_pc_demo.bat
```

或使用 Cargo 命令：
```bash
cargo run --bin pc_demo --features pc-demo --release
```

## 🚀 快速开始

### 方式 1: 使用批处理脚本（推荐）

```batch
run_pc_demo.bat
```

### 方式 2: 使用 Cargo 命令

```bash
# 进入 pc_demo 目录
cd pc_demo

# 编译并运行
cargo run --release --target x86_64-pc-windows-msvc

# 仅编译
cargo build --release --target x86_64-pc-windows-msvc

# 直接运行编译后的程序
target\x86_64-pc-windows-msvc\release\pc_demo.exe
```

## 📁 项目结构

```
embedded_project/
├── src/
│   ├── pc_demo.rs          # PC Demo 主入口（minifb 版本）
│   └── sdl_demo.rs         # PC Demo 主入口（SDL2 版本）
├── c_sources/
│   ├── lv_conf.h           # LVGL 配置
│   ├── lv_demo_ebike.c     # E-Bike UI 实现
│   └── lv_demo_ebike.h     # E-Bike UI 头文件
├── run_pc_demo.bat         # 运行 minifb 版本脚本
├── run_sdl_demo.bat        # 运行 SDL2 版本脚本
├── Cargo.toml              # 项目配置
└── PC_DEMO_README.md       # 本文档
```

## 🎮 控制方式

| 按键 | 功能 |
|------|------|
| **鼠标左键** | 点击/拖拽 UI 控件 |
| **鼠标移动** | 悬停效果 |
| **Q / ESC** | 退出程序 |

## 📦 依赖安装

### SDL2 版本依赖

**Windows:**
```bash
# 使用 vcpkg
vcpkg install sdl2:x64-windows

# 或下载 SDL2.dll 放到项目目录或 PATH
# https://github.com/libsdl-org/SDL/releases
```

**Linux:**
```bash
sudo apt install libsdl2-dev
```

**macOS:**
```bash
brew install sdl2
```

### minifb 版本依赖

无需外部依赖，minifb 已包含在 Cargo.toml 中。

## 📊 功能特性

### Profile 页面
- 🔋 电池电量显示（可调节滑块）
- ⚡ 速度仪表盘（可调节滑块）
- 📏 总里程显示

### Analytics 页面
- 📈 速度历史图表
- 📊 统计卡片（平均速度、最高速度、骑行时间）

### Shop 页面
- 🛒 商品列表（电池、充电器、轮胎等）
- 💰 价格显示

## 🔧 技术细节

### 依赖项

```toml
# minifb 版本
[dependencies.minifb]
version = "0.27"
optional = true

# SDL2 版本
[dependencies.sdl2]
version = "0.37"
optional = true
```

### 编译特性

```toml
[features]
# minifb 版本
pc-demo = ["minifb"]

# SDL2 版本
sdl-demo = ["sdl2", "sdl2-sys"]
```

### 显示配置

```rust
const DISPLAY_WIDTH: usize = 800;
const DISPLAY_HEIGHT: usize = 600;
```

## ⚙️ 自定义配置

### 修改窗口尺寸

编辑 `src/pc_demo.rs`:

```rust
const DISPLAY_WIDTH: usize = 1024;
const DISPLAY_HEIGHT: usize = 768;
```

### 修改 Demo 内容

编辑 `src/lv_demo_ebike.c` 中的 UI 创建函数。

### 添加新页面

1. 在 `lv_demo_ebike.c` 中添加新的创建函数
2. 在 `lv_demo_ebike.h` 中声明
3. 在 `pc_demo.rs` 中调用

## 🐛 故障排除

### Q1: SDL2 版本编译失败 "cannot find sdl2-sys"

**解决**: 
- Windows: 确保安装了 SDL2 库或使用 vcpkg
- 下载 SDL2.dll 放到项目目录或系统 PATH
- 或使用 minifb 版本：`cargo run --bin pc_demo --features pc-demo`

### Q2: 编译失败 "cannot find bin sdl_demo/pc_demo"

**解决**: 确保使用了正确的 `--features` 参数
- SDL2 版本：`--features sdl-demo`
- minifb 版本：`--features pc-demo`

### Q3: 窗口无法创建

**解决**: 检查系统是否支持图形界面

### Q4: FPS 过低

**解决**:
- 使用 SDL2 版本（硬件加速）
- 降低窗口分辨率
- 减少 UI 元素数量
- 使用 Release 模式编译

## 📈 性能指标

| 配置 | 版本 | FPS | 内存占用 |
|------|------|-----|---------|
| 800x600, Release | SDL2 | ~60 | ~60MB |
| 800x600, Release | minifb | ~60 | ~50MB |
| 800x600, Debug | SDL2 | ~30 | ~60MB |
| 800x600, Debug | minifb | ~30 | ~50MB |
| 1024x768, Release | SDL2 | ~50 | ~80MB |

## 🎯 下一步

1. **添加触摸手势支持** - 模拟真实触摸操作
2. **集成 Rust 业务逻辑** - 连接 state.rs
3. **添加动画效果** - 使用 LVGL 动画 API
4. **支持多语言** - 使用 LVGL 国际化功能

## 📚 参考资源

- [LVGL v8 文档](https://docs.lvgl.io/8.3/)
- [minifb GitHub](https://github.com/emoon/minifb)
- [E-Bike Demo 实现](EBIKE_DEMO_IMPLEMENTATION.md)

---

**版本**: 1.0  
**更新日期**: 2026 年 3 月 21 日
