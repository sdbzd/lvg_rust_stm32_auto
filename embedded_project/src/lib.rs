//! STM32 + LVGL + Rust 项目库入口
//! 
//! 架构层次：
//! - Rust: 业务逻辑、状态机
//! - C Glue: 桥接层
//! - LVGL: UI 框架
//! - LCD: 显示驱动

#![no_std]

pub mod state;

#[cfg(test)]
mod tests;

// 重新导出常用模块
pub use state::{
    system_init, 
    update_ui_from_state, 
    handle_ui_task,
    rust_on_button_clicked,
    rust_on_timer_tick,
    System, 
    UiState, 
    SystemMode,
    SYSTEM_STATE,
};
