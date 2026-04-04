//! Rust 业务逻辑层 - 状态机与数据处理
//!
//! 本模块负责：
//! - 系统状态管理
//! - 业务逻辑
//! - AI 逻辑（预留）
//! - 数据处理

/// 系统状态结构（eBike）
#[derive(Debug, Clone, Copy)]
pub struct UiState {
    /// 速度 (km/h)
    pub speed: i32,
    /// 电量百分比 (0-100)
    pub battery: i32,
    /// 档位 (1-3)
    pub gear: i32,
    /// 行程 (km)
    pub trip_km: f32,
    /// 总里程 (km)
    pub odo_km: f32,
    /// 温度 (°C)
    pub temperature: i32,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            speed: 0,
            battery: 100,
            gear: 1,
            trip_km: 0.0,
            odo_km: 0.0,
            temperature: 25,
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
                speed: 0,
                battery: 100,
                gear: 1,
                trip_km: 0.0,
                odo_km: 0.0,
                temperature: 25,
            },
        }
    }

    /// 获取当前状态
    pub fn get_state(&self) -> UiState {
        self.state
    }

    pub fn set_speed(&mut self, speed: i32) {
        self.state.speed = speed.clamp(0, 99);
    }

    pub fn set_battery(&mut self, percent: i32) {
        self.state.battery = percent.clamp(0, 100);
    }

    pub fn set_gear(&mut self, gear: i32) {
        self.state.gear = gear.clamp(1, 3);
    }

    pub fn set_trip_km(&mut self, km: f32) {
        self.state.trip_km = if km < 0.0 { 0.0 } else { km };
    }

    pub fn set_odo_km(&mut self, km: f32) {
        self.state.odo_km = if km < 0.0 { 0.0 } else { km };
    }

    pub fn set_temperature(&mut self, temp: i32) {
        self.state.temperature = temp;
    }

    /// 按键事件（示例：切换档位）
    pub fn on_button_clicked(&mut self) {
        let next = if self.state.gear >= 3 { 1 } else { self.state.gear + 1 };
        self.state.gear = next;
    }
}

/* ============================================
 * C 接口声明（FFI）
 * ============================================ */

extern "C" {
    /// UI 初始化
    fn ui_system_init();

    fn ui_update_speed(kmh: i32);
    fn ui_update_battery(percent: i32);
    fn ui_update_gear(gear: i32);
    fn ui_update_trip(km: f32);
    fn ui_update_odo(km: f32);
    fn ui_update_temperature(temp: i32);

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
            ui_update_speed(state.speed);
            ui_update_battery(state.battery);
            ui_update_gear(state.gear);
            ui_update_trip(state.trip_km);
            ui_update_odo(state.odo_km);
            ui_update_temperature(state.temperature);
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
    // 周期性业务逻辑示例：速度/里程模拟
    cortex_m::interrupt::free(|cs| {
        let mut system = SYSTEM_STATE.borrow(cs).borrow_mut();

        let speed = (system.state.speed + 1) % 100;
        system.state.speed = speed;
        system.state.trip_km += 0.05;
        system.state.odo_km += 0.05;
        if system.state.trip_km > 999.9 {
            system.state.trip_km = 0.0;
        }
        if system.state.odo_km > 9999.9 {
            system.state.odo_km = 0.0;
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
        system.set_speed(0);
        system.set_battery(100);
        system.set_gear(1);
        system.set_trip_km(0.0);
        system.set_odo_km(0.0);
        system.set_temperature(25);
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
            ui_update_speed(state.speed);
            ui_update_battery(state.battery);
            ui_update_gear(state.gear);
            ui_update_trip(state.trip_km);
            ui_update_odo(state.odo_km);
            ui_update_temperature(state.temperature);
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
            let speed = (system.state.speed + 1) % 100;
            system.state.speed = speed;
            system.state.trip_km += 0.05;
            system.state.odo_km += 0.05;
            if system.state.trip_km > 999.9 {
                system.state.trip_km = 0.0;
            }
            if system.state.odo_km > 9999.9 {
                system.state.odo_km = 0.0;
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
        system.set_speed(0);
        system.set_battery(100);
        system.set_gear(1);
        system.set_trip_km(0.0);
        system.set_odo_km(0.0);
        system.set_temperature(25);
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
