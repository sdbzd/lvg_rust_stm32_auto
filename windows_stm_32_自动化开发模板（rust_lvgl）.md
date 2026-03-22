# 🧩 Windows STM32 自动化开发模板（Rust + LVGL）

## 🎯 目标
构建一个在 Windows 下可实现以下能力的工程模板：

- 一键编译（Rust）
- 一键烧录（ST-Link）
- 一键调试（GDB / probe-rs）
- 自动监听代码变化并重新部署
- 支持 LVGL UI

---

## 🏗️ 项目结构

```
project-root/
├── .vscode/
│   ├── launch.json
│   └── tasks.json
├── memory.x
├── build.rs
├── Cargo.toml
├── src/
│   └── main.rs
├── scripts/
│   ├── flash.bat
│   ├── debug.bat
│   └── serial.bat
└── openocd/
    ├── interface.cfg
    └── target.cfg
```

---

## ⚙️ 环境准备

### 1. Rust

```bash
rustup target add thumbv7m-none-eabi
```

### 2. 工具安装

```bash
cargo install probe-rs-tools
cargo install cargo-watch
```

---

## 📦 Cargo.toml

```toml
[package]
name = "stm32_app"
version = "0.1.0"
edition = "2021"

[dependencies]
cortex-m = "0.7"
cortex-m-rt = "0.7"
panic-halt = "0.2"

# 可选：LVGL绑定
# lvgl = "*"
```

---

## 🧠 main.rs

```rust
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;

#[entry]
fn main() -> ! {
    loop {}
}
```

---

## 🔥 自动烧录脚本

### scripts/flash.bat

```bat
@echo off

echo Building...
cargo build --release

echo Flashing...
probe-rs run --chip STM32F103ZE target/thumbv7m-none-eabi/release/stm32_app

pause
```

---

## 🐞 调试脚本

### scripts/debug.bat

```bat
probe-rs debug --chip STM32F103ZE
```

---

## 📟 串口脚本

### scripts/serial.bat

```bat
start putty.exe -serial COM3 -sercfg 115200,8,n,1,N
```

---

## ⚡ 自动监听构建

```bash
cargo watch -x "run"
```

---

## 🧩 VS Code 配置

### .vscode/launch.json

```json
{
  "configurations": [
    {
      "name": "Debug STM32",
      "type": "cortex-debug",
      "request": "launch",
      "servertype": "external",
      "executable": "target/thumbv7m-none-eabi/debug/stm32_app",
      "device": "STM32F103ZE",
      "gdbTarget": "localhost:3333"
    }
  ]
}
```

---

## 🧱 OpenOCD（可选）

### interface.cfg

```
source [find interface/stlink.cfg]
```

### target.cfg

```
source [find target/stm32f1x.cfg]
```

---

## 🚀 一键工作流

### 方式1：手动

```bash
scripts/flash.bat
```

### 方式2：自动

```bash
cargo watch -s "scripts/flash.bat"
```

---

## 🎨 LVGL 集成建议

- 使用 C 作为中间层
- Rust 仅负责逻辑控制
- UI 使用 LVGL Designer
- 通过 FFI 调用

---

## 📌 扩展方向

- 加入日志系统（RTT / 串口）
- OTA 升级支持
- 多板卡配置
- UI 自动生成

---

## ✅ 最终效果

- 保存代码 → 自动编译 + 烧录
- 按 F5 → 进入调试
- 自动串口输出
- UI 实时验证

---

## 💡 使用方式（给 AI / 团队）

```
你是一个嵌入式工程助手。

目标：
在 STM32 + Rust + LVGL 项目中，实现自动化开发流程。

要求：
1. 使用 probe-rs 进行烧录和调试
2. 使用 cargo 管理构建
3. 提供 Windows 脚本自动化
4. 保持 UI 与逻辑解耦
5. 所有功能可一键执行

输出：
- 可运行代码
- 清晰目录结构
- 最小侵入设计
```

---

🚀 到这里，你已经拥有一个完整的自动化开发模板。

