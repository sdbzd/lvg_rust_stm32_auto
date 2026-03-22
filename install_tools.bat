@echo off
chcp 65001 >nul
echo ========================================
echo   Windows STM32 开发环境安装脚本
echo   (Rust + LVGL + probe-rs)
echo ========================================
echo.

:: 检查是否已安装 Rust
echo [1/5] 检查 Rust 安装状态...
rustc --version >nul 2>&1
if %errorlevel% neq 0 (
    echo Rust 未安装，正在下载安装...
    echo 请访问 https://rustup.rs/ 下载 rustup-init.exe 并运行安装
    echo 或运行以下命令：
    echo   curl --proto ^"^=https^" --tlsv1.2 -sSf https://sh.rustup.rs ^| sh
    pause
) else (
    echo Rust 已安装
    rustc --version
)
echo.

:: 添加 STM32 目标支持
echo [2/5] 添加 STM32 编译目标 (thumbv7m-none-eabi)...
rustup target add thumbv7m-none-eabi
if %errorlevel% neq 0 (
    echo 警告：添加目标失败，请检查网络连接
) else (
    echo 目标添加成功
)
echo.

:: 安装 probe-rs-tools
echo [3/5] 安装 probe-rs-tools (烧录调试工具)...
cargo install probe-rs-tools
if %errorlevel% neq 0 (
    echo 警告：probe-rs-tools 可能已安装或安装失败
) else (
    echo probe-rs-tools 安装成功
)
echo.

:: 安装 cargo-watch
echo [4/5] 安装 cargo-watch (自动监听工具)...
cargo install cargo-watch
if %errorlevel% neq 0 (
    echo 警告：cargo-watch 可能已安装或安装失败
) else (
    echo cargo-watch 安装成功
)
echo.

:: 检查 ST-Link 驱动
echo [5/5] 检查 ST-Link 驱动...
echo 请确保已安装 ST-Link 驱动程序
echo 下载地址：https://www.st.com/en/development-tools/stsw-link009.html
echo.
echo 如使用 DAPLink 或其他调试器，请确保驱动已正确安装
echo.

:: 验证安装
echo ========================================
echo   安装验证
echo ========================================
echo.
echo Rust 版本:
rustc --version
echo.
echo Cargo 版本:
cargo --version
echo.
echo probe-rs 版本:
probe-rs --version 2>nul || echo probe-rs 未找到
echo.
echo cargo-watch 版本:
cargo watch --version 2>nul || echo cargo-watch 未找到
echo.

echo ========================================
echo   其他需要手动安装的工具
echo ========================================
echo.
echo 1. Git for Windows
echo    下载地址：https://git-scm.com/download/win
echo.
echo 2. VS Code (推荐编辑器)
echo    下载地址：https://code.visualstudio.com/
echo.
echo 3. 推荐 VS Code 扩展:
echo    - rust-analyzer
echo    - Cortex-Debug
echo    - CodeLLDB
echo.
echo 4. PuTTY (串口工具，可选)
echo    下载地址：https://www.putty.org/
echo.
echo 5. ST-Link Utility 或 STM32CubeProgrammer
echo    用于芯片擦除和选项字节配置
echo.

echo ========================================
echo   安装完成！
echo ========================================
echo.
echo 下一步:
echo 1. 创建新项目目录
echo 2. 运行：cargo init --name my_stm32_project
echo 3. 配置 .cargo/config.toml
echo 4. 添加 STM32 相关依赖到 Cargo.toml
echo.
pause
