/**
 * @file ui.h
 * @brief LVGL UI 层头文件
 * 
 * 职责：
 * - UI 控件创建
 * - 界面渲染
 * - 动画效果
 * 
 * 禁止：
 * - 暴露控件指针给外部
 * - 包含业务逻辑
 */

#ifndef UI_H
#define UI_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stdbool.h>
#include "lvgl.h"

/* ============================================
 * UI 初始化
 * ============================================ */

/**
 * @brief 初始化 UI 系统
 */
void ui_system_init(void);

/* ============================================
 * UI 更新接口（eBike 状态驱动）
 * ============================================ */

/**
 * @brief 更新速度显示
 * @param kmh 速度值 (km/h)
 */
void ui_update_speed(int32_t kmh);

/**
 * @brief 更新电量显示
 * @param percent 电量百分比 (0-100)
 */
void ui_update_battery(int32_t percent);

/**
 * @brief 更新档位显示
 * @param gear 档位 (1-3)
 */
void ui_update_gear(int32_t gear);

/**
 * @brief 更新行程里程
 * @param km 行程公里数
 */
void ui_update_trip(float km);

/**
 * @brief 更新总里程
 * @param km 总公里数
 */
void ui_update_odo(float km);

/**
 * @brief 更新温度显示
 * @param temperature 温度值
 */
void ui_update_temperature(int32_t temperature);

/* ============================================
 * LVGL 端口函数（需要在外部实现）
 * ============================================ */

/**
 * @brief LVGL 显示刷新回调
 * @param disp_drv 显示驱动对象
 * @param area 刷新区域
 * @param color_p 颜色缓冲区
 */
void disp_flush(lv_disp_drv_t *disp_drv, const lv_area_t *area, lv_color_t *color_p);

/**
 * @brief LVGL 触摸读取回调
 * @param indev_drv 输入驱动对象
 * @param data 输入数据
 */
void touchpad_read(lv_indev_drv_t *indev_drv, lv_indev_data_t *data);

#ifdef __cplusplus
}
#endif

#endif /* UI_H */
