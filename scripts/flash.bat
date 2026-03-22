@echo off
chcp 65001 >nul
echo ========================================
echo   STM32 烧录脚本
echo ========================================
echo.

echo [1/2] 编译项目...
cargo build --release
if %errorlevel% neq 0 (
    echo 编译失败!
    pause
    exit /b 1
)

echo.
echo [2/2] 烧录到芯片...
probe-rs run --chip STM32F103ZE target/thumbv7m-none-eabi/release/stm32_lvgl_project.exe
if %errorlevel% neq 0 (
    echo 烧录失败!请检查:
    echo   1. ST-Link/DAPLink 是否连接正确
    echo   2. 芯片型号是否正确
    echo   3. 驱动是否已安装
    pause
    exit /b 1
)

echo.
echo ========================================
echo   烧录完成!
echo ========================================
pause
