/**
 * @file lvgl_port.h
 * @brief LVGL 端口层头文件
 */

#ifndef LVGL_PORT_H
#define LVGL_PORT_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stdbool.h>

/**
 * @brief 初始化 LVGL 所有组件
 * @return 0 成功，非 0 失败
 */
int lvgl_init_all(void);

/**
 * @brief 更新 LVGL tick
 * @param ms 经过的毫秒数
 */
void lvgl_tick_update(uint32_t ms);

/**
 * @brief 处理 LVGL 定时器任务
 * @return 下一个任务延迟（ms），-1=无任务
 */
int32_t lvgl_task_handler(void);

/**
 * @brief 更新触摸状态
 * @param x X 坐标
 * @param y Y 坐标
 * @param pressed 是否按下
 */
void lvgl_touch_update(int16_t x, int16_t y, bool pressed);

#ifdef __cplusplus
}
#endif

#endif /* LVGL_PORT_H */
