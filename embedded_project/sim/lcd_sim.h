/**
 * @file lcd_sim.h
 * @brief LCD 模拟器头文件 - PC 端 SDL2 模拟
 * 
 * 在 PC 上模拟 LCD 显示，用于测试 UI 逻辑
 */

#ifndef LCD_SIM_H
#define LCD_SIM_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stdbool.h>

/* 模拟器配置 */
#define SIM_HOR_RES    240
#define SIM_VER_RES    320
#define SIM_SCALE      2       /* 显示缩放倍数 */

/* 初始化模拟器 */
int lcd_sim_init(void);

/* 模拟器主循环处理 */
void lcd_sim_handler(void);

/* 模拟器退出 */
void lcd_sim_exit(void);

/* 刷新屏幕（由 flush_cb 调用） */
void lcd_sim_flush(int32_t x1, int32_t y1, int32_t x2, int32_t y2, const uint16_t *data);

/* 获取按键状态（模拟触摸） */
bool lcd_sim_get_touch(int16_t *x, int16_t *y, bool *pressed);

/* 设置窗口标题 */
void lcd_sim_set_title(const char *title);

#ifdef __cplusplus
}
#endif

#endif /* LCD_SIM_H */
