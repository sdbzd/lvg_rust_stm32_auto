@echo off
chcp 65001 >nul
setlocal enabledelayedexpansion

echo ============================================
echo   LVGL v8 Widgets Demo 编译器
echo ============================================
echo.

set SRC_DIR=%~dp0
set VENDOR_DIR=%SRC_DIR%vendor\lvgl_v8
set DEMO_DIR=%SRC_DIR%vendor\lvgl_demos_v8
set SIM_DIR=%SRC_DIR%sim
set OUTPUT_DIR=%SRC_DIR%sim_output
set GCC=D:\msys64\mingw64\bin\gcc.exe

if not exist "%OUTPUT_DIR%" mkdir "%OUTPUT_DIR%"

set INCLUDES=-I%SRC_DIR%src -I%VENDOR_DIR% -I%DEMO_DIR% -I%SIM_DIR%
set CFLAGS=-O2 -DLV_CONF_INCLUDE_SIMPLE -Wno-unused-variable

echo Compiling LVGL v8 sources...
echo.

REM 编译 LVGL v8 核心文件
for %%f in (
    "%VENDOR_DIR%\src\core\lv_obj.c"
    "%VENDOR_DIR%\src\core\lv_obj_tree.c"
    "%VENDOR_DIR%\src\core\lv_obj_pos.c"
    "%VENDOR_DIR%\src\core\lv_obj_scroll.c"
    "%VENDOR_DIR%\src\core\lv_obj_style.c"
    "%VENDOR_DIR%\src\core\lv_group.c"
    "%VENDOR_DIR%\src\core\lv_indev.c"
    "%VENDOR_DIR%\src\core\lv_refr.c"
    "%VENDOR_DIR%\src\core\lv_disp.c"
    "%VENDOR_DIR%\src\core\lv_theme.c"
    "%VENDOR_DIR%\src\core\lv_timer.c"
    "%VENDOR_DIR%\src\core\lv_task_handler.c"
    "%VENDOR_DIR%\src\draw\lv_draw.c"
    "%VENDOR_DIR%\src\draw\lv_draw_rect.c"
    "%VENDOR_DIR%\src\draw\lv_draw_label.c"
    "%VENDOR_DIR%\src\draw\lv_draw_line.c"
    "%VENDOR_DIR%\src\draw\lv_draw_img.c"
    "%VENDOR_DIR%\src\draw\lv_draw_arc.c"
    "%VENDOR_DIR%\src\draw\lv_draw_mask.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_rect.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_letter.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_line.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_img.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_arc.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_triangle.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_mask.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_blend.c"
    "%VENDOR_DIR%\src\font\lv_font.c"
    "%VENDOR_DIR%\src\font\lv_font_fmt_txt.c"
    "%VENDOR_DIR%\src\misc\lv_anim.c"
    "%VENDOR_DIR%\src\misc\lv_area.c"
    "%VENDOR_DIR%\src\misc\lv_color.c"
    "%VENDOR_DIR%\src\misc\lv_gc.c"
    "%VENDOR_DIR%\src\misc\lv_ll.c"
    "%VENDOR_DIR%\src\misc\lv_log.c"
    "%VENDOR_DIR%\src\misc\lv_math.c"
    "%VENDOR_DIR%\src\misc\lv_mem.c"
    "%VENDOR_DIR%\src\misc\lv_printf.c"
    "%VENDOR_DIR%\src\misc\lv_style.c"
    "%VENDOR_DIR%\src\misc\lv_txt.c"
    "%VENDOR_DIR%\src\misc\lv_utils.c"
    "%VENDOR_DIR%\src\misc\lv_bidi.c"
    "%VENDOR_DIR%\src\widgets\lv_arc.c"
    "%VENDOR_DIR%\src\widgets\lv_bar.c"
    "%VENDOR_DIR%\src\widgets\lv_btn.c"
    "%VENDOR_DIR%\src\widgets\lv_btnmatrix.c"
    "%VENDOR_DIR%\src\widgets\lv_calendar.c"
    "%VENDOR_DIR%\src\widgets\lv_canvas.c"
    "%VENDOR_DIR%\src\widgets\lv_chart.c"
    "%VENDOR_DIR%\src\widgets\lv_checkbox.c"
    "%VENDOR_DIR%\src\widgets\lv_dropdown.c"
    "%VENDOR_DIR%\src\widgets\lv_img.c"
    "%VENDOR_DIR%\src\widgets\lv_keyboard.c"
    "%VENDOR_DIR%\src\widgets\lv_label.c"
    "%VENDOR_DIR%\src\widgets\lv_led.c"
    "%VENDOR_DIR%\src\widgets\lv_line.c"
    "%VENDOR_DIR%\src\widgets\lv_list.c"
    "%VENDOR_DIR%\src\widgets\lv_menu.c"
    "%VENDOR_DIR%\src\widgets\lv_msgbox.c"
    "%VENDOR_DIR%\src\widgets\lv_roller.c"
    "%VENDOR_DIR%\src\widgets\lv_slider.c"
    "%VENDOR_DIR%\src\widgets\lv_spinbox.c"
    "%VENDOR_DIR%\src\widgets\lv_spinner.c"
    "%VENDOR_DIR%\src\widgets\lv_switch.c"
    "%VENDOR_DIR%\src\widgets\lv_table.c"
    "%VENDOR_DIR%\src\widgets\lv_tabview.c"
    "%VENDOR_DIR%\src\widgets\lv_textarea.c"
    "%VENDOR_DIR%\src\widgets\lv_tileview.c"
    "%VENDOR_DIR%\src\widgets\lv_win.c"
    "%VENDOR_DIR%\src\extra\layouts\flex\lv_flex.c"
    "%VENDOR_DIR%\src\extra\layouts\grid\lv_grid.c"
    "%VENDOR_DIR%\src\extra\themes\default\lv_theme_default.c"
    "%VENDOR_DIR%\src\extra\themes\basic\lv_theme_basic.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

echo.
echo Compiling LVGL Demos...
echo.

for %%f in (
    "%DEMO_DIR%\lv_demos.c"
    "%DEMO_DIR%\widgets\lv_demo_widgets.c"
    "%DEMO_DIR%\widgets\assets\img_clothes.c"
    "%DEMO_DIR%\widgets\assets\img_lvgl_logo.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

echo.
echo Compiling Simulator...
echo.

%GCC% -c %CFLAGS% %INCLUDES% "%SIM_DIR%\lcd_sim.c" -o "%OUTPUT_DIR%\lcd_sim.o"
%GCC% -c %CFLAGS% %INCLUDES% "%SIM_DIR%\main_lvgl_demo.c" -o "%OUTPUT_DIR%\main_lvgl_demo.o"
%GCC% -c %CFLAGS% %INCLUDES% "%SRC_DIR%src\lv_demo_ebike.c" -o "%OUTPUT_DIR%\lv_demo_ebike.o"

echo.
echo Linking...
echo.

%GCC% "%OUTPUT_DIR%\*.o" -o "%OUTPUT_DIR%\lvgl_demo.exe" -lSDL2 -mwindows

if %errorlevel% equ 0 (
    echo.
    echo ============================================
    echo   Build Success!
    echo ============================================
    echo.
    echo Running LVGL Widgets Demo...
    "%OUTPUT_DIR%\lvgl_demo.exe"
) else (
    echo Linking failed!
    pause
)
