@echo off
REM ============================================
REM SDL Demo 构建和运行脚本
REM ============================================
REM 依赖：需要安装 SDL2 库
REM Windows: vcpkg install sdl2  或 下载 SDL2.dll 放到 PATH
REM Linux: apt install libsdl2-dev
REM macOS: brew install sdl2

echo ╔══════════════════════════════════════════════════════╗
echo ║     LVGL + Rust SDL Demo Builder                     ║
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

REM 构建 SDL Demo
echo [信息] 正在构建 SDL Demo...
echo [信息] 命令：cargo run --bin sdl_demo --features sdl-demo --release
echo.

cargo run --bin sdl_demo --features sdl-demo --release

if errorlevel 1 (
    echo.
    echo ╔══════════════════════════════════════════════════════╗
    echo ║     构建/运行失败                                    ║
    echo ╚══════════════════════════════════════════════════════╝
    echo.
    echo 可能的原因：
    echo 1. SDL2 库未安装
    echo    - Windows: vcpkg install sdl2
    echo    - 或下载 SDL2.dll: https://github.com/libsdl-org/SDL/releases
    echo.
    echo 2. 环境变量 PATH 未包含 SDL2.dll
    echo.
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
