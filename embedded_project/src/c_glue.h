/**
 * @file c_glue.h
 * @brief C 胶水层头文件 - Rust 与 LVGL 之间的桥接
 * 
 * 职责：
 * - 提供 UI 操作接口给 Rust 调用
 * - 声明 Rust 回调函数供 LVGL 事件调用
 * - 不包含任何业务逻辑
 */

#ifndef C_GLUE_H
#define C_GLUE_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stdbool.h>

/* ============================================
 * UI 初始化接口
 * ============================================ */

/**
 * @brief 初始化 UI 系统
 * @note 必须在调用任何 ui_update_* 函数前调用
 */
void ui_init(void);

/**
 * @brief 状态驱动 UI 更新（推荐）
 * @param temperature 温度值
 * @param is_running 运行状态 (0/1)
 * @param progress 进度值 (0-100)
 */
void ui_update_state(int32_t temperature, int32_t is_running, int32_t progress);

/* ============================================
 * 单控件更新接口（仅在必要时使用）
 * ============================================ */

/**
 * @brief 设置标签文本
 * @param text 文本内容
 */
void ui_set_label(const char *text);

/**
 * @brief 设置进度条值
 * @param value 进度值 (0-100)
 */
void ui_set_progress(int32_t value);

/**
 * @brief 设置运行状态指示器
 * @param running 运行状态
 */
void ui_set_running_indicator(bool running);

/* ============================================
 * LVGL 任务处理
 * ============================================ */

/**
 * @brief 处理 LVGL 定时器任务
 * @return 下一个任务延迟（ms）
 */
int32_t ui_task_handler(void);

/* ============================================
 * Rust 回调函数声明（由 Rust 实现）
 * ============================================ */

/**
 * @brief 按钮点击事件回调
 * @note 由 LVGL 事件触发，调用 Rust 业务逻辑
 */
extern void rust_on_button_clicked(void);

/**
 * @brief 定时器回调（可选）
 * @note 用于周期性业务逻辑更新
 */
extern void rust_on_timer_tick(void);

#ifdef __cplusplus
}
#endif

#endif /* C_GLUE_H */
