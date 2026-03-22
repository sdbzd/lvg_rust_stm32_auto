/**
 * @file lcd.h
 * @brief LCD 驱动头文件 - FSMC 并口驱动
 * 
 * 职责：
 * - LCD 初始化
 * - 像素绘制
 * - 位图传输（高性能）
 * 
 * 硬件要求：
 * - STM32 FSMC/FMC 接口
 * - RGB565 格式（16 位颜色）
 * - 支持 8080 并口时序
 */

#ifndef LCD_H
#define LCD_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stdbool.h>

/* ============================================
 * 显示分辨率配置
 * ============================================ */

/* 根据实际 LCD 修改 */
#ifndef DISP_HOR_RES
#define DISP_HOR_RES    240
#endif

#ifndef DISP_VER_RES
#define DISP_VER_RES    320
#endif

/* ============================================
 * 颜色定义（RGB565）
 * ============================================ */

#define LCD_COLOR_BLACK     0x0000
#define LCD_COLOR_WHITE     0xFFFF
#define LCD_COLOR_RED       0xF800
#define LCD_COLOR_GREEN     0x07E0
#define LCD_COLOR_BLUE      0x001F
#define LCD_COLOR_YELLOW    0xFFE0
#define LCD_COLOR_CYAN      0x07FF
#define LCD_COLOR_MAGENTA   0xF81F
#define LCD_COLOR_GRAY      0x8410

/* ============================================
 * LCD 初始化
 * ============================================ */

/**
 * @brief 初始化 LCD 显示器
 * @return 0 成功，非 0 失败
 */
int lcd_init(void);

/**
 * @brief 清屏
 * @param color 背景颜色（RGB565）
 */
void lcd_clear(uint16_t color);

/**
 * @brief 设置显示区域
 * @param x1 左上角 X
 * @param y1 左上角 Y
 * @param x2 右下角 X
 * @param y2 右下角 Y
 */
void lcd_set_window(uint16_t x1, uint16_t y1, uint16_t x2, uint16_t y2);

/* ============================================
 * 绘图函数
 * ============================================ */

/**
 * @brief 绘制单个像素
 * @param x X 坐标
 * @param y Y 坐标
 * @param color 颜色（RGB565）
 */
void lcd_draw_pixel(uint16_t x, uint16_t y, uint16_t color);

/**
 * @brief 绘制位图（高性能，使用 DMA）
 * @param x 起始 X 坐标
 * @param y 起始 Y 坐标
 * @param w 宽度
 * @param h 高度
 * @param data 像素数据（RGB565）
 */
void lcd_draw_bitmap(uint16_t x, uint16_t y, uint16_t w, uint16_t h, const uint16_t *data);

/**
 * @brief 绘制水平线
 * @param x 起始 X
 * @param y Y 坐标
 * @param w 长度
 * @param color 颜色
 */
void lcd_draw_hline(uint16_t x, uint16_t y, uint16_t w, uint16_t color);

/**
 * @brief 绘制垂直线
 * @param x X 坐标
 * @param y 起始 Y
 * @param h 长度
 * @param color 颜色
 */
void lcd_draw_vline(uint16_t x, uint16_t y, uint16_t h, uint16_t color);

/**
 * @brief 绘制矩形（空心）
 * @param x 左上角 X
 * @param y 左上角 Y
 * @param w 宽度
 * @param h 高度
 * @param color 颜色
 */
void lcd_draw_rect(uint16_t x, uint16_t y, uint16_t w, uint16_t h, uint16_t color);

/**
 * @brief 绘制填充矩形
 * @param x 左上角 X
 * @param y 左上角 Y
 * @param w 宽度
 * @param h 高度
 * @param color 颜色
 */
void lcd_fill_rect(uint16_t x, uint16_t y, uint16_t w, uint16_t h, uint16_t color);

/* ============================================
 * 硬件抽象层（需要 BSP 实现）
 * ============================================ */

/**
 * @brief LCD 复位
 */
void lcd_hw_reset(void);

/**
 * @brief 写入命令
 * @param cmd 命令字节
 */
void lcd_write_cmd(uint16_t cmd);

/**
 * @brief 写入数据
 * @param data 数据字节
 */
void lcd_write_data(uint16_t data);

/**
 * @brief 写入数据块（高性能）
 * @param data 数据指针
 * @param len 数据长度
 */
void lcd_write_data_bulk(const uint16_t *data, uint32_t len);

/**
 * @brief 背光控制
 * @param brightness 亮度 (0-100)
 */
void lcd_set_backlight(uint8_t brightness);

#ifdef __cplusplus
}
#endif

#endif /* LCD_H */
