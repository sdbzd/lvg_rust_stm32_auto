//! LVGL + embedded-graphics + SDL2 模拟器示例
//! 
//! 此示例展示如何在 Windows 上使用 LVGL 运行模拟器

use embedded_graphics::{
    pixelcolor::Rgb888,
    prelude::*,
    primitives::{Circle, PrimitiveStyle, Rectangle},
};
use lvgl::{
    self,
    Box,
    Btn,
    Container,
    Label,
    LvError,
    Widget,
};
use sdl2::{event::Event, keyboard::Keycode, pixels::Color};

use std::time::{Duration, Instant};

/// 模拟器显示尺寸
const DISPLAY_WIDTH: i32 = 800;
const DISPLAY_HEIGHT: i32 = 600;

/// 模拟器刷新率 (ms)
const REFRESH_INTERVAL: u64 = 16; // ~60 FPS

fn main() -> Result<(), LvError> {
    println!("LVGL Rust Simulator 启动中...");
    println!("显示尺寸：{}x{}", DISPLAY_WIDTH, DISPLAY_HEIGHT);

    // 初始化 LVGL
    let disp_buf = lvgl::disp_draw_buf_t::default();
    let _lvgl = lvgl::Lvgl::new::<Rgb888>(
        DISPLAY_WIDTH as u32,
        DISPLAY_HEIGHT as u32,
        disp_buf,
    )?;

    // 创建主容器
    let mut screen = Container::screen();
    
    // 创建标签
    let mut label = Label::new(&mut screen)?;
    label.set_text("Hello LVGL + Rust!\nWindows 模拟器");
    label.align(&screen, lvgl::Align::Center, 0, -30);

    // 创建按钮
    let mut btn = Btn::new(&mut screen)?;
    btn.set_size(150, 50);
    btn.align(&screen, lvgl::Align::Center, 0, 30);
    
    let mut btn_label = Label::new(&mut btn)?;
    btn_label.set_text("点击我");
    btn_label.center(&btn);

    // 按钮事件回调
    btn.add_event_cb(|_e| {
        println!("按钮被点击!");
    }, lvgl::EVENT_CLICKED);

    println!("UI 创建完成");
    println!("按 Q 或 ESC 退出模拟器");

    // 主循环
    let mut last_refresh = Instant::now();
    let sdl_context = sdl2::init()?;
    let video_subsys = sdl_context.video()?;
    
    let window = video_subsys
        .window("LVGL Simulator", DISPLAY_WIDTH as u32, DISPLAY_HEIGHT as u32)
        .position_centered()
        .opengl()
        .build()?;

    let mut canvas = window.into_canvas();
    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.clear();
    canvas.present();

    let mut event_pump = sdl_context.event_pump()?;
    let mut running = true;

    while running {
        // 处理 SDL 事件
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown { keycode: Some(Keycode::Escape), .. }
                | Event::KeyDown { keycode: Some(Keycode::Q), .. } => {
                    running = false;
                }
                _ => {}
            }
        }

        // 限制刷新率
        if last_refresh.elapsed() >= Duration::from_millis(REFRESH_INTERVAL) {
            // 更新 LVGL
            _lvgl.tick_inc(REFRESH_INTERVAL as u32);
            _lvgl.task_handler();
            
            // 渲染到 SDL2 画布
            canvas.set_draw_color(Color::RGB(20, 20, 20));
            canvas.clear();
            
            // 绘制背景
            let bg = Rectangle::new(
                Point::new(100, 100),
                Size::new(600, 400),
            );
            bg.into_styled(PrimitiveStyle::with_fill(Rgb888::new(50, 50, 100)))
                .draw(&mut canvas)?;

            // 绘制装饰圆
            let circle = Circle::new(Point::new(400, 300), 50);
            circle
                .into_styled(PrimitiveStyle::with_fill(Rgb888::new(200, 100, 100)))
                .draw(&mut canvas)?;

            canvas.present();
            last_refresh = Instant::now();
        }

        std::thread::sleep(Duration::from_millis(1));
    }

    println!("模拟器退出");
    Ok(())
}
