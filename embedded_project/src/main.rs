//! STM32 + LVGL + Rust 项目主入口
//!
//! 启动流程：
//! 1. 硬件初始化（时钟、GPIO、FSMC）
//! 2. LCD 初始化
//! 3. LVGL 初始化
//! 4. UI 初始化
//! 5. Rust 业务逻辑初始化
//! 6. 主循环处理 LVGL 任务

#![no_std]
#![no_main]

use cortex_m::peripheral::Peripherals;
use cortex_m_rt::{entry, exception};
use panic_halt as _;

// 导入库中的函数
use stm32_lvgl_project::{system_init, rust_on_timer_tick, handle_ui_task};

/// LVGL 任务处理周期（毫秒）
const LVGL_TICK_PERIOD_MS: u32 = 5;

/// SysTick 计数器（用于 LVGL tick）
static mut SYSTICK_COUNT: u32 = 0;

/// 获取系统运行时间（毫秒）
fn get_millis() -> u32 {
    unsafe { SYSTICK_COUNT }
}

// C 接口声明
extern "C" {
    fn lcd_init() -> i32;
    fn ui_init();
    fn lcd_dma_system_init();
    fn lv_tick_inc(tick_period: u32);
}

#[entry]
fn main() -> ! {
    // 获取外设
    let _cp = Peripherals::take().unwrap();

    // =========================================================
    // 1. 硬件初始化
    // =========================================================
    // TODO: 初始化系统时钟、GPIO、FSMC 等
    // 初始化 SysTick 定时器（1ms 中断）
    // 注意：实际项目中需要根据时钟频率计算正确的 reload 值
    let cp = unsafe { Peripherals::steal() };
    let mut syst = cp.SYST;
    let reload = 72000 - 1; // 72MHz / 1000 = 72kHz, 每 ms 72 个计数
    syst.set_reload(reload);
    syst.clear_current();
    syst.enable_counter();
    syst.enable_interrupt();

    // =========================================================
    // 2. 初始化 LCD
    // =========================================================
    unsafe {
        let ret = lcd_init();
        if ret != 0 {
            // LCD 初始化失败处理
            loop {
                cortex_m::asm::nop();
            }
        }

        // 初始化 DMA 系统
        lcd_dma_system_init();
    }

    // =========================================================
    // 3. 初始化 UI 和 LVGL
    // =========================================================
    unsafe {
        ui_init();
    }

    // =========================================================
    // 4. 初始化 Rust 业务逻辑
    // =========================================================
    system_init();

    // =========================================================
    // 5. 主循环
    // =========================================================
    let mut last_tick = 0;

    loop {
        let current_millis = get_millis();

        // 处理 LVGL tick（每 5ms）
        if current_millis - last_tick >= LVGL_TICK_PERIOD_MS {
            last_tick = current_millis;

            // 更新 LVGL tick
            unsafe {
                lv_tick_inc(LVGL_TICK_PERIOD_MS);
            }

            // 处理 Rust 定时器逻辑
            rust_on_timer_tick();
        }

        // 处理 LVGL 定时器任务
        handle_ui_task();

        // 可以在这里添加其他任务
        // 例如：传感器读取、通信处理等

        // 低功耗模式（可选）
        cortex_m::asm::wfi();
    }
}

/// SysTick 中断处理（1ms）
#[exception]
fn SysTick() {
    unsafe {
        SYSTICK_COUNT = SYSTICK_COUNT.wrapping_add(1);
    }
}

/// HardFault 异常处理 - 使用简单实现
#[exception]
unsafe fn HardFault(_ef: &cortex_m_rt::ExceptionFrame) -> ! {
    loop {
        cortex_m::asm::bkpt();
    }
}

/// DefaultHandler: 其他未处理的异常
#[exception]
unsafe fn DefaultHandler(_irqn: i16) {
    // 未处理的异常
}
