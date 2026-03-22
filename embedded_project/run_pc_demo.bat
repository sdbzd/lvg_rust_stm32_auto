@echo off
chcp 65001 >nul
echo ============================================
echo   E-Bike Demo - PC 版本启动器
echo ============================================
echo.

echo [1/2] 编译 PC Demo...
echo.
cd /d "%~dp0pc_demo"
cargo build --release --target x86_64-pc-windows-msvc

if errorlevel 1 (
    echo 编译失败！
    pause
    exit /b 1
)

echo.
echo [2/2] 启动 Demo...
echo.
target\x86_64-pc-windows-msvc\release\pc_demo.exe

pause
