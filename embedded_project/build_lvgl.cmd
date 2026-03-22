@echo off
setlocal enabledelayedexpansion

echo ============================================
echo   LVGL v9 Compiler
echo ============================================
echo.

set SRC_DIR=%~dp0
set VENDOR_DIR=%SRC_DIR%vendor
set OUTPUT_DIR=%SRC_DIR%sim_output
set GCC=D:\msys64\mingw64\bin\gcc.exe
set AR=D:\msys64\mingw64\bin\ar.exe

if not exist "%OUTPUT_DIR%" mkdir "%OUTPUT_DIR%"

set INCLUDES=-I%VENDOR_DIR% -I%VENDOR_DIR%\lvgl -I%VENDOR_DIR%\lvgl\src -I%VENDOR_DIR%\lvgl_demos -I%SRC_DIR%src
set CFLAGS=-O2 -DLV_CONF_INCLUDE_SIMPLE

echo Compiling LVGL core...
for %%f in (
    "%VENDOR_DIR%\lvgl\src\lv_init.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_obj.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_disp.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_indev.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_event.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_group.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_obj_style.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_obj_pos.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_obj_scroll.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_anim.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_area.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_color.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_gc.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_ll.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_log.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_math.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_mem.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_printf.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_style.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_task.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_txt.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_utils.c"
    "%VENDOR_DIR%\lvgl\src\tick\lv_tick.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_rect.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_label.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_line.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_img.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_arc.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_triangle.c"
    "%VENDOR_DIR%\lvgl\src\font\lv_font.c"
    "%VENDOR_DIR%\lvgl\src\font\lv_font_fmt_txt.c"
    "%VENDOR_DIR%\lvgl\src\layouts\lv_layout.c"
    "%VENDOR_DIR%\lvgl\src\layouts\flex\lv_flex.c"
    "%VENDOR_DIR%\lvgl\src\layouts\grid\lv_grid.c"
    "%VENDOR_DIR%\lvgl\src\themes\lv_theme.c"
    "%VENDOR_DIR%\lvgl\src\themes\default\lv_theme_default.c"
    "%VENDOR_DIR%\lvgl\src\themes\simple\lv_theme_simple.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_btn.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_label.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_bar.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_img.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_cont.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_switch.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_checkbox.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_slider.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_arc.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_table.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_win.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_msgbox.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_textarea.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_canvas.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_calendar.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_chart.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_keyboard.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_line.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_list.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_menu.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_meter.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_roller.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_spinbox.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_spinner.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_tabview.c"
    "%VENDOR_DIR%\lvgl\src\widgets\lv_tileview.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
    if errorlevel 1 (
        echo Failed: %%f
        exit /b 1
    )
)

echo.
echo Compiling Demos...
for %%f in (
    "%VENDOR_DIR%\lvgl_demos\lv_demos.c"
    "%VENDOR_DIR%\lvgl_demos\widgets\lv_demo_widgets.c"
    "%VENDOR_DIR%\lvgl_demos\widgets\lv_demo_widgets_analytics.c"
    "%VENDOR_DIR%\lvgl_demos\widgets\lv_demo_widgets_components.c"
    "%VENDOR_DIR%\lvgl_demos\widgets\lv_demo_widgets_profile.c"
    "%VENDOR_DIR%\lvgl_demos\widgets\lv_demo_widgets_shop.c"
    "%VENDOR_DIR%\lvgl_demos\widgets\assets\img_lvgl_logo.c"
    "%VENDOR_DIR%\lvgl_demos\widgets\assets\img_demo_widgets_avatar.c"
    "%VENDOR_DIR%\lvgl_demos\widgets\assets\img_demo_widgets_needle.c"
    "%VENDOR_DIR%\lvgl_demos\widgets\assets\img_clothes.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
    if errorlevel 1 (
        echo Failed: %%f
        exit /b 1
    )
)

echo.
echo Creating static library...
%AR% rcs "%OUTPUT_DIR%\liblvgl.a" "%OUTPUT_DIR%\*.o"

echo.
echo ============================================
echo   Build Complete!
echo ============================================
echo.

echo Compiling test program...
%GCC% -c %CFLAGS% %INCLUDES% "%SRC_DIR%test_lvgl.c" -o "%OUTPUT_DIR%\test_lvgl.o"
if errorlevel 1 (
    echo Failed to compile test
    exit /b 1
)

echo Linking...
%GCC% "%OUTPUT_DIR%\test_lvgl.o" "%OUTPUT_DIR%\liblvgl.a" -o "%OUTPUT_DIR%\test_lvgl.exe"
if errorlevel 1 (
    echo Failed to link
    exit /b 1
)

echo.
echo Running test...
echo.
"%OUTPUT_DIR%\test_lvgl.exe"
