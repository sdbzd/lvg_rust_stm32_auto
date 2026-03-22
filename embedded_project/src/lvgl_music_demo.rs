//! LVGL Music Player Demo - PC 版本
//!
//! 使用 SDL2 窗口库，支持硬件加速渲染
//! 运行：cargo run --bin lvgl_music_demo --features lvgl-music --target x86_64-pc-windows-gnu --release
//!
//! 依赖：SDL2 会自动下载和编译（使用 bundled 特性）

// 链接 LVGL 库
#[link(name = "lvgl_v8", kind = "static")]
extern "C" {
    fn lv_init();
    fn lv_timer_handler() -> u32;
    fn lv_tick_inc(tick_period: u32);
    fn lv_demo_music();
    fn lv_demo_music_close();
}

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use sdl2::rect::Rect;
use sdl2::video::Window;
use std::time::Instant;

/* ============================================
 * 显示配置
 * ============================================ */
const DISPLAY_WIDTH: u32 = 480;
const DISPLAY_HEIGHT: u32 = 272;
const TITLE: &str = "LVGL Music Player Demo";

/* ============================================
 * RGB565 颜色转换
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

    fn update(&mut self, x: i32, y: i32, pressed: bool) {
        self.x = x;
        self.y = y;
        self.last_pressed = self.pressed;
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
        self.canvas.set_draw_color(sdl2::pixels::Color::RGB(0, 0, 0));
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
struct MusicDemo {
    renderer: SdlRenderer,
    framebuffer: FrameBuffer,
    mouse: MouseState,
    last_tick: Instant,
    fps_timer: Instant,
    frame_count: u32,
    current_fps: u32,
}

impl MusicDemo {
    fn new() -> Result<Self, String> {
        Ok(MusicDemo {
            renderer: SdlRenderer::new()?,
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
            lv_demo_music();
        }
        println!("LVGL Music Demo 已初始化!");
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

    fn update_lvgl_tick(&mut self) {
        if self.last_tick.elapsed().as_millis() >= 5 {
            unsafe {
                lv_tick_inc(5);
            }
            self.last_tick = Instant::now();
        }
    }

    fn render(&mut self) -> Result<(), String> {
        // 清屏
        self.framebuffer.clear(rgb565(0, 0, 0));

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

    fn run(&mut self) {
        println!("╔══════════════════════════════════════════════════════╗");
        println!("║     LVGL Music Player Demo                           ║");
        println!("╚══════════════════════════════════════════════════════╝");
        println!();
        println!("显示尺寸：{}x{}", DISPLAY_WIDTH, DISPLAY_HEIGHT);
        println!("按 Q 或 ESC 退出");
        println!("使用鼠标操作界面");
        println!();

        self.init_lvgl();

        let mut event_pump = self
            .renderer
            ._sdl_context
            .event_pump()
            .expect("无法获取事件泵");

        println!("进入主循环...");
        println!();

        while self.handle_events(&mut event_pump) {
            self.update_lvgl_tick();

            // 调用 LVGL 任务处理器
            unsafe {
                lv_timer_handler();
            }

            if let Err(e) = self.render() {
                eprintln!("渲染错误：{}", e);
                break;
            }

            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        // 清理
        unsafe {
            lv_demo_music_close();
        }

        println!();
        println!("Demo 已退出");
    }
}

/* ============================================
 * 主函数
 * ============================================ */
fn main() {
    let mut demo = MusicDemo::new().expect("无法创建 Music Demo");
    demo.run();
}
