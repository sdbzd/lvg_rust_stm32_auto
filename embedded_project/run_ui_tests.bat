@echo off
chcp 65001 >nul
echo ============================================
echo   STM32 LVGL Rust UI 测试启动器
echo ============================================
echo.

echo [1/3] 启动 LVGL v8 模拟器...
echo.
cd /d "%~dp0..\lvgl_simulator"
cargo run --release

echo.
echo [2/3] 启动 Rust 控制台模拟器...
echo.
cd /d "%~dp0"
if exist "sim_output\rust_sim.exe" (
    echo 运行 rust_sim.exe...
    sim_output\rust_sim.exe
) else (
    echo rust_sim.exe 不存在，正在编译...
    rustc --edition 2021 sim/rust_sim.rs -o sim_output/rust_sim.exe
    if errorlevel 1 (
        echo 编译失败！
        pause
        exit /b 1
    )
    echo 运行 rust_sim.exe...
    sim_output\rust_sim.exe
)

echo.
echo [3/3] 运行 LVGL 业务逻辑测试...
echo.
cd /d "%~dp0"
cargo test --lib 2>&1 | findstr /V "Select-Object"

echo.
echo ============================================
echo   测试完成！
echo ============================================
pause
