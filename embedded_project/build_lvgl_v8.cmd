@echo off
setlocal enabledelayedexpansion

echo ============================================
echo   LVGL v8.3 Compiler - Minimal Build
echo ============================================
echo.

set SRC_DIR=%~dp0
set VENDOR_DIR=%SRC_DIR%vendor\lvgl_v8
set DEMO_DIR=%SRC_DIR%vendor\lvgl_demos_v8
set OUTPUT_DIR=%SRC_DIR%sim_output
set GCC=D:\msys64\mingw64\bin\gcc.exe
set AR=D:\msys64\mingw64\bin\ar.exe

if not exist "%OUTPUT_DIR%" mkdir "%OUTPUT_DIR%"

set INCLUDES=-I%SRC_DIR%src -I%VENDOR_DIR% -I%DEMO_DIR%
set CFLAGS=-O2 -DLV_CONF_INCLUDE_SIMPLE -Wno-unused-variable

echo Compiling LVGL v8 core...

REM LVGL init
%GCC% -c %CFLAGS% %INCLUDES% "%VENDOR_DIR%\lvgl.h" -o "%OUTPUT_DIR%\lvgl.o"

REM LVGL core
for %%f in (
    "%VENDOR_DIR%\src\lv_obj.c"
    "%VENDOR_DIR%\src\lv_obj_tree.c"
    "%VENDOR_DIR%\src\lv_obj_pos.c"
    "%VENDOR_DIR%\src\lv_obj_scroll.c"
    "%VENDOR_DIR%\src\lv_obj_style.c"
    "%VENDOR_DIR%\src\lv_obj_style_gen.c"
    "%VENDOR_DIR%\src\lv_group.c"
    "%VENDOR_DIR%\src\lv_indev.c"
    "%VENDOR_DIR%\src\lv_refr.c"
    "%VENDOR_DIR%\src\lv_disp.c"
    "%VENDOR_DIR%\src\lv_theme.c"
    "%VENDOR_DIR%\src\lv_timer.c"
    "%VENDOR_DIR%\src\lv_fs.c"
    "%VENDOR_DIR%\src\lv_task_handler.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL draw
for %%f in (
    "%VENDOR_DIR%\src\draw\lv_draw.c"
    "%VENDOR_DIR%\src\draw\lv_draw_rect.c"
    "%VENDOR_DIR%\src\draw\lv_draw_label.c"
    "%VENDOR_DIR%\src\draw\lv_draw_line.c"
    "%VENDOR_DIR%\src\draw\lv_draw_img.c"
    "%VENDOR_DIR%\src\draw\lv_draw_arc.c"
    "%VENDOR_DIR%\src\draw\lv_draw_mask.c"
    "%VENDOR_DIR%\src\draw\lv_draw_transform.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_rect.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_letter.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_line.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_img.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_arc.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_triangle.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_mask.c"
    "%VENDOR_DIR%\src\draw\sw\lv_draw_sw_blend.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL font
for %%f in (
    "%VENDOR_DIR%\src\font\lv_font.c"
    "%VENDOR_DIR%\src\font\lv_font_fmt_txt.c"
    "%VENDOR_DIR%\src\font\lv_font_loader.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL misc
for %%f in (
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
    "%VENDOR_DIR%\src\misc\lv_txt_ap.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL layouts
for %%f in (
    "%VENDOR_DIR%\src\extra\layouts\flex\lv_flex.c"
    "%VENDOR_DIR%\src\extra\layouts\grid\lv_grid.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL themes
for %%f in (
    "%VENDOR_DIR%\src\extra\themes\default\lv_theme_default.c"
    "%VENDOR_DIR%\src\extra\themes\basic\lv_theme_basic.c"
    "%VENDOR_DIR%\src\extra\themes\mono\lv_theme_mono.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL widgets
for %%f in (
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
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

echo.
echo Compiling LVGL Demos...
for %%f in (
    "%DEMO_DIR%\lv_demos.c"
    "%DEMO_DIR\widgets\lv_demo_widgets.c"
    "%DEMO_DIR\widgets\lv_demo_widgets_analytics.c"
    "%DEMO_DIR\widgets\lv_demo_widgets_profile.c"
    "%DEMO_DIR\widgets\lv_demo_widgets_shop.c"
    "%DEMO_DIR\widgets\assets\lv_demo_widgets_avatar.c"
    "%DEMO_DIR\widgets\assets\lv_demo_widgets_needle.c"
    "%DEMO_DIR\widgets\assets\lv_demo_widgets_img_clothes.c"
    "%DEMO_DIR\widgets\assets\lv_demo_widgets_img_lvgl_logo.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

echo.
echo Creating static library...
%AR% rcs "%OUTPUT_DIR%\liblvgl_v8.a" "%OUTPUT_DIR%\*.o"

echo.
echo ============================================
echo   Build Complete!
echo ============================================
echo.
echo Library: %OUTPUT_DIR%\liblvgl_v8.a
echo.

REM 编译测试程序
echo Compiling test program...
%GCC% -c %CFLAGS% %INCLUDES% "%SRC_DIR%test_lvgl_v8.c" -o "%OUTPUT_DIR%\test_lvgl_v8.o"
if errorlevel 1 (
    echo Failed to compile test
    exit /b 1
)

echo Linking...
%GCC% "%OUTPUT_DIR%\test_lvgl_v8.o" "%OUTPUT_DIR%\liblvgl_v8.a" -o "%OUTPUT_DIR%\test_lvgl_v8.exe"
if errorlevel 1 (
    echo Failed to link
    exit /b 1
)

echo.
echo Running test...
echo.
"%OUTPUT_DIR%\test_lvgl_v8.exe"
