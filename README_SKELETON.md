# STM32 + LVGL + Rust 项目骨架

本目录包含一个完整的 **STM32 + FSMC LCD + LVGL + Rust** 项目骨架，遵循严格的分层架构设计。

## 📁 目录结构

```
F:\AI\STM32\
├── embedded_project/       # Rust 嵌入式项目
│   ├── Cargo.toml          # Rust 项目配置
│   ├── Cargo.lock          # 依赖锁定文件
│   ├── build.rs            # 构建脚本（编译 C 代码）
│   ├── memory.x            # 链接脚本（内存布局）
│   ├── .cargo/
│   │   └── config.toml     # Cargo 配置（target、runner）
│   └── src/
│       ├── main.rs         # 程序入口
│       ├── lib.rs          # Rust 库入口
│       ├── state.rs        # Rust 业务逻辑层（状态机）
│       ├── lcd.h / lcd.c   # LCD 驱动层（FSMC）
│       ├── ui.h / ui.c     # LVGL UI 层
│       ├── c_glue.h / c_glue.c  # C 胶水层（桥接）
│       └── lv_conf.h       # LVGL 配置文件
├── .vscode/
│   ├── launch.json         # 调试配置
│   └── tasks.json          # 构建任务
├── openocd/
│   ├── interface.cfg       # 调试器配置
│   └── target.cfg          # 目标芯片配置
└── scripts/
    ├── debug.bat           # 调试脚本
    └── flash.bat           # 烧录脚本
```

## 🏗️ 架构分层

```
┌─────────────────────────────────────┐
│     Rust 业务逻辑层 (state.rs)      │
│  - 状态机、AI 逻辑、数据处理          │
│  - 通过 FFI 调用 C 接口              │
└─────────────────┬───────────────────┘
                  │ FFI 调用
┌─────────────────▼───────────────────┐
│     C 胶水层 (c_glue.h/c)           │
│  - UI 操作接口                       │
│  - 事件回调转发                      │
│  - 无业务逻辑                        │
└─────────────────┬───────────────────┘
                  │ LVGL API
┌─────────────────▼───────────────────┐
│     LVGL UI 层 (ui.h/ui.c)          │
│  - 控件创建、界面渲染                │
│  - 动画效果                          │
│  - 不暴露控件指针                    │
└─────────────────┬───────────────────┘
                  │ LCD 驱动 API
┌─────────────────▼───────────────────┐
│     LCD 驱动层 (lcd.h/lcd.c)        │
│  - FSMC 并口驱动                     │
│  - RGB565 格式                       │
│  - 高性能 DMA 传输                   │
└─────────────────────────────────────┘
```

## 🚀 快速开始

### 1. 环境准备

```bash
# 进入项目目录
cd embedded_project

# 安装 Rust 工具链
rustup target add thumbv7m-none-eabi

# 安装 cargo-binutils
cargo install cargo-binutils

# 安装 probe-rs（调试工具）
cargo install probe-rs
```

### 2. 硬件配置

修改以下配置以匹配你的硬件：

- **`embedded_project/memory.x`**: 根据你的 STM32 型号修改 Flash 和 RAM 大小
- **`embedded_project/src/lcd.c`**: 根据你的 LCD 型号修改驱动芯片和引脚定义
- **`embedded_project/.cargo/config.toml`**: 修改 `--chip` 参数为你的芯片型号
- **`embedded_project/src/lv_conf.h`**: 调整屏幕分辨率和内存配置

### 3. 编译项目

```bash
# 进入项目目录
cd embedded_project

# 编译（Debug）
cargo build

# 编译（Release）
cargo build --release

# 烧录并运行
cargo flash --release --chip STM32F103ZE
```

### 4. 调试

```bash
# 使用 probe-rs 调试
probe-rs run --chip STM32F103ZE

# 或使用 VS Code 调试（F5）
```

## 📋 开发规范

### 必须遵守的架构原则

1. **Rust 层（大脑）**
   - ✅ 负责：状态机、AI 逻辑、数据处理
   - ❌ 禁止：直接调用 LVGL、操作 UI 控件指针

2. **C 胶水层（桥接）**
   - ✅ 负责：UI 初始化、提供 UI 操作接口、事件回调转发
   - ❌ 禁止：写业务逻辑、保存状态、复杂判断

3. **LVGL 层**
   - ✅ 负责：UI 控件创建、界面渲染、动画
   - ❌ 禁止：暴露控件指针给外部

4. **LCD 驱动层**
   - ✅ 负责：LCD 初始化、像素绘制、位图传输
   - ❌ 禁止：包含 UI 逻辑

### 数据流（单向）

```
Rust → UI（调用接口）
UI → Rust（事件回调）
```

## 🔌 接口说明

### Rust 调用 UI 更新

```rust
// 在 Rust 中声明 C 接口
extern "C" {
    fn ui_update_state(temperature: i32, is_running: i32, progress: i32);
}

// 调用 UI 更新
unsafe {
    ui_update_state(25, 1, 50);  // 温度 25°C，运行中，进度 50%
}
```

### UI 事件回调 Rust

```c
// C 层声明 extern 函数
extern void rust_on_button_clicked(void);

// LVGL 事件回调中调用
static void btn_event_cb(lv_event_t *e) {
    rust_on_button_clicked();
}
```

```rust
// Rust 实现
#[no_mangle]
pub extern "C" fn rust_on_button_clicked() {
    // 业务逻辑处理
}
```

## 🛠️ TODO 清单

使用前请完成以下硬件相关代码：

- [ ] `embedded_project/src/lcd.c`: 实现 `lcd_hw_reset()` 中的 GPIO 控制
- [ ] `embedded_project/src/lcd.c`: 实现 `lcd_set_backlight()` 中的 PWM 控制
- [ ] `embedded_project/src/ui.c`: 实现 `touchpad_read()` 中的触摸读取
- [ ] `embedded_project/src/main.rs`: 添加系统时钟、FSMC 初始化代码
- [ ] `embedded_project/memory.x`: 根据你的 STM32 型号修改内存布局
- [ ] 添加 LVGL 源码到 `embedded_project/vendor/lvgl` 目录（如使用）

## 📝 注意事项

1. **LVGL 版本**: 本骨架基于 LVGL v8.x，如使用其他版本需调整配置
2. **内存优化**: LVGL 较耗内存，建议 STM32F103ZE 或更大 Flash/RAM 的型号
3. **性能关键**: `disp_flush()` 是刷屏性能关键，建议使用 DMA 优化
4. **中断安全**: Rust 状态使用 `Mutex<RefCell>` 保证中断安全访问
5. **AI 集成**: `state.rs` 中预留了 AI 逻辑位置，可根据需要扩展

## 📚 参考文档

- [LVGL 官方文档](https://docs.lvgl.io/)
- [Rust Embedded 开发指南](https://docs.rust-embedded.org/)
- [probe-rs 调试工具](https://probe.rs/)
- [STM32 FSMC LCD 驱动](https://www.st.com/)

## 🤝 贡献

本骨架旨在提供一个可复用、可扩展的嵌入式 UI 开发平台。欢迎根据实际项目需求进行调整和优化。
