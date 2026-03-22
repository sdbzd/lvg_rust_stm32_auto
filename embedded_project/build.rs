use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    let target = env::var("TARGET").unwrap_or_default();
    let is_sdl_simple_demo = env::var("CARGO_FEATURE_SDL_SIMPLE_DEMO").is_ok();
    let is_lvgl_music = env::var("CARGO_FEATURE_LVGL_MUSIC").is_ok();

    if target.contains("thumb") {
        // 嵌入式目标
        let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
        File::create(out.join("memory.x")).unwrap()
            .write_all(include_bytes!("memory.x")).unwrap();
        println!("cargo:rustc-link-search={}", out.display());
        println!("cargo:rerun-if-changed=memory.x");

        let use_hardware = env::var("CARGO_FEATURE_USE_HARDWARE").is_ok();
        if use_hardware {
            let mut cc_build = cc::Build::new();
            cc_build
                .file("src/lcd.c").file("src/lcd_dma.c")
                .file("src/lvgl_port.c").file("src/ui.c").file("src/c_glue.c")
                .include("src").flag("-Wall").flag("-Wextra").flag("-O2")
                .flag("-ffunction-sections").flag("-fdata-sections")
                .define("STM32F103xE", None).define("LV_CONF_INCLUDE_SIMPLE", None)
                .target("thumbv7m-none-eabi");
            cc_build.compile("embedded_c");
            println!("cargo:rustc-link-lib=static=embedded_c");
        } else {
            cc::Build::new().file("src/stubs.c")
                .define("STM32F103xE", None)
                .target("thumbv7m-none-eabi")
                .compile("stubs");
            println!("cargo:warning=使用存根实现 - 无法在真实硬件上运行");
        }
    } else if is_lvgl_music {
        // LVGL Music Demo：编译完整的 LVGL v8 和 Music Demo
        compile_lvgl_v8_full();
    } else if is_sdl_simple_demo {
        // SDL2 简化版：不编译 LVGL C 代码
        // 注意：advapi32 在 .cargo/config.toml 中配置
        println!("cargo:warning=SDL2 简化版模式已启用 - 无需 LVGL C 编译");
    } else {
        // 普通 PC 目标：仅编译 LVGL v8 库
        compile_lvgl_v8();
    }
}

/// 编译 LVGL v8（普通 PC 目标）
fn compile_lvgl_v8() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let out_dir = std::path::PathBuf::from(out_dir);
    compile_lvgl_v8_impl(&out_dir);
}

/// 编译 LVGL v8 核心实现
fn compile_lvgl_v8_impl(out_dir: &std::path::Path) {
    // 检测编译器
    let target = std::env::var("TARGET").unwrap_or_default();
    let is_msvc = target.contains("msvc");

    let mut cc_build = cc::Build::new();

    // 包含路径
    cc_build
        .include("src")
        .include("vendor/lvgl_v8")
        .include("vendor/lvgl_v8/src")
        .include("vendor/lvgl_demos_v8")
        .define("LV_CONF_INCLUDE_SIMPLE", None);

    // MSVC 特定配置
    if is_msvc {
        // 使用 C++ 模式编译 C 代码以支持 C99 特性
        cc_build
            .flag("/w")           // 关闭所有警告
            .flag("/O2")          // 优化
            .flag("/TP");         // 作为 C++ 编译
    }
    
    // 添加源文件
    let src_files = vec![
        // Core
        "vendor/lvgl_v8/src/core/lv_obj.c",
        "vendor/lvgl_v8/src/core/lv_obj_tree.c",
        "vendor/lvgl_v8/src/core/lv_obj_pos.c",
        "vendor/lvgl_v8/src/core/lv_obj_scroll.c",
        "vendor/lvgl_v8/src/core/lv_obj_style.c",
        "vendor/lvgl_v8/src/core/lv_obj_style_gen.c",
        "vendor/lvgl_v8/src/core/lv_group.c",
        "vendor/lvgl_v8/src/core/lv_indev.c",
        "vendor/lvgl_v8/src/core/lv_indev_scroll.c",
        "vendor/lvgl_v8/src/core/lv_refr.c",
        "vendor/lvgl_v8/src/core/lv_disp.c",
        "vendor/lvgl_v8/src/core/lv_theme.c",
        // Draw
        "vendor/lvgl_v8/src/draw/lv_draw.c",
        "vendor/lvgl_v8/src/draw/lv_draw_rect.c",
        "vendor/lvgl_v8/src/draw/lv_draw_label.c",
        "vendor/lvgl_v8/src/draw/lv_draw_line.c",
        "vendor/lvgl_v8/src/draw/lv_draw_img.c",
        "vendor/lvgl_v8/src/draw/lv_draw_arc.c",
        "vendor/lvgl_v8/src/draw/lv_draw_mask.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_rect.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_letter.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_line.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_img.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_arc.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_blend.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_dither.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_gradient.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_layer.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_transform.c",
        "vendor/lvgl_v8/src/draw/sw/lv_draw_sw_polygon.c",
        // Font
        "vendor/lvgl_v8/src/font/lv_font.c",
        "vendor/lvgl_v8/src/font/lv_font_fmt_txt.c",
        // Misc
        "vendor/lvgl_v8/src/misc/lv_anim.c",
        "vendor/lvgl_v8/src/misc/lv_area.c",
        "vendor/lvgl_v8/src/misc/lv_color.c",
        "vendor/lvgl_v8/src/misc/lv_gc.c",
        "vendor/lvgl_v8/src/misc/lv_ll.c",
        "vendor/lvgl_v8/src/misc/lv_log.c",
        "vendor/lvgl_v8/src/misc/lv_math.c",
        "vendor/lvgl_v8/src/misc/lv_mem.c",
        "vendor/lvgl_v8/src/misc/lv_printf.c",
        "vendor/lvgl_v8/src/misc/lv_style.c",
        "vendor/lvgl_v8/src/misc/lv_txt.c",
        "vendor/lvgl_v8/src/misc/lv_utils.c",
        "vendor/lvgl_v8/src/misc/lv_bidi.c",
        // Widgets (只包含存在的文件)
        "vendor/lvgl_v8/src/widgets/lv_arc.c",
        "vendor/lvgl_v8/src/widgets/lv_bar.c",
        "vendor/lvgl_v8/src/widgets/lv_btn.c",
        "vendor/lvgl_v8/src/widgets/lv_btnmatrix.c",
        "vendor/lvgl_v8/src/widgets/lv_canvas.c",
        "vendor/lvgl_v8/src/widgets/lv_checkbox.c",
        "vendor/lvgl_v8/src/widgets/lv_dropdown.c",
        "vendor/lvgl_v8/src/widgets/lv_img.c",
        "vendor/lvgl_v8/src/widgets/lv_label.c",
        "vendor/lvgl_v8/src/widgets/lv_line.c",
        "vendor/lvgl_v8/src/widgets/lv_roller.c",
        "vendor/lvgl_v8/src/widgets/lv_slider.c",
        "vendor/lvgl_v8/src/widgets/lv_switch.c",
        "vendor/lvgl_v8/src/widgets/lv_table.c",
        "vendor/lvgl_v8/src/widgets/lv_textarea.c",
        // Extra - Layouts
        "vendor/lvgl_v8/src/extra/layouts/flex/lv_flex.c",
        "vendor/lvgl_v8/src/extra/layouts/grid/lv_grid.c",
        // Extra - Themes
        "vendor/lvgl_v8/src/extra/themes/default/lv_theme_default.c",
        "vendor/lvgl_v8/src/extra/themes/basic/lv_theme_basic.c",
        // Music Demo
        "vendor/lvgl_demos_v8/music/lv_demo_music.c",
        "vendor/lvgl_demos_v8/music/lv_demo_music_main.c",
        "vendor/lvgl_demos_v8/music/lv_demo_music_list.c",
    ];

    // Music Demo 图片资源（根据 LV_DEMO_MUSIC_LARGE 选择）
    let music_assets = vec![
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_btn_corner_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_btn_list_pause_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_btn_list_play_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_btn_loop_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_btn_next_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_btn_pause_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_btn_play_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_btn_prev_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_btn_rnd_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_corner_left_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_corner_right_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_cover_1_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_cover_2_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_cover_3_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_icon_1_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_icon_2_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_icon_3_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_icon_4_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_list_border_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_logo.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_slider_knob_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_wave_bottom_large.c",
        "vendor/lvgl_demos_v8/music/assets/img_lv_demo_music_wave_top_large.c",
    ];

    for src in src_files {
        cc_build.file(src);
    }

    // 添加 Music Demo 图片资源
    for src in music_assets {
        cc_build.file(src);
    }
    
    cc_build.compile("lvgl_v8");
    println!("cargo:rerun-if-changed=vendor/lvgl_v8");
    println!("cargo:rerun-if-changed=vendor/lvgl_demos_v8");
    println!("cargo:rerun-if-changed=src/lv_conf.h");
}

/// 编译 LVGL v8 完整版（Music Demo 目标）
fn compile_lvgl_v8_full() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let out_dir = std::path::PathBuf::from(out_dir);
    let target = std::env::var("TARGET").unwrap_or_default();

    // 对于 GNU 工具链，需要显式指定库搜索路径和库名（在编译前输出）
    if target.contains("gnu") {
        println!("cargo:rustc-link-search=native={}", out_dir.display());
        println!("cargo:rustc-link-lib=static=lvgl_v8");
        // 使用 --start-group 和 --end-group 包裹库，解决库冲突问题
        println!("cargo:rustc-link-arg=-Wl,--start-group");
        println!("cargo:rustc-link-lib=m");
        println!("cargo:rustc-link-arg=-Wl,--end-group");
    }
    
    compile_lvgl_v8_impl(&out_dir);
    
    println!("cargo:warning=LVGL Music Demo 模式已启用");
}
