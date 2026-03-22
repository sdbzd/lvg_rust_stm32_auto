//! PC Demo - E-Bike Widgets Demo 在 PC 上的演示
//!
//! 使用 minifb 窗口库，无需 SDL2 依赖
//! 运行：cargo run --bin pc_demo --features pc-demo --release

use minifb::{Key, Window, WindowOptions, MouseButton, MouseMode};
use std::time::Instant;

/* ============================================
 * 显示配置
 * ============================================ */
const DISPLAY_WIDTH: usize = 800;
const DISPLAY_HEIGHT: usize = 600;
const SCALE: u32 = 1;

/* ============================================
 * LVGL C 接口声明
 * ============================================ */
extern "C" {
    fn lv_init();
    fn lv_timer_handler() -> u32;
    fn lv_tick_inc(tick_period: u32);
    fn lv_demo_ebike();
}

/* ============================================
 * RGB565 颜色转换
 * ============================================ */
fn rgb565(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32 & 0xF8) << 8) | ((g as u32 & 0xFC) << 3) | (b as u32 >> 3)
}

/* ============================================
 * 帧缓冲区管理
 * ============================================ */
struct FrameBuffer {
    data: Vec<u32>,
    width: usize,
    height: usize,
    dirty: bool,
}

impl FrameBuffer {
    fn new(width: usize, height: usize) -> Self {
        FrameBuffer {
            data: vec![0; width * height],
            width,
            height,
            dirty: true,
        }
    }

    fn clear(&mut self, color: u32) {
        for pixel in &mut self.data {
            *pixel = color;
        }
        self.dirty = true;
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
        self.dirty = true;
    }

    fn draw_pixel(&mut self, x: usize, y: usize, color: u32) {
        if x < self.width && y < self.height {
            self.data[y * self.width + x] = color;
            self.dirty = true;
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
    last_pressed: bool,
}

impl MouseState {
    fn new() -> Self {
        MouseState {
            x: 0,
            y: 0,
            pressed: false,
            last_pressed: false,
        }
    }

    fn was_clicked(&self) -> bool {
        self.pressed && !self.last_pressed
    }

    fn update(&mut self, x: i32, y: i32, pressed: bool) {
        self.x = x;
        self.y = y;
        self.last_pressed = self.pressed;
        self.pressed = pressed;
    }
}

/* ============================================
 * 模拟器主结构
 * ============================================ */
struct PcDemo {
    window: Window,
    framebuffer: FrameBuffer,
    mouse: MouseState,
    last_tick: Instant,
    fps_timer: Instant,
    frame_count: u32,
    current_fps: u32,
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
            mouse: MouseState::new(),
            last_tick: Instant::now(),
            fps_timer: Instant::now(),
            frame_count: 0,
            current_fps: 0,
        })
    }

    fn init_lvgl(&mut self) {
        unsafe {
            lv_init();
            lv_demo_ebike();
        }
        println!("LVGL initialized!");
    }

    fn handle_input(&mut self) {
        // 键盘输入
        if self.window.is_key_down(Key::Escape) || self.window.is_key_down(Key::Q) {
            std::process::exit(0);
        }

        // 鼠标输入
        if let Some((mx, my)) = self.window.get_mouse_pos(MouseMode::Clamp) {
            let pressed = self.window.get_mouse_down(MouseButton::Left);
            self.mouse.update(mx as i32, my as i32, pressed);
        }
    }

    fn update_lvgl_tick(&mut self) {
        if self.last_tick.elapsed().as_millis() >= 5 {
            unsafe {
                lv_tick_inc(5);
            }
            self.last_tick = Instant::now();
        }
    }

    fn render(&mut self) {
        // 清屏（深色背景）
        self.framebuffer.clear(rgb565(26, 26, 46));

        // 绘制 LVGL 内容（简化模拟）
        // 实际项目中需要实现 LVGL 的 flush_cb 回调
        
        // 绘制标题栏
        self.framebuffer.fill_rect(0, 0, DISPLAY_WIDTH as i32, 50, rgb565(22, 33, 62));
        
        // 绘制标签页区域
        self.framebuffer.fill_rect(0, 50, DISPLAY_WIDTH as i32, 40, rgb565(22, 33, 62));
        
        // 绘制内容区域
        self.framebuffer.fill_rect(20, 100, DISPLAY_WIDTH as i32 - 40, DISPLAY_HEIGHT as i32 - 120, rgb565(15, 52, 96));

        // 绘制 FPS
        let fps_text = format!("FPS: {}", self.current_fps);
        self.draw_text(&fps_text, DISPLAY_WIDTH as i32 - 100, 15, rgb565(0, 255, 0));

        // 绘制鼠标位置
        let mouse_text = format!("Mouse: ({}, {})", self.mouse.x, self.mouse.y);
        self.draw_text(&mouse_text, 20, 15, rgb565(200, 200, 200));

        // 更新窗口
        if self.framebuffer.dirty {
            self.window.update_with_buffer(&self.framebuffer.data, DISPLAY_WIDTH, DISPLAY_HEIGHT)
                .expect("无法更新窗口");
            self.framebuffer.dirty = false;
        }

        // FPS 计算
        self.frame_count += 1;
        if self.fps_timer.elapsed().as_secs() >= 1 {
            self.current_fps = self.frame_count;
            self.frame_count = 0;
            self.fps_timer = Instant::now();
            println!("FPS: {}", self.current_fps);
        }
    }

    fn draw_text(&mut self, text: &str, x: i32, y: i32, color: u32) {
        // 简化文本渲染（用矩形模拟字符）
        let char_width = 8;
        let char_height = 14;
        for (i, _c) in text.chars().enumerate() {
            let cx = x + (i as i32 * char_width);
            self.framebuffer.fill_rect(cx, y, (char_width - 1) as u32, char_height as u32, color);
        }
    }

    fn run(&mut self) {
        println!("╔══════════════════════════════════════════════════════╗");
        println!("║     E-Bike Demo - LVGL v8 on PC                      ║");
        println!("╚══════════════════════════════════════════════════════╝");
        println!();
        println!("显示尺寸：{}x{}", DISPLAY_WIDTH, DISPLAY_HEIGHT);
        println!("按 Q 或 ESC 退出");
        println!();

        self.init_lvgl();

        println!("进入主循环...");
        println!();

        while self.window.is_open() {
            self.handle_input();
            self.update_lvgl_tick();
            
            // 调用 LVGL 任务处理器
            unsafe {
                lv_timer_handler();
            }

            self.render();

            // 小延迟控制帧率
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        println!();
        println!("Demo 已退出");
    }
}

/* ============================================
 * 主函数
 * ============================================ */

fn main() {
    let mut demo = PcDemo::new().expect("无法创建 Demo");
    demo.run();
}
