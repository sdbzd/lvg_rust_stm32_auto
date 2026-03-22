/**
 * @file lcd_dma.h
 * @brief LCD DMA 传输优化头文件
 */

#ifndef LCD_DMA_H
#define LCD_DMA_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stdbool.h>
#include "lcd.h"

/**
 * @brief 初始化 LCD DMA 系统
 * @note 在 lcd_init() 后调用
 */
void lcd_dma_system_init(void);

/**
 * @brief 等待 DMA 传输完成
 */
void lcd_dma_wait_complete(void);

/**
 * @brief 检查 DMA 是否空闲
 * @return true=空闲，false=忙
 */
bool lcd_dma_is_idle(void);

/**
 * @brief 使用 DMA 批量写入数据
 * @param data 数据指针
 * @param len 数据长度
 */
void lcd_write_data_bulk_dma(const uint16_t *data, uint32_t len);

/**
 * @brief 带 DMA 优化的位图绘制
 * @param x 起始 X 坐标
 * @param y 起始 Y 坐标
 * @param w 宽度
 * @param h 高度
 * @param data 像素数据
 */
void lcd_draw_bitmap_dma(uint16_t x, uint16_t y, uint16_t w, uint16_t h, const uint16_t *data);

#ifdef __cplusplus
}
#endif

#endif /* LCD_DMA_H */
