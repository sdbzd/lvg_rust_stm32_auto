# LVGL 编译脚本 (PowerShell)

$ErrorActionPreference = "Stop"
$SRC_DIR = Split-Path -Parent $MyInvocation.MyCommand.Path
$VENDOR_DIR = Join-Path $SRC_DIR "vendor"
$OUTPUT_DIR = Join-Path $SRC_DIR "sim_output"

if (!(Test-Path $OUTPUT_DIR)) {
    New-Item -ItemType Directory -Path $OUTPUT_DIR | Out-Null
}

Write-Host "============================================"
Write-Host "  LVGL v9 Compiler"
Write-Host "============================================"
Write-Host ""

# LVGL 源文件列表
$LVGL_SOURCES = @(
    "lvgl/src/lv_init.c",
    "lvgl/src/core/lv_obj.c",
    "lvgl/src/core/lv_disp.c",
    "lvgl/src/core/lv_indev.c",
    "lvgl/src/core/lv_event.c",
    "lvgl/src/core/lv_group.c",
    "lvgl/src/core/lv_obj_style.c",
    "lvgl/src/core/lv_obj_pos.c",
    "lvgl/src/core/lv_obj_scroll.c",
    "lvgl/src/misc/lv_anim.c",
    "lvgl/src/misc/lv_area.c",
    "lvgl/src/misc/lv_color.c",
    "lvgl/src/misc/lv_gc.c",
    "lvgl/src/misc/lv_ll.c",
    "lvgl/src/misc/lv_log.c",
    "lvgl/src/misc/lv_math.c",
    "lvgl/src/misc/lv_mem.c",
    "lvgl/src/misc/lv_printf.c",
    "lvgl/src/misc/lv_style.c",
    "lvgl/src/misc/lv_task.c",
    "lvgl/src/misc/lv_txt.c",
    "lvgl/src/misc/lv_utils.c",
    "lvgl/src/tick/lv_tick.c",
    "lvgl/src/draw/lv_draw.c",
    "lvgl/src/draw/lv_draw_rect.c",
    "lvgl/src/draw/lv_draw_label.c",
    "lvgl/src/draw/lv_draw_line.c",
    "lvgl/src/draw/lv_draw_img.c",
    "lvgl/src/draw/lv_draw_arc.c",
    "lvgl/src/draw/lv_draw_triangle.c",
    "lvgl/src/font/lv_font.c",
    "lvgl/src/font/lv_font_fmt_txt.c",
    "lvgl/src/layouts/lv_layout.c",
    "lvgl/src/layouts/flex/lv_flex.c",
    "lvgl/src/layouts/grid/lv_grid.c",
    "lvgl/src/themes/lv_theme.c",
    "lvgl/src/themes/default/lv_theme_default.c",
    "lvgl/src/themes/simple/lv_theme_simple.c",
    "lvgl/src/widgets/lv_btn.c",
    "lvgl/src/widgets/lv_label.c",
    "lvgl/src/widgets/lv_bar.c",
    "lvgl/src/widgets/lv_img.c",
    "lvgl/src/widgets/lv_cont.c",
    "lvgl/src/widgets/lv_switch.c",
    "lvgl/src/widgets/lv_checkbox.c",
    "lvgl/src/widgets/lv_slider.c",
    "lvgl/src/widgets/lv_arc.c",
    "lvgl/src/widgets/lv_table.c",
    "lvgl/src/widgets/lv_win.c",
    "lvgl/src/widgets/lv_msgbox.c",
    "lvgl/src/widgets/lv_textarea.c",
    "lvgl/src/widgets/lv_canvas.c",
    "lvgl/src/widgets/lv_calendar.c",
    "lvgl/src/widgets/lv_chart.c",
    "lvgl/src/widgets/lv_keyboard.c",
    "lvgl/src/widgets/lv_line.c",
    "lvgl/src/widgets/lv_list.c",
    "lvgl/src/widgets/lv_menu.c",
    "lvgl/src/widgets/lv_meter.c",
    "lvgl/src/widgets/lv_roller.c",
    "lvgl/src/widgets/lv_spinbox.c",
    "lvgl/src/widgets/lv_spinner.c",
    "lvgl/src/widgets/lv_tabview.c",
    "lvgl/src/widgets/lv_tileview.c"
)

# Demo 源文件
$DEMO_SOURCES = @(
    "lvgl_demos/lv_demos.c",
    "lvgl_demos/widgets/lv_demo_widgets.c",
    "lvgl_demos/widgets/lv_demo_widgets_analytics.c",
    "lvgl_demos/widgets/lv_demo_widgets_components.c",
    "lvgl_demos/widgets/lv_demo_widgets_profile.c",
    "lvgl_demos/widgets/lv_demo_widgets_shop.c",
    "lvgl_demos/widgets/assets/img_lvgl_logo.c",
    "lvgl_demos/widgets/assets/img_demo_widgets_avatar.c",
    "lvgl_demos/widgets/assets/img_demo_widgets_needle.c",
    "lvgl_demos/widgets/assets/img_clothes.c"
)

$INCLUDES = "-I$VENDOR_DIR -I$VENDOR_DIR\lvgl -I$VENDOR_DIR\lvgl\src -I$VENDOR_DIR\lvgl_demos -I$SRC_DIR\src"
$CFLAGS = "-O2 -DLV_CONF_INCLUDE_SIMPLE"
$CC = "gcc"

Write-Host "Compiling LVGL sources..."
foreach ($src in $LVGL_SOURCES) {
    $srcFile = Join-Path $VENDOR_DIR $src
    $srcName = Split-Path -Leaf $srcFile
    $objFile = Join-Path $OUTPUT_DIR "$([System.IO.Path]::GetFileNameWithoutExtension($srcName)).o"
    Write-Host "  $src"
    gcc -c $CFLAGS $INCLUDES $srcFile -o $objFile 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Failed: $src" -ForegroundColor Red
        exit 1
    }
}

Write-Host ""
Write-Host "Compiling Demo sources..."
foreach ($src in $DEMO_SOURCES) {
    $srcFile = Join-Path $VENDOR_DIR $src
    $srcName = Split-Path -Leaf $srcFile
    $objFile = Join-Path $OUTPUT_DIR "$([System.IO.Path]::GetFileNameWithoutExtension($srcName)).o"
    Write-Host "  $src"
    gcc -c $CFLAGS $INCLUDES $srcFile -o $objFile 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Failed: $src" -ForegroundColor Red
        exit 1
    }
}

Write-Host ""
Write-Host "Creating static library..."
$OBJ_FILES = Get-ChildItem $OUTPUT_DIR -Filter "*.o" | Select-Object -ExpandProperty FullName
ar rcs (Join-Path $OUTPUT_DIR "liblvgl.a") $OBJ_FILES

Write-Host ""
Write-Host "============================================"
Write-Host "  Build Complete!"
Write-Host "============================================"
Write-Host ""
Write-Host "Library: $OUTPUT_DIR\liblvgl.a"
Write-Host ""

# 编译测试程序
Write-Host "Compiling test program..."
gcc -c $CFLAGS $INCLUDES "$SRC_DIR\test_lvgl.c" -o (Join-Path $OUTPUT_DIR "test_lvgl.o")
if ($LASTEXITCODE -ne 0) {
    Write-Host "Failed to compile test program" -ForegroundColor Red
    exit 1
}

Write-Host "Linking..."
gcc (Join-Path $OUTPUT_DIR "test_lvgl.o") (Join-Path $OUTPUT_DIR "liblvgl.a") -o (Join-Path $OUTPUT_DIR "test_lvgl.exe")
if ($LASTEXITCODE -ne 0) {
    Write-Host "Failed to link" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "Running test..."
Write-Host ""
& (Join-Path $OUTPUT_DIR "test_lvgl.exe")
