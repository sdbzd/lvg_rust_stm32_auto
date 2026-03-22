@echo off
setlocal enabledelayedexpansion

echo ============================================
echo   LVGL v9 Compiler - Minimal Build
echo ============================================
echo.

set SRC_DIR=%~dp0
set VENDOR_DIR=%SRC_DIR%vendor
set OUTPUT_DIR=%SRC_DIR%sim_output
set GCC=D:\msys64\mingw64\bin\gcc.exe
set AR=D:\msys64\mingw64\bin\ar.exe

if not exist "%OUTPUT_DIR%" mkdir "%OUTPUT_DIR%"

set INCLUDES=-I%VENDOR_DIR% -I%VENDOR_DIR%\lvgl -I%VENDOR_DIR%\lvgl\src -I%VENDOR_DIR%\lvgl_demos -I%SRC_DIR%src
set CFLAGS=-O2 -DLV_CONF_INCLUDE_SIMPLE -Wno-unused-variable -Wno-implicit-function-declaration

echo Compiling LVGL core...

REM LVGL init
%GCC% -c %CFLAGS% %INCLUDES% "%VENDOR_DIR%\lvgl\src\lv_init.c" -o "%OUTPUT_DIR%\lv_init.o"

REM LVGL core
for %%f in (
    "%VENDOR_DIR%\lvgl\src\core\lv_obj.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_obj_tree.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_obj_pos.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_obj_scroll.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_obj_style.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_obj_draw.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_obj_event.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_group.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_indev.c"
    "%VENDOR_DIR%\lvgl\src\core\lv_refr.c"
    "%VENDOR_DIR%\lvgl\src\display\lv_display.c"
    "%VENDOR_DIR%\lvgl\src\tick\lv_tick.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL misc
for %%f in (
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
    "%VENDOR_DIR%\lvgl\src\misc\lv_timer.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_txt.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_utils.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_bidi.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_rbg_color.c"
    "%VENDOR_DIR%\lvgl\src\misc\lv_event.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL draw
for %%f in (
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_rect.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_label.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_line.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_img.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_arc.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_triangle.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_vector.c"
    "%VENDOR_DIR%\lvgl\src\draw\lv_draw_mask.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_rect.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_letter.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_line.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_img.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_arc.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_triangle.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_mask.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_fill.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_border.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_box_shadow.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_transform.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_grad.c"
    "%VENDOR_DIR%\lvgl\src\draw\sw\lv_draw_sw_pattern.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL font
for %%f in (
    "%VENDOR_DIR%\lvgl\src\font\lv_font.c"
    "%VENDOR_DIR%\lvgl\src\font\lv_font_fmt_txt.c"
    "%VENDOR_DIR%\lvgl\src\font\lv_font_loader.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL layouts
for %%f in (
    "%VENDOR_DIR%\lvgl\src\layouts\lv_layout.c"
    "%VENDOR_DIR%\lvgl\src\layouts\flex\lv_flex.c"
    "%VENDOR_DIR%\lvgl\src\layouts\grid\lv_grid.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL themes
for %%f in (
    "%VENDOR_DIR%\lvgl\src\themes\lv_theme.c"
    "%VENDOR_DIR%\lvgl\src\themes\default\lv_theme_default.c"
    "%VENDOR_DIR%\lvgl\src\themes\simple\lv_theme_simple.c"
    "%VENDOR_DIR%\lvgl\src\themes\mono\lv_theme_mono.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
)

REM LVGL widgets
for %%f in (
    "%VENDOR_DIR%\lvgl\src\widgets\arc\lv_arc.c"
    "%VENDOR_DIR%\lvgl\src\widgets\bar\lv_bar.c"
    "%VENDOR_DIR%\lvgl\src\widgets\button\lv_button.c"
    "%VENDOR_DIR%\lvgl\src\widgets\buttonmatrix\lv_buttonmatrix.c"
    "%VENDOR_DIR%\lvgl\src\widgets\calendar\lv_calendar.c"
    "%VENDOR_DIR%\lvgl\src\widgets\canvas\lv_canvas.c"
    "%VENDOR_DIR%\lvgl\src\widgets\chart\lv_chart.c"
    "%VENDOR_DIR%\lvgl\src\widgets\checkbox\lv_checkbox.c"
    "%VENDOR_DIR%\lvgl\src\widgets\dropdown\lv_dropdown.c"
    "%VENDOR_DIR%\lvgl\src\widgets\image\lv_image.c"
    "%VENDOR_DIR%\lvgl\src\widgets\keyboard\lv_keyboard.c"
    "%VENDOR_DIR%\lvgl\src\widgets\label\lv_label.c"
    "%VENDOR_DIR%\lvgl\src\widgets\led\lv_led.c"
    "%VENDOR_DIR%\lvgl\src\widgets\line\lv_line.c"
    "%VENDOR_DIR%\lvgl\src\widgets\list\lv_list.c"
    "%VENDOR_DIR%\lvgl\src\widgets\menu\lv_menu.c"
    "%VENDOR_DIR%\lvgl\src\widgets\msgbox\lv_msgbox.c"
    "%VENDOR_DIR%\lvgl\src\widgets\roller\lv_roller.c"
    "%VENDOR_DIR%\lvgl\src\widgets\scale\lv_scale.c"
    "%VENDOR_DIR%\lvgl\src\widgets\slider\lv_slider.c"
    "%VENDOR_DIR%\lvgl\src\widgets\span\lv_span.c"
    "%VENDOR_DIR%\lvgl\src\widgets\spinbox\lv_spinbox.c"
    "%VENDOR_DIR%\lvgl\src\widgets\spinner\lv_spinner.c"
    "%VENDOR_DIR%\lvgl\src\widgets\switch\lv_switch.c"
    "%VENDOR_DIR%\lvgl\src\widgets\table\lv_table.c"
    "%VENDOR_DIR%\lvgl\src\widgets\tabview\lv_tabview.c"
    "%VENDOR_DIR%\lvgl\src\widgets\textarea\lv_textarea.c"
    "%VENDOR_DIR%\lvgl\src\widgets\tileview\lv_tileview.c"
    "%VENDOR_DIR%\lvgl\src\widgets\win\lv_win.c"
) do (
    set "fname=%%~nf"
    echo   !fname!
    %GCC% -c %CFLAGS% %INCLUDES% "%%f" -o "%OUTPUT_DIR%\!fname!.o"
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
