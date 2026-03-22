# LVGL Rust 模拟器安装指南

本指南介绍如何在 Windows 上安装和配置 LVGL Rust 模拟器环境。

## 📦 系统要求

- Windows 10/11 (64 位)
- Rust 1.70+
- 至少 4GB 可用内存
- 至少 2GB 磁盘空间

## 🚀 快速开始

### 1. 运行自动安装脚本

```batch
install_lvgl_simulator.bat
```

### 2. 安装 SDL2 系统库

#### 方法 1: 使用 vcpkg (推荐)

```bash
# 安装 vcpkg
git clone https://github.com/Microsoft/vcpkg.git C:\vcpkg
cd C:\vcpkg
bootstrap-vcpkg.bat
vcpkg integrate install
vcpkg install sdl2:x64-windows
```

#### 方法 2: 使用 Chocolatey

```bash
choco install sdl2
```

#### 方法 3: 手动安装

1. 访问 [SDL2 发布页](https://github.com/libsdl-org/SDL/releases)
2. 下载 `SDL2-devel-2.x.x-VC.zip` (MSVC 版本)
3. 解压到 `C:\SDL2`
4. 将 `C:\SDL2\lib\x64\SDL2.lib` 添加到库路径
5. 将 `C:\SDL2\bin\x64\SDL2.dll` 复制到项目目录或系统 PATH

### 3. 配置环境变量

设置 LVGL 配置文件路径：

```bash
# PowerShell
$env:DEP_LV_CONFIG_PATH="F:\AI\STM32"

# CMD
set DEP_LV_CONFIG_PATH=F:\AI\STM32
```

### 4. 运行模拟器示例

```bash
# 运行简单模拟器
cargo run --example simple_simulator

# 运行完整模拟器 (需要 lvgl-drivers)
cargo run --example simulator --features simulator
```

## 📁 项目结构

```
project/
├── Cargo.toml              # 项目配置
├── lv_conf.h               # LVGL 配置
├── examples/
│   ├── simple_simulator.rs # 简单模拟器示例
│   └── simulator.rs        # 完整模拟器示例
├── src/
│   └── main.rs             # 嵌入式主程序
└── scripts/
    ├── flash.bat           # 烧录脚本
    └── ...
```

## ⚙️ Cargo.toml 配置

```toml
[dependencies]
lvgl = { version = "0.13", features = ["alloc"] }
embedded-graphics = "0.8"
sdl2 = { version = "0.37", features = ["gfx"] }

[features]
simulator = ["lvgl-drivers"]
```

## 🔧 常见问题

### 1. 编译错误：找不到 SDL2

**解决方案：**
- 确保已安装 SDL2 系统库
- 检查 `PKG_CONFIG_PATH` 环境变量
- 或使用 vcpkg 安装：`vcpkg install sdl2:x64-windows`

### 2. 运行时错误：找不到 SDL2.dll

**解决方案：**
- 将 `SDL2.dll` 复制到可执行文件同目录
- 或将 SDL2 的 bin 目录添加到 PATH

### 3. LVGL 初始化失败

**解决方案：**
- 检查 `lv_conf.h` 是否正确配置
- 确保 `DEP_LV_CONFIG_PATH` 指向包含 `lv_conf.h` 的目录

### 4. 内存不足错误

**解决方案：**
- 在 `lv_conf.h` 中增加 `LV_MEM_SIZE`
- 或减少 `LV_HOR_RES_MAX` 和 `LV_VER_RES_MAX`

## 🎨 创建 LVGL UI

### 基本组件

```rust
use lvgl::{Widget, Container, Label, Btn, Align};

// 创建屏幕
let mut screen = Container::screen();

// 创建标签
let mut label = Label::new(&mut screen)?;
label.set_text("Hello LVGL!");
label.align(&screen, Align::Center, 0, 0);

// 创建按钮
let mut btn = Btn::new(&mut screen)?;
btn.set_size(100, 50);
btn.align(&screen, Align::BottomMid, 0, -20);
```

### 事件处理

```rust
btn.add_event_cb(|e| {
    if e.code() == EVENT_CLICKED {
        println!("按钮被点击!");
    }
}, lvgl::EVENT_CLICKED)?;
```

## 📚 参考资源

- [LVGL Rust 绑定](https://github.com/lvgl/lv_binding_rust)
- [LVGL 文档](https://docs.lvgl.io/)
- [embedded-graphics](https://docs.rs/embedded-graphics/)
- [rust-sdl2](https://github.com/Rust-SDL2/rust-sdl2)

## 🎯 下一步

1. 运行模拟器示例熟悉 LVGL API
2. 创建自定义 UI 界面
3. 将 UI 代码移植到 STM32 嵌入式项目
4. 添加更多组件和交互效果
