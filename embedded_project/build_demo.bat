@echo off
REM ============================================
REM LVGL Widgets Demo 模拟器编译脚本
REM ============================================

echo ============================================
echo   LVGL Widgets Demo 编译器
echo ============================================
echo.

REM 设置路径
set SIM_DIR=%~dp0sim
set SRC_DIR=%~dp0src
set VENDOR_DIR=%~dp0vendor
set OUTPUT_DIR=%~dp0sim_output

REM 创建输出目录
if not exist "%OUTPUT_DIR%" mkdir "%OUTPUT_DIR%"

REM 检查 SDL2
echo 检查 SDL2...
where sdl2-config >nul 2>&1
if %errorlevel% equ 0 (
    echo SDL2 found via sdl2-config
    for /f "delims=" %%i in ('sdl2-config --cflags') do set SDL_CFLAGS=%%i
    for /f "delims=" %%i in ('sdl2-config --libs') do set SDL_LIBS=%%i
) else (
    REM Windows 默认路径
    set SDL_CFLAGS=-I"C:\msys64\mingw64\include\SDL2"
    set SDL_LIBS=-lSDL2 -LC:\msys64\mingw64\lib
)

echo.
echo 编译 LVGL Widgets Demo...
echo.

REM 编译命令
gcc -o "%OUTPUT_DIR%\lv_demo.exe" ^
    "%SIM_DIR%\main.c" ^
    "%SIM_DIR%\lcd_sim.c" ^
    %SDL_CFLAGS% ^
    %SDL_LIBS% ^
    -I"%SIM_DIR%" ^
    -I"%SRC_DIR%" ^
    -I"%VENDOR_DIR%" ^
    -I"%VENDOR_DIR%\lvgl" ^
    -I"%VENDOR_DIR%\lvgl\src" ^
    -I"%VENDOR_DIR%\lvgl_demos" ^
    -DLV_CONF_INCLUDE_SIMPLE ^
    -O2 ^
    -mwindows ^
    -lstdc++

if %errorlevel% equ 0 (
    echo.
    echo ============================================
    echo   编译成功！
    echo ============================================
    echo.
    echo 运行模拟器...
    "%OUTPUT_DIR%\lv_demo.exe"
) else (
    echo.
    echo ============================================
    echo   编译失败！
    echo ============================================
    echo.
    echo 请检查:
    echo 1. 是否安装了 GCC 编译器
    echo 2. 是否安装了 SDL2 库
    echo 3. LVGL 源文件是否完整
    pause
)
