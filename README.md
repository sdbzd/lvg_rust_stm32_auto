# STM32 + Rust + LVGL 项目模板

这是一个用于 Windows 平台的 STM32 Rust 开发模板，支持 LVGL 图形库。

## 📦 环境要求

### 必需软件

1. **Rust** - [安装指南](https://rustup.rs/)
2. **probe-rs-tools** - 烧录调试工具
3. **ST-Link 驱动** - [下载](https://www.st.com/en/development-tools/stsw-link009.html)

### 可选软件

- **VS Code** - 推荐编辑器
- **PuTTY** - 串口终端
- **Git** - 版本控制

## 🚀 快速开始

### 1. 安装工具

运行自动化安装脚本：

```batch
install_tools.bat
```

或手动安装：

```bash
# 添加 STM32 目标
rustup target add thumbv7m-none-eabi

# 安装工具
cargo install probe-rs-tools
cargo install cargo-watch
```

### 2. 配置芯片型号

根据实际使用的芯片修改以下文件：

- `memory.x` - 内存布局
- `.cargo/config.toml` - 芯片型号
- `openocd/target.cfg` - OpenOCD 配置

### 3. 编译项目

```bash
# Debug 编译
cargo build

# Release 编译
cargo build --release
```

### 4. 烧录程序

```bash
# 使用脚本
scripts\flash.bat

# 或直接使用 probe-rs
probe-rs run --chip STM32F103ZE target/thumbv7m-none-eabi/release/stm32_lvgl_project
```

### 5. 调试

```bash
# 使用脚本
scripts\debug.bat

# 或使用 VS Code F5 调试
```

## 📁 项目结构

```
.
├── .cargo/
│   └── config.toml      # Cargo 配置
├── .vscode/
│   ├── launch.json      # 调试配置
│   └── tasks.json       # 构建任务
├── openocd/
│   ├── interface.cfg    # 调试器配置
│   └── target.cfg       # 目标芯片配置
├── scripts/
│   ├── flash.bat        # 烧录脚本
│   ├── debug.bat        # 调试脚本
│   └── serial.bat       # 串口脚本
├── src/
│   └── main.rs          # 主程序
├── build.rs             # 构建脚本
├── memory.x             # 内存布局
├── Cargo.toml           # 项目配置
└── README.md            # 说明文档
```

## 🔧 VS Code 配置

### 推荐扩展

- **rust-analyzer** - Rust 语言支持
- **Cortex-Debug** - ARM Cortex-M 调试
- **CodeLLDB** - LLDB 调试

### 快捷键

- `F5` - 启动调试
- `Ctrl+Shift+B` - 运行构建任务
- `Ctrl+Shift+P` → `Tasks: Run Task` - 运行任务

## 🎨 LVGL 集成

要启用 LVGL 支持：

1. 在 `Cargo.toml` 中取消注释 LVGL 依赖
2. 添加 C 桥接层
3. 配置显示驱动和输入驱动

## ⚡ 自动监听

使用 cargo-watch 实现代码变化自动编译：

```bash
cargo watch -x build
```

## 🔍 常见问题

### 烧录失败

1. 检查 ST-Link 连接
2. 确认芯片型号正确
3. 检查驱动是否安装

### 编译错误

1. 确认已添加 `thumbv7m-none-eabi` 目标
2. 检查 `memory.x` 配置
3. 清理后重新编译：`cargo clean && cargo build`

### 调试连接失败

1. 确保调试器已连接
2. 检查 GDB 服务器端口
3. 重启 probe-rs 服务

## 📚 参考资源

- [probe-rs 文档](https://probe.rs/)
- [Rust Embedded 书籍](https://docs.rust-embedded.org/book/)
- [LVGL 文档](https://docs.lvgl.io/)
- [cortex-m-rt 文档](https://docs.rs/cortex-m-rt/)

## 📝 License

MIT License
