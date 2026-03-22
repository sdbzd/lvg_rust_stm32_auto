//! Rust 业务逻辑层 - 状态机与数据处理
//!
//! 本模块负责：
//! - 系统状态管理
//! - 业务逻辑
//! - AI 逻辑（预留）
//! - 数据处理

/// 系统状态结构
#[derive(Debug, Clone, Copy)]
pub struct UiState {
    /// 温度值
    pub temperature: i32,
    /// 运行状态
    pub is_running: bool,
    /// 进度值 (0-100)
    pub progress: i32,
    /// 系统模式
    pub mode: SystemMode,
}

/// 系统模式枚举
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SystemMode {
    Idle,
    Running,
    Paused,
    Error,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            temperature: 25,
            is_running: false,
            progress: 0,
            mode: SystemMode::Idle,
        }
    }
}

// 根据目标平台选择中断安全的 Mutex 或普通类型
#[cfg(target_os = "none")]
use core::cell::RefCell;

#[cfg(target_os = "none")]
use cortex_m::interrupt::Mutex;

#[cfg(target_os = "none")]
pub static SYSTEM_STATE: Mutex<RefCell<System>> = Mutex::new(RefCell::new(System::new()));

#[cfg(not(target_os = "none"))]
pub static mut SYSTEM_STATE: Option<System> = None;

/// 系统主结构
pub struct System {
    state: UiState,
}

impl System {
    pub const fn new() -> Self {
        Self {
            state: UiState {
                temperature: 25,
                is_running: false,
                progress: 0,
                mode: SystemMode::Idle,
            },
        }
    }

    /// 获取当前状态
    pub fn get_state(&self) -> UiState {
        self.state
    }

    /// 更新温度
    pub fn set_temperature(&mut self, temp: i32) {
        self.state.temperature = temp;
    }

    /// 更新运行状态
    pub fn set_running(&mut self, running: bool) {
        self.state.is_running = running;
        self.state.mode = if running {
            SystemMode::Running
        } else {
            SystemMode::Idle
        };
    }

    /// 更新进度
    pub fn set_progress(&mut self, value: i32) {
        self.state.progress = value.clamp(0, 100);
    }

    /// 处理按钮点击事件
    pub fn on_button_clicked(&mut self) {
        // 业务逻辑：切换运行状态
        self.state.is_running = !self.state.is_running;
        self.state.mode = if self.state.is_running {
            SystemMode::Running
        } else {
            SystemMode::Paused
        };
        
        // 这里可以添加 AI 逻辑、数据处理等
        // TODO: 集成 AI 决策逻辑
    }
}

/* ============================================
 * C 接口声明（FFI）
 * ============================================ */

extern "C" {
    /// UI 初始化
    fn ui_init();
    
    /// 状态驱动 UI 更新
    fn ui_update_state(temperature: i32, is_running: i32, progress: i32);
    
    /// UI 任务处理
    fn ui_task_handler() -> i32;
}

/* ============================================
 * 公开 API
 * ============================================ */

// =========================================================
// 嵌入式目标实现（使用中断安全的 Mutex）
// =========================================================

#[cfg(target_os = "none")]
/// 更新 UI 显示（状态驱动）
pub fn update_ui_from_state() {
    cortex_m::interrupt::free(|cs| {
        let system = SYSTEM_STATE.borrow(cs).borrow();
        let state = system.get_state();

        unsafe {
            ui_update_state(
                state.temperature,
                if state.is_running { 1 } else { 0 },
                state.progress,
            );
        }
    });
}

#[cfg(target_os = "none")]
/// 从 C 层调用的事件处理入口
#[no_mangle]
pub extern "C" fn rust_on_button_clicked() {
    cortex_m::interrupt::free(|cs| {
        let mut system = SYSTEM_STATE.borrow(cs).borrow_mut();
        system.on_button_clicked();
    });

    // 状态更新后刷新 UI
    update_ui_from_state();
}

#[cfg(target_os = "none")]
/// 定时器回调（可选）
#[no_mangle]
pub extern "C" fn rust_on_timer_tick() {
    // 周期性业务逻辑
    cortex_m::interrupt::free(|cs| {
        let mut system = SYSTEM_STATE.borrow(cs).borrow_mut();

        // 示例：运行时自动增加进度
        if system.state.is_running {
            system.state.progress += 1;
            if system.state.progress > 100 {
                system.state.progress = 0;
            }
        }
    });

    // 更新 UI
    update_ui_from_state();
}

#[cfg(target_os = "none")]
/// 系统初始化
pub fn system_init() {
    cortex_m::interrupt::free(|cs| {
        let mut system = SYSTEM_STATE.borrow(cs).borrow_mut();
        // 初始化逻辑
        system.set_temperature(25);
        system.set_progress(0);
    });
}

#[cfg(target_os = "none")]
/// 处理 UI 任务
pub fn handle_ui_task() {
    unsafe {
        ui_task_handler();
    }
}

// =========================================================
// PC 目标实现（使用标准库，用于测试和模拟）
// =========================================================

#[cfg(not(target_os = "none"))]
/// 更新 UI 显示（状态驱动）
pub fn update_ui_from_state() {
    unsafe {
        if let Some(ref system) = SYSTEM_STATE {
            let state = system.get_state();
            ui_update_state(
                state.temperature,
                if state.is_running { 1 } else { 0 },
                state.progress,
            );
        }
    }
}

#[cfg(not(target_os = "none"))]
/// 从 C 层调用的事件处理入口
#[no_mangle]
pub extern "C" fn rust_on_button_clicked() {
    unsafe {
        if let Some(ref mut system) = SYSTEM_STATE {
            system.on_button_clicked();
        }
    }
    update_ui_from_state();
}

#[cfg(not(target_os = "none"))]
/// 定时器回调（可选）
#[no_mangle]
pub extern "C" fn rust_on_timer_tick() {
    unsafe {
        if let Some(ref mut system) = SYSTEM_STATE {
            // 示例：运行时自动增加进度
            if system.state.is_running {
                system.state.progress += 1;
                if system.state.progress > 100 {
                    system.state.progress = 0;
                }
            }
        }
    }
    update_ui_from_state();
}

#[cfg(not(target_os = "none"))]
/// 系统初始化
pub fn system_init() {
    unsafe {
        let mut system = System::new();
        system.set_temperature(25);
        system.set_progress(0);
        SYSTEM_STATE = Some(system);
    }
}

#[cfg(not(target_os = "none"))]
/// 处理 UI 任务
pub fn handle_ui_task() {
    unsafe {
        ui_task_handler();
    }
}
