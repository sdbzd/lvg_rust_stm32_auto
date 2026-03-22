@echo off
chcp 65001 >nul
echo ========================================
echo   STM32 调试脚本
echo ========================================
echo.

echo 启动 probe-rs 调试器...
echo 按 Ctrl+C 退出调试
echo.

probe-rs debug --chip STM32F103ZE
