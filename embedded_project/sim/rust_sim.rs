//! STM32 LVGL Rust 模拟器
//! 
//! 使用 embedded-graphics 在 PC 上模拟显示
//! 无需 LVGL，仅测试 Rust 业务逻辑和状态机

use std::time::{Duration, Instant};

/* ============================================
 * 模拟显示配置
 * ============================================ */

const DISP_WIDTH: u32 = 240;
const DISP_HEIGHT: u32 = 320;
const SCALE: u32 = 2;

/* ============================================
 * 颜色定义（RGB565）
 * ============================================ */

#[derive(Clone, Copy)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
}

impl Color {
    const BLACK: Color = Color { r: 0, g: 0, b: 0 };
    const WHITE: Color = Color { r: 255, g: 255, b: 255 };
    const RED: Color = Color { r: 255, g: 0, b: 0 };
    const GREEN: Color = Color { r: 0, g: 255, b: 0 };
    const BLUE: Color = Color { r: 0, g: 0, b: 255 };
    const GRAY: Color = Color { r: 128, g: 128, b: 128 };
    
    const fn from_rgb565(rgb565: u16) -> Color {
        Color {
            r: (((rgb565 >> 11) & 0x1F) << 3) as u8,
            g: (((rgb565 >> 5) & 0x3F) << 2) as u8,
            b: ((rgb565 & 0x1F) << 3) as u8,
        }
    }
}

/* ============================================
 * 帧缓冲区
 * ============================================ */

struct FrameBuffer {
    data: Vec<u16>,
    width: u32,
    height: u32,
}

impl FrameBuffer {
    fn new(width: u32, height: u32) -> Self {
        FrameBuffer {
            data: vec![0; (width * height) as usize],
            width,
            height,
        }
    }
    
    fn clear(&mut self, color: Color) {
        let rgb565 = ((color.r as u16 & 0xF8) << 8) | ((color.g as u16 & 0xFC) << 3) | (color.b as u16 >> 3);
        for pixel in &mut self.data {
            *pixel = rgb565;
        }
    }
    
    fn draw_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x < self.width && y < self.height {
            let idx = (y * self.width + x) as usize;
            self.data[idx] = ((color.r as u16 & 0xF8) << 8) | ((color.g as u16 & 0xFC) << 3) | (color.b as u16 >> 3);
        }
    }
    
    fn draw_rect(&mut self, x: u32, y: u32, w: u32, h: u32, color: Color) {
        for dy in 0..h {
            for dx in 0..w {
                self.draw_pixel(x + dx, y + dy, color);
            }
        }
    }
    
    fn draw_text(&mut self, x: u32, y: u32, text: &str, color: Color) {
        // 简化文本渲染（用矩形模拟）
        let char_width = 10;
        let char_height = 16;
        for (i, _c) in text.chars().enumerate() {
            self.draw_rect(x + (i as u32 * char_width), y, char_width - 1, char_height, color);
        }
    }
}

/* ============================================
 * 模拟 UI 状态
 * ============================================ */

struct UiState {
    temperature: i32,
    is_running: bool,
    progress: i32,
}

impl UiState {
    fn new() -> Self {
        UiState {
            temperature: 25,
            is_running: false,
            progress: 0,
        }
    }
}

/* ============================================
 * 模拟器主结构
 * ============================================ */

struct Simulator {
    framebuffer: FrameBuffer,
    state: UiState,
    last_update: Instant,
}

impl Simulator {
    fn new() -> Self {
        Simulator {
            framebuffer: FrameBuffer::new(DISP_WIDTH, DISP_HEIGHT),
            state: UiState::new(),
            last_update: Instant::now(),
        }
    }
    
    fn render(&mut self) {
        /* 清屏 */
        self.framebuffer.clear(Color::BLACK);
        
        /* 绘制温度显示区域 */
        self.framebuffer.draw_rect(20, 20, 200, 60, Color::GRAY);
        let temp_text = format!("温度：{}°C", self.state.temperature);
        self.framebuffer.draw_text(30, 35, &temp_text, Color::WHITE);
        
        /* 绘制状态显示区域 */
        let status_text = if self.state.is_running { "状态：运行" } else { "状态：待机" };
        self.framebuffer.draw_text(30, 100, status_text, Color::WHITE);
        
        /* 绘制进度条背景 */
        self.framebuffer.draw_rect(20, 150, 200, 30, Color::GRAY);
        
        /* 绘制进度条前景 */
        let progress_width = (self.state.progress as f32 / 100.0 * 200.0) as u32;
        self.framebuffer.draw_rect(20, 150, progress_width, 30, Color::GREEN);
        
        /* 绘制按钮 */
        let btn_text = if self.state.is_running { "停止" } else { "启动" };
        let btn_color = if self.state.is_running { Color::RED } else { Color::GREEN };
        self.framebuffer.draw_rect(70, 220, 100, 50, btn_color);
        self.framebuffer.draw_text(85, 235, btn_text, Color::WHITE);
        
        /* 打印到控制台 */
        self.print_console();
    }
    
    fn print_console(&self) {
        print!("\x1b[H\x1b[2J"); // 清屏
        println!("╔════════════════════════════════════╗");
        println!("║   STM32 LVGL Rust Simulator        ║");
        println!("╠════════════════════════════════════╣");
        println!("║ 温度：{:>3}°C                        ", self.state.temperature);
        println!("║ 状态：{}                          ", if self.state.is_running { "运行" } else { "待机" });
        println!("║ 进度：[{:>3}]%                       ", self.state.progress);
        println!("╠════════════════════════════════════╣");
        println!("║ 按键：Enter = 切换状态，Q = 退出    ║");
        println!("╚════════════════════════════════════╝");
    }
    
    fn toggle_state(&mut self) {
        self.state.is_running = !self.state.is_running;
        println!("状态切换：{}", if self.state.is_running { "运行" } else { "待机" });
    }
    
    fn update_progress(&mut self) {
        if self.state.is_running {
            self.state.progress += 1;
            if self.state.progress > 100 {
                self.state.progress = 0;
            }
        }
    }
    
    fn run(&mut self) {
        println!("模拟器启动！按 Enter 切换状态，Q 退出");
        
        loop {
            /* 渲染 UI */
            self.render();
            
            /* 更新进度 */
            self.update_progress();
            
            /* 读取输入 */
            let mut input = String::new();
            std::io::Write::flush(&mut std::io::stdout()).unwrap();
            
            /* 非阻塞输入（简化版本使用阻塞） */
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/* ============================================
 * Rust 业务逻辑（模拟 state.rs）
 * ============================================ */

mod business_logic {
    pub struct SystemState {
        pub temperature: i32,
        pub is_running: bool,
        pub progress: i32,
    }
    
    impl SystemState {
        pub fn new() -> Self {
            SystemState {
                temperature: 25,
                is_running: false,
                progress: 0,
            }
        }
        
        pub fn toggle(&mut self) {
            self.is_running = !self.is_running;
        }
        
        pub fn update(&mut self) {
            if self.is_running {
                self.progress = (self.progress + 1) % 101;
            }
        }
    }
}

/* ============================================
 * 主函数
 * ============================================ */

fn main() {
    println!("===========================================");
    println!("  STM32 + LVGL + Rust Simulator");
    println!("===========================================\n");
    
    let mut sim = Simulator::new();
    
    /* 测试 Rust 业务逻辑 */
    println!("测试 Rust 业务逻辑:");
    let mut state = business_logic::SystemState::new();
    println!("初始状态：temp={}, running={}, progress={}", 
             state.temperature, state.is_running, state.progress);
    
    state.toggle();
    println!("切换后：temp={}, running={}, progress={}", 
             state.temperature, state.is_running, state.progress);
    
    for _ in 0..5 {
        state.update();
        println!("更新后：progress={}", state.progress);
    }
    
    println!("\n启动 UI 模拟器...");
    sim.run();
}
