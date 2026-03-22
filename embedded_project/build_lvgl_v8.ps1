# LVGL v8 编译脚本 (PowerShell)

$ErrorActionPreference = "Stop"
$SRC_DIR = Split-Path -Parent $MyInvocation.MyCommand.Path
$VENDOR_DIR = Join-Path $SRC_DIR "vendor\lvgl_v8"
$DEMO_DIR = Join-Path $SRC_DIR "vendor\lvgl_demos_v8"
$OUTPUT_DIR = Join-Path $SRC_DIR "sim_output"
$GCC = "D:\msys64\mingw64\bin\gcc.exe"
$AR = "D:\msys64\mingw64\bin\ar.exe"

if (!(Test-Path $OUTPUT_DIR)) {
    New-Item -ItemType Directory -Path $OUTPUT_DIR | Out-Null
}

Write-Host "============================================"
Write-Host "  LVGL v8.3 Compiler"
Write-Host "============================================"
Write-Host ""

$INCLUDES = @("-I$SRC_DIR\src", "-I$VENDOR_DIR", "-I$DEMO_DIR")
$CFLAGS = @("-O2", "-DLV_CONF_INCLUDE_SIMPLE", "-Wno-unused-variable")

# LVGL v8 源文件
$LVGL_SOURCES = @(
    # Core
    "src/lv_obj.c",
    "src/lv_obj_tree.c",
    "src/lv_obj_pos.c",
    "src/lv_obj_scroll.c",
    "src/lv_obj_style.c",
    "src/lv_obj_style_gen.c",
    "src/lv_group.c",
    "src/lv_indev.c",
    "src/lv_refr.c",
    "src/lv_disp.c",
    "src/lv_theme.c",
    "src/lv_timer.c",
    "src/lv_fs.c",
    "src/lv_task_handler.c",
    
    # Draw
    "src/draw/lv_draw.c",
    "src/draw/lv_draw_rect.c",
    "src/draw/lv_draw_label.c",
    "src/draw/lv_draw_line.c",
    "src/draw/lv_draw_img.c",
    "src/draw/lv_draw_arc.c",
    "src/draw/lv_draw_mask.c",
    "src/draw/lv_draw_transform.c",
    "src/draw/sw/lv_draw_sw.c",
    "src/draw/sw/lv_draw_sw_rect.c",
    "src/draw/sw/lv_draw_sw_letter.c",
    "src/draw/sw/lv_draw_sw_line.c",
    "src/draw/sw/lv_draw_sw_img.c",
    "src/draw/sw/lv_draw_sw_arc.c",
    "src/draw/sw/lv_draw_sw_triangle.c",
    "src/draw/sw/lv_draw_sw_mask.c",
    "src/draw/sw/lv_draw_sw_blend.c",
    
    # Font
    "src/font/lv_font.c",
    "src/font/lv_font_fmt_txt.c",
    "src/font/lv_font_loader.c",
    
    # Misc
    "src/misc/lv_anim.c",
    "src/misc/lv_area.c",
    "src/misc/lv_color.c",
    "src/misc/lv_gc.c",
    "src/misc/lv_ll.c",
    "src/misc/lv_log.c",
    "src/misc/lv_math.c",
    "src/misc/lv_mem.c",
    "src/misc/lv_printf.c",
    "src/misc/lv_style.c",
    "src/misc/lv_txt.c",
    "src/misc/lv_utils.c",
    "src/misc/lv_bidi.c",
    "src/misc/lv_txt_ap.c",
    
    # Widgets
    "src/widgets/lv_arc.c",
    "src/widgets/lv_bar.c",
    "src/widgets/lv_btn.c",
    "src/widgets/lv_btnmatrix.c",
    "src/widgets/lv_calendar.c",
    "src/widgets/lv_canvas.c",
    "src/widgets/lv_chart.c",
    "src/widgets/lv_checkbox.c",
    "src/widgets/lv_dropdown.c",
    "src/widgets/lv_img.c",
    "src/widgets/lv_keyboard.c",
    "src/widgets/lv_label.c",
    "src/widgets/lv_led.c",
    "src/widgets/lv_line.c",
    "src/widgets/lv_list.c",
    "src/widgets/lv_menu.c",
    "src/widgets/lv_msgbox.c",
    "src/widgets/lv_roller.c",
    "src/widgets/lv_slider.c",
    "src/widgets/lv_spinbox.c",
    "src/widgets/lv_spinner.c",
    "src/widgets/lv_switch.c",
    "src/widgets/lv_table.c",
    "src/widgets/lv_tabview.c",
    "src/widgets/lv_textarea.c",
    "src/widgets/lv_tileview.c",
    "src/widgets/lv_win.c"
)

# Extra 目录（layouts, themes）
$EXTRA_SOURCES = @(
    "src/extra/layouts/flex/lv_flex.c",
    "src/extra/layouts/grid/lv_grid.c",
    "src/extra/themes/default/lv_theme_default.c",
    "src/extra/themes/basic/lv_theme_basic.c",
    "src/extra/themes/mono/lv_theme_mono.c"
)

# Demos
$DEMO_SOURCES = @(
    "lv_demos.c",
    "widgets/lv_demo_widgets.c",
    "widgets/lv_demo_widgets_analytics.c",
    "widgets/lv_demo_widgets_profile.c",
    "widgets/lv_demo_widgets_shop.c",
    "widgets/assets/lv_demo_widgets_avatar.c",
    "widgets/assets/lv_demo_widgets_needle.c",
    "widgets/assets/lv_demo_widgets_img_clothes.c",
    "widgets/assets/lv_demo_widgets_img_lvgl_logo.c"
)

Write-Host "Compiling LVGL v8 core..."
foreach ($src in $LVGL_SOURCES) {
    $srcFile = Join-Path $VENDOR_DIR $src
    $fname = [System.IO.Path]::GetFileNameWithoutExtension($src)
    Write-Host "  $fname"
    & $GCC @CFLAGS @INCLUDES $srcFile -o "$OUTPUT_DIR\$fname.o" 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Warning: $src may have issues" -ForegroundColor Yellow
    }
}

Write-Host ""
Write-Host "Compiling Extra sources..."
foreach ($src in $EXTRA_SOURCES) {
    $srcFile = Join-Path $VENDOR_DIR $src
    $fname = [System.IO.Path]::GetFileNameWithoutExtension($src)
    Write-Host "  $fname"
    & $GCC @CFLAGS @INCLUDES $srcFile -o "$OUTPUT_DIR\$fname.o" 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Warning: $src may have issues" -ForegroundColor Yellow
    }
}

Write-Host ""
Write-Host "Compiling Demos..."
foreach ($src in $DEMO_SOURCES) {
    $srcFile = Join-Path $DEMO_DIR $src
    $fname = [System.IO.Path]::GetFileNameWithoutExtension($src)
    Write-Host "  $fname"
    & $GCC @CFLAGS @INCLUDES $srcFile -o "$OUTPUT_DIR\$fname.o" 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Warning: $src may have issues" -ForegroundColor Yellow
    }
}

Write-Host ""
Write-Host "Creating static library..."
$OBJ_FILES = Get-ChildItem $OUTPUT_DIR -Filter "*.o" | Select-Object -ExpandProperty FullName
& $AR rcs "$OUTPUT_DIR\liblvgl_v8.a" $OBJ_FILES

Write-Host ""
Write-Host "============================================"
Write-Host "  Build Complete!"
Write-Host "============================================"
Write-Host ""
Write-Host "Library: $OUTPUT_DIR\liblvgl_v8.a"
Write-Host ""

# 编译测试程序
Write-Host "Compiling test program..."
& $GCC @CFLAGS @INCLUDES "$SRC_DIR\test_lvgl_v8.c" -o "$OUTPUT_DIR\test_lvgl_v8.o" 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Host "Failed to compile test" -ForegroundColor Red
    exit 1
}

Write-Host "Linking..."
& $GCC "$OUTPUT_DIR\test_lvgl_v8.o" "$OUTPUT_DIR\liblvgl_v8.a" -o "$OUTPUT_DIR\test_lvgl_v8.exe" 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Host "Failed to link" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "Running test..."
Write-Host ""
& "$OUTPUT_DIR\test_lvgl_v8.exe"
