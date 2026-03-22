/**
 * @file c_glue.c
 * @brief C 胶水层实现 - Rust 与 LVGL 之间的桥接
 */

/* 仅在嵌入式目标下编译 */
#if defined(STM32F103xE) || defined(STM32F4) || defined(STM32F7)

#include "c_glue.h"
#include "ui.h"
#include "lvgl_port.h"

/* ============================================
 * UI 初始化实现
 * ============================================ */

void ui_init(void) {
    /* 初始化 LVGL */
    lvgl_init_all();
    
    /* 初始化 UI 界面 */
    ui_system_init();
}

/* ============================================
 * 状态驱动 UI 更新实现
 * ============================================ */

void ui_update_state(int32_t temperature, int32_t is_running, int32_t progress) {
    /* 更新温度显示 */
    ui_update_temperature(temperature);
    
    /* 更新运行状态指示器 */
    ui_update_running(is_running != 0);
    
    /* 更新进度条 */
    ui_update_progress(progress);
}

/* ============================================
 * 单控件更新接口实现
 * ============================================ */

void ui_set_label(const char *text) {
    ui_set_label_text(text);
}

void ui_set_progress(int32_t value) {
    ui_update_progress(value);
}

void ui_set_running_indicator(bool running) {
    ui_update_running(running);
}

/* ============================================
 * LVGL 任务处理
 * ============================================ */

/**
 * @brief 处理 LVGL 定时器任务
 * @return 下一个任务延迟（ms）
 */
int32_t ui_task_handler(void) {
    return lv_timer_handler();
}

/* ============================================
 * Rust 回调函数（弱定义）
 * ============================================ */

__attribute__((weak))
void rust_on_button_clicked(void) {
    /* 默认空实现 */
}

__attribute__((weak))
void rust_on_timer_tick(void) {
    /* 默认空实现 */
}

#endif /* STM32F103xE || STM32F4 || STM32F7 */
