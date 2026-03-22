//! LVGL 简单模拟器示例
//! 使用 embedded-graphics 和 SDL2 显示 LVGL 界面

use embedded_graphics::{
    pixelcolor::Rgb888,
    prelude::*,
    primitives::{Circle, PrimitiveStyle, Rectangle, StrokeStyle},
    text::{Text, TextStyle},
};
use lvgl::{self, Widget};
use sdl2::{event::Event, keyboard::Keycode, pixels::Color};

use std::time::{Duration, Instant};

const DISPLAY_WIDTH: i32 = 800;
const DISPLAY_HEIGHT: i32 = 600;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔════════════════════════════════════════╗");
    println!("║   LVGL Rust 模拟器 (Windows + SDL2)   ║");
    println!("╚════════════════════════════════════════╝");
    println!();
    println!("显示尺寸：{}x{}", DISPLAY_WIDTH, DISPLAY_HEIGHT);
    println!("按 Q 或 ESC 退出");
    println!();

    // 初始化 LVGL
    let disp_draw_buf = lvgl::disp_draw_buf_t::default();
    let _lvgl = lvgl::Lvgl::new::<Rgb888>(
        DISPLAY_WIDTH as u32,
        DISPLAY_HEIGHT as u32,
        disp_draw_buf,
    )?;

    // 创建屏幕和 UI 元素
    let mut screen = lvgl::Container::screen();
    
    // 标题标签
    let mut title = lvgl::Label::new(&mut screen)?;
    title.set_text("欢迎使用 LVGL Rust 模拟器!");
    title.align(&screen, lvgl::Align::TopMid, 0, 20);

    // 状态标签
    let mut status = lvgl::Label::new(&mut screen)?;
    status.set_text("状态：运行中");
    status.align(&screen, lvgl::Align::BottomLeft, 10, -10);

    // 创建按钮
    let mut btn = lvgl::Btn::new(&mut screen)?;
    btn.set_size(200, 60);
    btn.align(&screen, lvgl::Align::Center, 0, 0);
    
    let mut btn_label = lvgl::Label::new(&mut btn)?;
    btn_label.set_text("点击测试");
    btn_label.center(&btn);

    // 按钮回调
    let click_count = std::rc::Rc::new(std::cell::RefCell::new(0));
    let click_count_clone = click_count.clone();
    
    btn.add_event_cb(move |_e| {
        let mut count = click_count_clone.borrow_mut();
        *count += 1;
        println!("按钮被点击了 {} 次", *count);
    }, lvgl::EVENT_CLICKED)?;

    // 初始化 SDL2
    let sdl_context = sdl2::init()?;
    let video_subsys = sdl_context.video()?;
    
    let window = video_subsys
        .window("LVGL Simulator - STM32 Rust Project", DISPLAY_WIDTH as u32, DISPLAY_HEIGHT as u32)
        .position_centered()
        .build()?;

    let mut canvas = window.into_canvas();
    let mut event_pump = sdl_context.event_pump()?;

    println!("模拟器启动成功!");
    println!("按任意键继续...");

    let mut last_refresh = Instant::now();
    let mut running = true;
    let mut frame_count = 0u32;
    let mut fps_timer = Instant::now();

    while running {
        // 处理事件
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => {
                    running = false;
                }
                Event::KeyDown { keycode: Some(key), .. } => {
                    if key == Keycode::Escape || key == Keycode::Q {
                        running = false;
                    }
                }
                Event::MouseButtonDown { x, y, .. } => {
                    println!("鼠标点击：({}, {})", x, y);
                }
                _ => {}
            }
        }

        // 限制刷新率
        if last_refresh.elapsed() >= Duration::from_millis(16) {
            // 更新 LVGL
            _lvgl.tick_inc(16);
            _lvgl.task_handler();

            // 渲染
            canvas.set_draw_color(Color::RGB(30, 30, 40));
            canvas.clear();

            // 绘制背景装饰
            let bg_rect = Rectangle::new(Point::new(50, 50), Size::new(700, 500));
            bg_rect
                .into_styled(PrimitiveStyle::with_fill(Rgb888::new(40, 40, 60)))
                .draw(&mut canvas)?;

            // 绘制标题区域
            let title_rect = Rectangle::new(Point::new(100, 80), Size::new(600, 80));
            title_rect
                .into_styled(PrimitiveStyle::with_fill(Rgb888::new(60, 60, 100)))
                .draw(&mut canvas)?;

            // 绘制按钮区域
            let btn_rect = Rectangle::new(Point::new(300, 270), Size::new(200, 60));
            btn_rect
                .into_styled(PrimitiveStyle::with_fill(Rgb888::new(80, 120, 80)))
                .draw(&mut canvas)?;

            // 绘制装饰圆
            let circle = Circle::new(Point::new(400, 120), 30);
            circle
                .into_styled(PrimitiveStyle::with_fill(Rgb888::new(200, 150, 50)))
                .draw(&mut canvas)?;

            // 绘制 FPS
            frame_count += 1;
            if fps_timer.elapsed() >= Duration::from_secs(1) {
                println!("FPS: {}", frame_count);
                frame_count = 0;
                fps_timer = Instant::now();
            }

            canvas.present();
            last_refresh = Instant::now();
        }

        std::thread::sleep(Duration::from_millis(1));
    }

    println!();
    println!("模拟器已退出");
    Ok(())
}
