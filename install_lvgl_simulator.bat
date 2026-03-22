@echo off
chcp 65001 >nul
echo ========================================
echo   LVGL Rust 模拟器环境安装脚本
echo   (Windows + SDL2 + embedded-graphics)
echo ========================================
echo.

:: 检查 Rust 安装
echo [1/6] 检查 Rust 安装状态...
rustc --version >nul 2>&1
if %errorlevel% neq 0 (
    echo Rust 未安装！请先运行 install_tools.bat
    pause
    exit /b 1
)
echo Rust 已安装
echo.

:: 安装 SDL2 相关依赖
echo [2/6] 安装 SDL2 Rust 绑定...
cargo install sdl2
if %errorlevel% neq 0 (
    echo 注意：sdl2 是可选工具包，主要依赖在下一步
)
echo.

:: 添加 SDL2 系统依赖说明
echo [3/6] 配置 SDL2 系统依赖...
echo.
echo 在 Windows 上使用 LVGL 模拟器需要 SDL2 库：
echo.
echo 方法 1: 使用 vcpkg (推荐)
echo   1. 安装 vcpkg:
echo      git clone https://github.com/Microsoft/vcpkg.git
echo      cd vcpkg
echo      bootstrap-vcpkg.bat
echo      vcpkg integrate install
echo      vcpkg install sdl2:x64-windows
echo.
echo 方法 2: 手动下载 SDL2
echo   1. 访问 https://github.com/libsdl-org/SDL/releases
echo   2. 下载 SDL2-devel-*.zip (MSVC 版本)
echo   3. 解压并将 SDL2.dll 复制到项目目录或系统 PATH
echo.
echo 方法 3: 使用 chocolatey
echo   choco install sdl2
echo.
pause
echo.

:: 安装 LVGL Rust 绑定
echo [4/6] 安装 LVGL Rust 绑定...
echo 这将在 Cargo.toml 中添加 lvgl 依赖
echo.

:: 检查是否在项目目录
if not exist "Cargo.toml" (
    echo 错误：当前目录不是 Rust 项目目录
    echo 请先创建项目或切换到项目目录
    pause
    exit /b 1
)

:: 添加 lvgl 依赖
cargo add lvgl@0.13.0 2>nul
if %errorlevel% neq 0 (
    echo 尝试手动添加依赖到 Cargo.toml
)

:: 添加其他依赖
cargo add embedded-graphics@0.8.1 2>nul
cargo add sdl2@0.37.0 2>nul
cargo add lvgl-drivers@0.1.0 2>nul
echo.

:: 安装 cargo-make (可选，用于构建自动化)
echo [5/6] 安装 cargo-make (构建自动化工具)...
cargo install cargo-make
if %errorlevel% neq 0 (
    echo cargo-make 可能已安装或安装失败
)
echo.

:: 验证安装
echo [6/6] 验证安装...
echo.
echo Rust 版本:
rustc --version
echo.
echo Cargo 版本:
cargo --version
echo.
echo 已安装的 Cargo 工具:
cargo --list | findstr "make watch embed flash"
echo.

echo ========================================
echo   安装完成！
echo ========================================
echo.
echo 下一步操作:
echo 1. 安装 SDL2 系统库 (见上方说明)
echo 2. 配置 lv_conf.h (LVGL 配置文件)
echo 3. 设置环境变量 DEP_LV_CONFIG_PATH
echo 4. 运行示例：cargo run --example demo
echo.
echo 参考文档:
echo - https://github.com/lvgl/lv_binding_rust
echo - https://docs.lvgl.io/
echo.
pause
