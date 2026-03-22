@echo off
chcp 65001 >nul
echo ========================================
echo   串口终端脚本
echo ========================================
echo.

:: 修改 COM3 为实际的串口号
set COM_PORT=COM3
set BAUD_RATE=115200

echo 正在打开串口 %COM_PORT% (波特率：%BAUD_RATE%)...
echo.

:: 检查 PuTTY 是否已安装
where putty.exe >nul 2>&1
if %errorlevel% equ 0 (
    start putty.exe -serial %COM_PORT% -sercfg %BAUD_RATE%,8,n,1,N
) else (
    echo PuTTY 未找到，请安装或修改脚本使用其他串口工具
    echo 可选工具:
    echo   - PuTTY: https://www.putty.org/
    echo   - Tera Term: https://ttssh2.osdn.jp/
    echo   - MobaXterm: https://mobaxterm.mobatek.net/
)
