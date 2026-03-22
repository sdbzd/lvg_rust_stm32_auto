//! 简化版 SDL2 Demo - 不依赖 LVGL C 库
//!
//! 使用 SDL2 窗口库，支持硬件加速渲染
//! 运行：cargo run --bin sdl_simple_demo --features sdl-simple-demo --target x86_64-pc-windows-msvc --release
//!
//! 依赖：SDL2 会自动下载和编译（使用 bundled 特性）

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use sdl2::rect::Rect;
use sdl2::video::Window;
use std::time::{Duration, Instant};

/* ============================================
 * 显示配置
 * ============================================ */
const DISPLAY_WIDTH: u32 = 800;
const DISPLAY_HEIGHT: u32 = 600;
const TITLE: &str = "SDL2 Simple Demo - LVGL Rust Integration";

/* ============================================
 * RGB565 颜色辅助函数
 * ============================================ */
fn rgb565(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32 & 0xF8) << 8) | ((g as u32 & 0xFC) << 3) | (b as u32 >> 3)
}

fn rgb565_to_rgba(color: u32) -> (u8, u8, u8, u8) {
    let r = ((color >> 11) & 0x1F) as u8;
    let g = ((color >> 5) & 0x3F) as u8;
    let b = (color & 0x1F) as u8;
    (
        (r << 3) | (r >> 2),
        (g << 2) | (g >> 4),
        (b << 3) | (b >> 2),
        255,
    )
}

/* ============================================
 * 帧缓冲区管理
 * ============================================ */
struct FrameBuffer {
    data: Vec<u32>,
    width: u32,
    height: u32,
    dirty: bool,
}

impl FrameBuffer {
    fn new(width: u32, height: u32) -> Self {
        FrameBuffer {
            data: vec![0; (width * height) as usize],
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
                let px = (x + dx as i32) as u32;
                let py = (y + dy as i32) as u32;
                if px < self.width && py < self.height {
                    self.data[(py * self.width + px) as usize] = color;
                }
            }
        }
        self.dirty = true;
    }

    fn draw_circle(&mut self, center_x: i32, center_y: i32, radius: u32, color: u32) {
        let mut x = radius as i32;
        let mut y = 0;
        let mut err = 0i32;

        while x >= y {
            for dx in -x..=x {
                self.draw_pixel((center_x + dx) as u32, (center_y + y) as u32, color);
                self.draw_pixel((center_x + y) as u32, (center_y + dx) as u32, color);
                self.draw_pixel((center_x - y) as u32, (center_y + dx) as u32, color);
                self.draw_pixel((center_x - x) as u32, (center_y + y) as u32, color);
                self.draw_pixel((center_x - x) as u32, (center_y - y) as u32, color);
                self.draw_pixel((center_x - y) as u32, (center_y - dx) as u32, color);
                self.draw_pixel((center_x + y) as u32, (center_y - dx) as u32, color);
                self.draw_pixel((center_x + x) as u32, (center_y - y) as u32, color);
            }
            y += 1;
            err += 1 + 2 * y;
            if 2 * (err - x) + 1 > 0 {
                x -= 1;
                err += 1 - 2 * x;
            }
        }
    }

    fn draw_pixel(&mut self, x: u32, y: u32, color: u32) {
        if x < self.width && y < self.height {
            self.data[(y * self.width + x) as usize] = color;
            self.dirty = true;
        }
    }

    fn to_rgba(&self) -> Vec<u8> {
        let mut rgba = Vec::with_capacity((self.width * self.height * 4) as usize);
        for &pixel in &self.data {
            let (r, g, b, a) = rgb565_to_rgba(pixel);
            rgba.extend_from_slice(&[r, g, b, a]);
        }
        rgba
    }
}

/* ============================================
 * 鼠标状态
 * ============================================ */
struct MouseState {
    x: i32,
    y: i32,
    pressed: bool,
    click_count: u32,
}

impl MouseState {
    fn new() -> Self {
        MouseState {
            x: 0,
            y: 0,
            pressed: false,
            click_count: 0,
        }
    }

    fn update(&mut self, x: i32, y: i32, pressed: bool) {
        self.x = x;
        self.y = y;
        if pressed && !self.pressed {
            self.click_count += 1;
        }
        self.pressed = pressed;
    }
}

/* ============================================
 * SDL2 渲染器
 * ============================================ */
struct SdlRenderer {
    _sdl_context: sdl2::Sdl,
    canvas: sdl2::render::Canvas<Window>,
    texture_creator: sdl2::render::TextureCreator<sdl2::video::WindowContext>,
}

impl SdlRenderer {
    fn new() -> Result<Self, String> {
        let sdl_context = sdl2::init().map_err(|e| format!("SDL 初始化失败：{}", e))?;
        let video_subsystem = sdl_context
            .video()
            .map_err(|e| format!("无法获取视频子系统：{}", e))?;

        let window = video_subsystem
            .window(TITLE, DISPLAY_WIDTH, DISPLAY_HEIGHT)
            .position_centered()
            .opengl()
            .build()
            .map_err(|e| format!("无法创建窗口：{}", e))?;

        let canvas = window
            .into_canvas()
            .target_texture()
            .present_vsync()
            .build()
            .map_err(|e| format!("无法创建渲染器：{}", e))?;

        let texture_creator = canvas.texture_creator();

        Ok(SdlRenderer {
            _sdl_context: sdl_context,
            canvas,
            texture_creator,
        })
    }

    fn render_framebuffer(&mut self, framebuffer: &FrameBuffer) -> Result<(), String> {
        self.canvas.set_draw_color(sdl2::pixels::Color::RGB(26, 26, 46));
        self.canvas.clear();

        let rgba_data = framebuffer.to_rgba();
        let mut texture = self
            .texture_creator
            .create_texture_streaming(
                PixelFormatEnum::RGBA32,
                framebuffer.width,
                framebuffer.height,
            )
            .map_err(|e| format!("无法创建纹理：{}", e))?;

        texture
            .with_lock(None, |buffer: &mut [u8], pitch: usize| {
                for y in 0..framebuffer.height as usize {
                    let src_offset = y * (framebuffer.width as usize) * 4;
                    let dst_offset = y * pitch;
                    buffer[dst_offset..dst_offset + (framebuffer.width as usize) * 4]
                        .copy_from_slice(&rgba_data[src_offset..src_offset + (framebuffer.width as usize) * 4]);
                }
            })
            .map_err(|e| format!("无法锁定纹理：{}", e))?;

        let dst_rect = Rect::new(0, 0, DISPLAY_WIDTH, DISPLAY_HEIGHT);
        self.canvas
            .copy(&texture, None, Some(dst_rect))
            .map_err(|e| format!("无法复制纹理：{}", e))?;

        self.canvas.present();
        Ok(())
    }

    fn set_window_title(&mut self, title: &str) {
        self.canvas.window_mut().set_title(title).ok();
    }
}

/* ============================================
 * 模拟器主结构
 * ============================================ */
struct SdlSimpleDemo {
    renderer: SdlRenderer,
    framebuffer: FrameBuffer,
    mouse: MouseState,
    fps_timer: Instant,
    frame_count: u32,
    current_fps: u32,
    animation_time: f32,
}

impl SdlSimpleDemo {
    fn new() -> Result<Self, String> {
        Ok(SdlSimpleDemo {
            renderer: SdlRenderer::new()?,
            framebuffer: FrameBuffer::new(DISPLAY_WIDTH, DISPLAY_HEIGHT),
            mouse: MouseState::new(),
            fps_timer: Instant::now(),
            frame_count: 0,
            current_fps: 0,
            animation_time: 0.0,
        })
    }

    fn handle_events(&mut self, event_pump: &mut sdl2::EventPump) -> bool {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                }
                | Event::KeyDown {
                    keycode: Some(Keycode::Q),
                    ..
                } => return false,

                Event::MouseMotion { x, y, .. } => {
                    self.mouse.update(x, y, self.mouse.pressed);
                }

                Event::MouseButtonDown { x, y, mouse_btn, .. } => {
                    if mouse_btn == MouseButton::Left {
                        self.mouse.update(x, y, true);
                        println!("鼠标点击：({}, {})", x, y);
                    }
                }

                Event::MouseButtonUp { x, y, mouse_btn, .. } => {
                    if mouse_btn == MouseButton::Left {
                        self.mouse.update(x, y, false);
                    }
                }

                Event::Window { win_event, .. } => {
                    if win_event == sdl2::event::WindowEvent::Close {
                        return false;
                    }
                }

                _ => {}
            }
        }
        true
    }

    fn render(&mut self) -> Result<(), String> {
        // 清屏（深色背景）
        self.framebuffer.clear(rgb565(26, 26, 46));

        // 绘制标题栏
        self.framebuffer.fill_rect(0, 0, DISPLAY_WIDTH, 60, rgb565(22, 33, 62));

        // 绘制标题文字区域（用矩形模拟）
        self.draw_text("SDL2 + Rust Demo", 20, 20, rgb565(0, 255, 0));

        // 绘制动画圆形
        self.animation_time += 0.02;
        let circle_x = (self.animation_time * 50.0).sin() as i32 * 100 + DISPLAY_WIDTH as i32 / 2;
        let circle_y = (self.animation_time * 30.0).cos() as i32 * 50 + DISPLAY_HEIGHT as i32 / 2;
        self.framebuffer.draw_circle(circle_x, circle_y, 40, rgb565(255, 100, 100));

        // 绘制第二个圆形
        let circle2_x = (self.animation_time * 40.0 + 3.14).sin() as i32 * 80 + DISPLAY_WIDTH as i32 / 2;
        let circle2_y = (self.animation_time * 25.0 + 1.57).cos() as i32 * 40 + DISPLAY_HEIGHT as i32 / 2;
        self.framebuffer.draw_circle(circle2_x, circle2_y, 30, rgb565(100, 255, 100));

        // 绘制鼠标位置信息
        let mouse_text = format!("Mouse: ({}, {}) - Clicks: {}", self.mouse.x, self.mouse.y, self.mouse.click_count);
        self.draw_text(&mouse_text, 20, 80, rgb565(200, 200, 200));

        // 绘制 FPS
        self.draw_fps();

        // 绘制说明文字
        self.draw_text("Press Q or ESC to quit", 20, DISPLAY_HEIGHT as i32 - 30, rgb565(150, 150, 150));

        // 使用 SDL2 渲染
        self.renderer.render_framebuffer(&self.framebuffer)?;

        // FPS 计算
        self.frame_count += 1;
        if self.fps_timer.elapsed().as_secs() >= 1 {
            self.current_fps = self.frame_count;
            self.frame_count = 0;
            self.fps_timer = Instant::now();

            let title = format!("{} - FPS: {}", TITLE, self.current_fps);
            self.renderer.set_window_title(&title);
        }

        Ok(())
    }

    fn draw_fps(&mut self) {
        let fps_text = format!("FPS: {}", self.current_fps);
        self.draw_text(&fps_text, DISPLAY_WIDTH as i32 - 100, 20, rgb565(0, 255, 0));
    }

    fn draw_text(&mut self, text: &str, x: i32, y: i32, color: u32) {
        // 简化文本渲染（用矩形模拟字符）
        let char_width = 10;
        let char_height = 16;
        for (i, _c) in text.chars().enumerate() {
            let cx = x + (i as i32 * char_width);
            self.framebuffer
                .fill_rect(cx, y, (char_width - 2) as u32, char_height as u32, color);
        }
    }

    fn run(&mut self) {
        println!("╔══════════════════════════════════════════════════════╗");
        println!("║     SDL2 Simple Demo - Rust + SDL2                   ║");
        println!("╚══════════════════════════════════════════════════════╝");
        println!();
        println!("显示尺寸：{}x{}", DISPLAY_WIDTH, DISPLAY_HEIGHT);
        println!("按 Q 或 ESC 退出");
        println!("移动鼠标并点击查看效果");
        println!();

        let mut event_pump = self
            .renderer
            ._sdl_context
            .event_pump()
            .expect("无法获取事件泵");

        println!("进入主循环...");
        println!();

        while self.handle_events(&mut event_pump) {
            if let Err(e) = self.render() {
                eprintln!("渲染错误：{}", e);
                break;
            }

            std::thread::sleep(Duration::from_millis(16)); // ~60 FPS
        }

        println!();
        println!("Demo 已退出");
    }
}

/* ============================================
 * 主函数
 * ============================================ */
fn main() {
    let mut demo = SdlSimpleDemo::new().expect("无法创建 SDL Demo");
    demo.run();
}
