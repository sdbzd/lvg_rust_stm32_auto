@echo off
REM ============================================
REM SDL2 Simple Demo 构建和运行脚本
REM ============================================
REM 依赖：SDL2 会自动下载和编译（bundled 特性）
REM 注意：需要 CMake 3.5+ 和 Visual Studio C++ 构建工具

echo ╔══════════════════════════════════════════════════════╗
echo ║     LVGL + Rust SDL2 Simple Demo Builder             ║
echo ╚══════════════════════════════════════════════════════╝
echo.

REM 检查 Rust 是否安装
rustc --version >nul 2>&1
if errorlevel 1 (
    echo [错误] 未检测到 Rust，请先安装 Rust: https://rustup.rs/
    pause
    exit /b 1
)

echo [信息] Rust 版本：
rustc --version
echo.

REM 检查 CMake 是否安装
cmake --version >nul 2>&1
if errorlevel 1 (
    echo [警告] 未检测到 CMake，SDL2 可能无法编译
    echo 请安装 CMake: https://cmake.org/download/
    echo.
)

REM 构建 SDL Simple Demo
echo [信息] 正在构建 SDL2 Simple Demo...
echo [信息] 第一次编译可能需要几分钟（正在编译 SDL2）
echo.

REM 设置 CMake 兼容性环境变量
set CMAKE_POLICY_VERSION_MINIMUM=3.5

cargo run --bin sdl_simple_demo --features sdl-simple-demo --target x86_64-pc-windows-msvc --release

if errorlevel 1 (
    echo.
    echo ╔══════════════════════════════════════════════════════╗
    echo ║     构建/运行失败                                    ║
    echo ╚══════════════════════════════════════════════════════╝
    echo.
    echo 可能的原因：
    echo 1. CMake 版本太旧，请升级到 3.5+
    echo 2. 未安装 Visual Studio C++ 构建工具
    echo 3. 编译错误，请查看上方错误信息
    echo.
    pause
    exit /b 1
)

echo.
echo ╔══════════════════════════════════════════════════════╗
echo ║     Demo 已退出                                      ║
echo ╚══════════════════════════════════════════════════════╝
pause
