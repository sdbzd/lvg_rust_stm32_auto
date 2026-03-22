//! E-Bike Demo PC Simulator
//!
//! 运行：cargo run --release

use minifb::{Key, Window, WindowOptions, MouseButton, MouseMode};
use std::time::Instant;

/* ============================================
 * 显示配置
 * ============================================ */
const DISPLAY_WIDTH: usize = 800;
const DISPLAY_HEIGHT: usize = 600;

/* ============================================
 * RGB565 颜色转换
 * ============================================ */
fn rgb565(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32 & 0xF8) << 8) | ((g as u32 & 0xFC) << 3) | (b as u32 >> 3)
}

/* ============================================
 * 帧缓冲区
 * ============================================ */
struct FrameBuffer {
    data: Vec<u32>,
    width: usize,
    height: usize,
}

impl FrameBuffer {
    fn new(width: usize, height: usize) -> Self {
        FrameBuffer {
            data: vec![0; width * height],
            width,
            height,
        }
    }

    fn clear(&mut self, color: u32) {
        for pixel in &mut self.data {
            *pixel = color;
        }
    }

    fn fill_rect(&mut self, x: i32, y: i32, w: u32, h: u32, color: u32) {
        for dy in 0..h {
            for dx in 0..w {
                let px = (x + dx as i32) as usize;
                let py = (y + dy as i32) as usize;
                if px < self.width && py < self.height {
                    self.data[py * self.width + px] = color;
                }
            }
        }
    }

    fn draw_text(&mut self, text: &str, x: i32, y: i32, color: u32) {
        let char_width = 8;
        let char_height = 14;
        for (i, _c) in text.chars().enumerate() {
            let cx = x + (i as i32 * char_width);
            self.fill_rect(cx, y, (char_width - 1) as u32, char_height as u32, color);
        }
    }
}

/* ============================================
 * 鼠标状态
 * ============================================ */
struct MouseState {
    x: i32,
    y: i32,
    pressed: bool,
}

/* ============================================
 * E-Bike Demo 状态
 * ============================================ */
struct EbikeState {
    battery: i32,
    speed: i32,
    distance: f32,
    tab: usize,
}

impl EbikeState {
    fn new() -> Self {
        EbikeState {
            battery: 75,
            speed: 0,
            distance: 1234.5,
            tab: 0,
        }
    }
}

/* ============================================
 * 模拟器主结构
 * ============================================ */
struct PcDemo {
    window: Window,
    framebuffer: FrameBuffer,
    mouse: MouseState,
    state: EbikeState,
    fps_timer: Instant,
    current_fps: u32,
    frame_count: u32,
}

impl PcDemo {
    fn new() -> Result<Self, String> {
        let window = Window::new(
            "E-Bike Demo - LVGL v8 on PC",
            DISPLAY_WIDTH,
            DISPLAY_HEIGHT,
            WindowOptions::default(),
        ).map_err(|e| format!("无法创建窗口：{}", e))?;

        Ok(PcDemo {
            window,
            framebuffer: FrameBuffer::new(DISPLAY_WIDTH, DISPLAY_HEIGHT),
            mouse: MouseState { x: 0, y: 0, pressed: false },
            state: EbikeState::new(),
            fps_timer: Instant::now(),
            current_fps: 0,
            frame_count: 0,
        })
    }

    fn handle_input(&mut self) {
        if self.window.is_key_down(Key::Escape) || self.window.is_key_down(Key::Q) {
            std::process::exit(0);
        }

        if self.window.is_key_down(Key::Key1) { self.state.tab = 0; }
        if self.window.is_key_down(Key::Key2) { self.state.tab = 1; }
        if self.window.is_key_down(Key::Key3) { self.state.tab = 2; }

        if let Some((mx, my)) = self.window.get_mouse_pos(MouseMode::Clamp) {
            self.mouse.x = mx as i32;
            self.mouse.y = my as i32;
            self.mouse.pressed = self.window.get_mouse_down(MouseButton::Left);
            
            // 简单的滑块交互
            if self.mouse.pressed && self.state.tab == 0 {
                if self.mouse.y > 80 && self.mouse.y < 120 && self.mouse.x > 400 && self.mouse.x < 700 {
                    self.state.battery = ((self.mouse.x - 400) * 100 / 300).clamp(0, 100);
                }
                if self.mouse.y > 200 && self.mouse.y < 240 && self.mouse.x > 400 && self.mouse.x < 700 {
                    self.state.speed = ((self.mouse.x - 400) * 60 / 300).clamp(0, 60);
                }
            }
        }
    }

    fn render(&mut self) {
        // 清屏（深色背景）
        self.framebuffer.clear(rgb565(26, 26, 46));

        // 绘制标题栏
        self.framebuffer.fill_rect(0, 0, DISPLAY_WIDTH as u32, 50, rgb565(22, 33, 62));
        self.framebuffer.draw_text("E-Bike Demo - LVGL v8", 20, 15, rgb565(255, 255, 255));

        // 绘制标签页
        let tabs = ["Profile", "Analytics", "Shop"];
        let tab_width = DISPLAY_WIDTH / 3;
        for (i, tab) in tabs.iter().enumerate() {
            let color = if i == self.state.tab { rgb565(0, 150, 255) } else { rgb565(22, 33, 62) };
            self.framebuffer.fill_rect((i * tab_width) as i32, 50, tab_width as u32, 40, color);
            self.framebuffer.draw_text(tab, (i * tab_width + 20) as i32, 60, rgb565(255, 255, 255));
        }

        // 绘制内容区域
        self.framebuffer.fill_rect(20, 100, (DISPLAY_WIDTH - 40) as u32, (DISPLAY_HEIGHT - 120) as u32, rgb565(15, 52, 96));

        // 根据标签页绘制不同内容
        match self.state.tab {
            0 => self.render_profile(),
            1 => self.render_analytics(),
            2 => self.render_shop(),
            _ => {}
        }

        // 绘制 FPS
        self.frame_count += 1;
        if self.fps_timer.elapsed().as_secs() >= 1 {
            self.current_fps = self.frame_count;
            self.frame_count = 0;
            self.fps_timer = Instant::now();
        }
        let fps_text = format!("FPS: {}", self.current_fps);
        self.framebuffer.draw_text(&fps_text, DISPLAY_WIDTH as i32 - 80, 15, rgb565(0, 255, 0));

        // 绘制鼠标位置
        let mouse_text = format!("Mouse: ({}, {})", self.mouse.x, self.mouse.y);
        self.framebuffer.draw_text(&mouse_text, 20, 560, rgb565(200, 200, 200));

        // 更新窗口
        self.window.update_with_buffer(&self.framebuffer.data, DISPLAY_WIDTH, DISPLAY_HEIGHT)
            .expect("无法更新窗口");
    }

    fn render_profile(&mut self) {
        // 电池卡片
        self.framebuffer.fill_rect(40, 120, 720, 100, rgb565(30, 30, 50));
        self.framebuffer.fill_rect(40, 120, 5, 100, rgb565(0, 150, 255)); // 左侧蓝色条
        self.framebuffer.draw_text("Battery", 60, 135, rgb565(200, 200, 200));
        
        let battery_text = format!("{}%", self.state.battery);
        let color = if self.state.battery > 50 { rgb565(0, 255, 0) } else if self.state.battery > 20 { rgb565(255, 255, 0) } else { rgb565(255, 0, 0) };
        self.framebuffer.draw_text(&battery_text, 60, 165, color);
        
        // 电池滑块背景
        self.framebuffer.fill_rect(400, 145, 300, 25, rgb565(20, 20, 40));
        // 电池滑块前景
        let bar_width = ((self.state.battery * 300) / 100) as u32;
        self.framebuffer.fill_rect(400, 145, bar_width, 25, color);
        // 滑块边框
        self.framebuffer.fill_rect(400, 145, 300, 3, rgb565(100, 100, 150));

        // 速度卡片
        self.framebuffer.fill_rect(40, 240, 720, 100, rgb565(30, 30, 50));
        self.framebuffer.fill_rect(40, 240, 5, 100, rgb565(255, 100, 100)); // 左侧红色条
        self.framebuffer.draw_text("Speed", 60, 255, rgb565(200, 200, 200));
        
        let speed_text = format!("{} km/h", self.state.speed);
        self.framebuffer.draw_text(&speed_text, 60, 285, rgb565(255, 100, 100));
        
        // 速度滑块背景
        self.framebuffer.fill_rect(400, 265, 300, 25, rgb565(20, 20, 40));
        // 速度滑块前景
        let speed_bar_width = ((self.state.speed * 300) / 60) as u32;
        self.framebuffer.fill_rect(400, 265, speed_bar_width, 25, rgb565(255, 100, 100));
        // 滑块边框
        self.framebuffer.fill_rect(400, 265, 300, 3, rgb565(100, 100, 150));

        // 里程卡片
        self.framebuffer.fill_rect(40, 360, 720, 80, rgb565(30, 30, 50));
        self.framebuffer.fill_rect(40, 360, 5, 80, rgb565(0, 255, 100)); // 左侧绿色条
        self.framebuffer.draw_text("Total Distance", 60, 375, rgb565(150, 150, 150));
        
        let distance_text = format!("{:.1} km", self.state.distance);
        self.framebuffer.draw_text(&distance_text, 60, 405, rgb565(0, 255, 100));
    }

    fn render_analytics(&mut self) {
        // 图表卡片
        self.framebuffer.fill_rect(40, 120, 720, 220, rgb565(30, 30, 50));
        self.framebuffer.fill_rect(40, 120, 5, 220, rgb565(0, 255, 100));
        self.framebuffer.draw_text("Speed History", 60, 135, rgb565(200, 200, 200));
        
        // 图表背景网格
        for i in 0..5 {
            let y = 170 + (i * 35) as i32;
            self.framebuffer.fill_rect(60, y, 700, 1, rgb565(50, 50, 80));
        }
        
        // 折线图
        let mut prev_x = 60;
        let mut prev_y = 305;
        for i in 0..20 {
            let x = 80 + (i * 33) as i32;
            let y = 305 - ((i * 11) % 120) as i32;
            // 绘制点
            self.framebuffer.fill_rect(x, y, 5, 5, rgb565(0, 255, 100));
            // 绘制连线
            if i > 0 {
                self.framebuffer.fill_rect(prev_x, (prev_y + y) / 2, (x - prev_x) as u32, 2, rgb565(0, 255, 100));
            }
            prev_x = x;
            prev_y = y;
        }
        
        // 统计卡片
        self.framebuffer.fill_rect(40, 360, 220, 100, rgb565(30, 30, 50));
        self.framebuffer.fill_rect(40, 360, 5, 100, rgb565(0, 200, 255));
        self.framebuffer.draw_text("Avg Speed", 60, 375, rgb565(150, 150, 150));
        self.framebuffer.draw_text("25 km/h", 60, 410, rgb565(0, 255, 0));
        
        self.framebuffer.fill_rect(280, 360, 220, 100, rgb565(30, 30, 50));
        self.framebuffer.fill_rect(280, 360, 5, 100, rgb565(255, 100, 100));
        self.framebuffer.draw_text("Max Speed", 300, 375, rgb565(150, 150, 150));
        self.framebuffer.draw_text("45 km/h", 300, 410, rgb565(255, 100, 100));
        
        self.framebuffer.fill_rect(520, 360, 220, 100, rgb565(30, 30, 50));
        self.framebuffer.fill_rect(520, 360, 5, 100, rgb565(255, 200, 0));
        self.framebuffer.draw_text("Ride Time", 540, 375, rgb565(150, 150, 150));
        self.framebuffer.draw_text("2.5 hours", 540, 410, rgb565(255, 200, 0));
    }

    fn render_shop(&mut self) {
        let items = [
            ("E-Bike Battery 48V", "$299", rgb565(0, 150, 255)),
            ("Fast Charger 2A", "$49", rgb565(0, 255, 0)),
            ("Tire Set 20 inch", "$79", rgb565(255, 200, 0)),
            ("Brake Pads", "$29", rgb565(255, 100, 100)),
            ("LED Headlight", "$39", rgb565(150, 150, 255)),
        ];

        for (i, (name, price, color)) in items.iter().enumerate() {
            let y = 140 + (i * 70) as i32;
            // 商品卡片背景
            self.framebuffer.fill_rect(40, y, 720, 60, rgb565(30, 30, 50));
            self.framebuffer.fill_rect(40, y, 5, 60, *color);
            // 商品名称
            self.framebuffer.draw_text(name, 60, y + 15, rgb565(255, 255, 255));
            // 商品价格
            self.framebuffer.draw_text(price, 650, y + 15, rgb565(0, 255, 0));
            // 购买按钮
            self.framebuffer.fill_rect(550, y + 10, 80, 35, *color);
            self.framebuffer.draw_text("Buy", 570, y + 18, rgb565(0, 0, 0));
        }
    }

    fn run(&mut self) {
        println!("╔══════════════════════════════════════════════════════╗");
        println!("║     E-Bike Demo - LVGL v8 on PC                      ║");
        println!("╚══════════════════════════════════════════════════════╝");
        println!();
        println!("显示尺寸：{}x{}", DISPLAY_WIDTH, DISPLAY_HEIGHT);
        println!("按键：1/2/3 切换标签页，Q/ESC 退出");
        println!("鼠标：拖动滑块调节数值");
        println!();

        while self.window.is_open() {
            self.handle_input();
            self.render();
            std::thread::sleep(std::time::Duration::from_millis(16));
        }

        println!();
        println!("Demo 已退出");
    }
}

fn main() {
    let mut demo = PcDemo::new().expect("无法创建 Demo");
    demo.run();
}
