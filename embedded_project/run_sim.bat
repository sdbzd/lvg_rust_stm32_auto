@echo off
REM STM32 LVGL Rust 模拟器 - Windows 编译脚本

echo ===========================================
echo   STM32 LVGL Rust 模拟器编译脚本
echo ===========================================
echo.

REM 检查 Rust 是否安装
rustc --version >nul 2>&1
if errorlevel 1 (
    echo [错误] 未检测到 Rust，请先安装 Rust: https://rustup.rs/
    pause
    exit /b 1
)

echo [信息] 检测到 Rust 环境
rustc --version
echo.

REM 创建模拟测试输出目录
if not exist "sim_output" mkdir sim_output

echo ===========================================
echo   编译选项:
echo   1. Rust 纯模拟测试 (无需 LVGL/SDL2)
echo   2. C/LVGL 完整模拟 (需要 LVGL+SDL2)
echo   3. 仅编译嵌入式固件
echo ===========================================
echo.
set /p choice="请选择 (1-3): "

if "%choice%"=="1" goto :rust_sim
if "%choice%"=="2" goto :c_sim
if "%choice%"=="3" goto :firmware
goto :invalid

:rust_sim
echo.
echo ===========================================
echo   编译 Rust 模拟器...
echo ===========================================
echo.

REM 编译 Rust 模拟器
rustc sim/rust_sim.rs -o sim_output/rust_sim.exe 2>&1
if errorlevel 1 (
    echo [错误] Rust 编译失败
    pause
    exit /b 1
)

echo [成功] 模拟器已编译到 sim_output/rust_sim.exe
echo.
echo 运行模拟器...
sim_output\rust_sim.exe
goto :end

:c_sim
echo.
echo ===========================================
echo   编译 C/LVGL 模拟器...
echo ===========================================
echo.

REM 检查 LVGL 是否存在
if not exist "vendor\lvgl\lvgl.h" (
    echo [警告] 未检测到 LVGL 源码
    echo 请下载 LVGL 到 vendor\lvgl\目录
    echo 或选择选项 1 进行纯 Rust 模拟测试
    pause
    exit /b 1
)

REM 检查 SDL2 是否安装
where gcc >nul 2>&1
if errorlevel 1 (
    echo [错误] 未检测到 GCC，请安装 MSYS2 或 MinGW
    pause
    exit /b 1
)

echo [信息] 编译中...
echo.

REM 编译命令（需要根据实际路径调整）
gcc -o sim_output/lv_sim.exe ^
    sim/main.c ^
    sim/lcd_sim.c ^
    src/lcd.c ^
    src/lcd_dma.c ^
    src/ui.c ^
    src/c_glue.c ^
    src/lvgl_port.c ^
    vendor/lvgl/lvgl.a ^
    -lSDL2 ^
    -Isrc ^
    -Isim ^
    -Ivendor ^
    -O2 2>&1

if errorlevel 1 (
    echo [错误] C 编译失败
    pause
    exit /b 1
)

echo [成功] 模拟器已编译到 sim_output/lv_sim.exe
echo.
echo 运行模拟器...
sim_output\lv_sim.exe
goto :end

:firmware
echo.
echo ===========================================
echo   编译嵌入式固件...
echo ===========================================
echo.

cargo build --release 2>&1
if errorlevel 1 (
    echo [错误] 固件编译失败
    pause
    exit /b 1
)

echo [成功] 固件已编译到 target/thumbv7m-none-eabi/release/
goto :end

:invalid
echo [错误] 无效选择
goto :end

:end
echo.
pause
