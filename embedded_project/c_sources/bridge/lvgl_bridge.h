/**
 * @file lvgl_bridge.h
 * @brief LVGL C 桥接层头文件 - 用于 Rust FFI 调用
 * 
 * 此模块提供 LVGL 与 Rust 之间的双向调用接口
 */

#ifndef LVGL_BRIDGE_H
#define LVGL_BRIDGE_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stdbool.h>

// LVGL 显示缓冲配置
#define LVGL_DISP_HOR_RES 800
#define LVGL_DISP_VER_RES 480
#define LVGL_BUF_SIZE (LVGL_DISP_HOR_RES * LVGL_DISP_VER_RES / 10)

/**
 * @brief 初始化 LVGL 桥接层
 * 
 * 调用 lv_init() 并初始化显示和输入设备
 */
void lvgl_bridge_init(void);

/**
 * @brief LVGL tick 递增函数
 * @param tick_inc 增加的 tick 数（通常每次调用传入 1）
 */
void lvgl_bridge_tick_inc(uint32_t tick_inc);

/**
 * @brief LVGL 任务处理器
 * @return 下次调用前的等待时间（毫秒）
 */
uint32_t lvgl_bridge_task_handler(void);

/**
 * @brief 刷新显示缓冲区
 * @param x1 左上角 X 坐标
 * @param y1 左上角 Y 坐标
 * @param x2 右下角 X 坐标
 * @param y2 右下角 Y 坐标
 * @param color_p 颜色缓冲区指针
 */
void lvgl_bridge_flush(int32_t x1, int32_t y1, int32_t x2, int32_t y2, const lv_color_t * color_p);

/**
 * @brief 读取触摸输入
 * @param x 触摸点 X 坐标（输出参数）
 * @param y 触摸点 Y 坐标（输出参数）
 * @param pressed 是否按下（输出参数）
 * @return true 如果有新的触摸事件
 */
bool lvgl_bridge_touch_read(int32_t *x, int32_t *y, bool *pressed);

// E-Bike Demo UI 相关函数声明（由 SquareLine Studio 导出的代码提供）
void ui_init(void);
void ui_task_handler(void);

#ifdef __cplusplus
}
#endif

#endif /* LVGL_BRIDGE_H */
