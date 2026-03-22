/**
 * @file lcd_dma.c
 * @brief LCD DMA 传输优化
 */

/* 仅在嵌入式目标下编译 */
#if defined(STM32F103xE) || defined(STM32F4) || defined(STM32F7)

#include "lcd.h"
#include <stdint.h>
#include <stdbool.h>

/* ============================================
 * 配置选项
 * ============================================ */

/* 启用 DMA 传输 */
#define LCD_USE_DMA           1

/* 启用双缓冲 */
#define LCD_USE_DOUBLE_BUFFER 0

/* DMA 缓冲区大小（行数） */
#define DMA_BUF_ROWS          16

/* ============================================
 * DMA 缓冲区
 * ============================================ */

#if LCD_USE_DMA
/* DMA 传输缓冲区（对齐到 32 字节） */
static uint16_t dma_buf[DISP_HOR_RES * DMA_BUF_ROWS] __attribute__((aligned(32)));

/* DMA 传输完成标志 */
static volatile bool dma_transfer_complete = true;

/* 当前 DMA 传输状态 */
static volatile bool dma_busy = false;
#endif

/* ============================================
 * DMA 初始化
 * ============================================ */

#if LCD_USE_DMA
/**
 * @brief 初始化 DMA 用于 LCD 传输
 */
static void lcd_dma_init(void) {
    /* 
     * TODO: 根据实际硬件配置 DMA
     * 以下是 STM32F103 DMA2 Stream0 配置示例：
     */
    
    /* 使能 DMA 时钟 */
    /* RCC->AHB1ENR |= RCC_AHB1ENR_DMA2EN; */
    
    /* 配置 DMA 流 */
    /* DMA2_Stream0->CR = 0; */
    /* DMA2_Stream0->CR = DMA_SxCR_DIR_M2P |     存储器到外设 */
    /*                  DMA_SxCR_CIRC_DISABLE |   非循环模式 */
    /*                  DMA_SxCR_PINC_DISABLE |   外设地址不增加 */
    /*                  DMA_SxCR_MINC_ENABLE |    存储器地址增加 */
    /*                  DMA_SxCR_PSIZE_16BIT |    外设 16 位 */
    /*                  DMA_SxCR_MSIZE_16BIT |    存储器 16 位 */
    /*                  DMA_SxCR_PRIORITY_HIGH;   高优先级 */
    
    /* 配置外设地址（FSMC） */
    /* DMA2_Stream0->PAR = (uint32_t)&LCD_DAT_ADDR; */
    
    /* 配置中断 */
    /* DMA2_Stream0->FCR |= DMA_SxFCR_DMDIS;  禁用直接模式 */
    /* DMA2_Stream0->CR |= DMA_SxCR_TCIE;     启用传输完成中断 */
    
    /* 使能 DMA 流 */
    /* DMA2_Stream0->CR |= DMA_SxCR_EN; */
}

/**
 * @brief 使用 DMA 传输数据
 * @param data 数据指针
 * @param len 数据长度
 */
static void lcd_dma_transfer(const uint16_t *data, uint32_t len) {
    /* 等待之前的传输完成 */
    while (dma_busy);
    
    /* 复制数据到 DMA 缓冲区 */
    for (uint32_t i = 0; i < len; i++) {
        dma_buf[i] = data[i];
    }
    
    /* 配置 DMA 传输长度 */
    /* DMA2_Stream0->NDTR = len; */
    
    /* 配置内存地址 */
    /* DMA2_Stream0->M0AR = (uint32_t)dma_buf; */
    
    /* 启动传输 */
    dma_busy = true;
    /* DMA2_Stream0->CR |= DMA_SxCR_EN; */
    
    /* 等待传输完成（非阻塞模式下可移除） */
    while (dma_busy);
}

/**
 * @brief DMA 传输完成中断处理
 */
void DMA2_Stream0_IRQHandler(void) {
    /* 检查传输完成标志 */
    /* if (DMA2_Stream0->ISR & DMA_ISR_TCIF0) { */
    /*     DMA2_Stream0->IFCR = DMA_IFCR_CTCIF0;  清除标志 */
    /*     dma_busy = false; */
    /* } */
}
#else
/* 不使用 DMA 时的空实现 */
static void lcd_dma_init(void) {}
#endif

/* ============================================
 * 双缓冲支持
 * ============================================ */

#if LCD_USE_DOUBLE_BUFFER
/* 双缓冲区 */
static uint16_t lcd_buf[2][DISP_HOR_RES * DMA_BUF_ROWS];
static uint8_t current_buf = 0;

/**
 * @brief 获取当前写入缓冲区
 */
static uint16_t* lcd_get_write_buf(void) {
    return lcd_buf[current_buf];
}

/**
 * @brief 切换缓冲区并刷新
 */
static void lcd_swap_and_flush(void) {
    /* 切换缓冲区 */
    current_buf = 1 - current_buf;
    
    /* 刷新另一个缓冲区到 LCD */
    /* 由 DMA 或 CPU 完成 */
}
#endif

/* ============================================
 * 优化的数据传输接口
 * ============================================ */

/**
 * @brief 使用 DMA 批量写入数据
 * @param data 数据指针
 * @param len 数据长度
 */
void lcd_write_data_bulk_dma(const uint16_t *data, uint32_t len) {
#if LCD_USE_DMA
    lcd_dma_transfer(data, len);
#else
    /* 回退到 CPU 传输 */
    lcd_write_data_bulk(data, len);
#endif
}

/**
 * @brief 带 DMA 优化的位图绘制
 * @param x 起始 X 坐标
 * @param y 起始 Y 坐标
 * @param w 宽度
 * @param h 高度
 * @param data 像素数据
 */
void lcd_draw_bitmap_dma(uint16_t x, uint16_t y, uint16_t w, uint16_t h, const uint16_t *data) {
    if (x >= DISP_HOR_RES || y >= DISP_VER_RES) {
        return;
    }
    
    /* 裁剪 */
    if (x + w > DISP_HOR_RES) w = DISP_HOR_RES - x;
    if (y + h > DISP_VER_RES) h = DISP_VER_RES - y;
    
    /* 设置显示窗口 */
    lcd_set_window(x, y, x + w - 1, y + h - 1);
    
    /* 使用 DMA 传输 */
#if LCD_USE_DMA
    lcd_dma_transfer(data, (uint32_t)w * h);
#else
    lcd_write_data_bulk(data, (uint32_t)w * h);
#endif
}

/* ============================================
 * 初始化接口
 * ============================================ */

/**
 * @brief 初始化 LCD DMA 系统
 * @note 在 lcd_init() 后调用
 */
void lcd_dma_system_init(void) {
#if LCD_USE_DMA
    lcd_dma_init();
#endif
}

/**
 * @brief 等待 DMA 传输完成
 */
void lcd_dma_wait_complete(void) {
#if LCD_USE_DMA
    while (dma_busy);
#endif
}

/**
 * @brief 检查 DMA 是否空闲
 * @return true=空闲，false=忙
 */
bool lcd_dma_is_idle(void) {
#if LCD_USE_DMA
    return !dma_busy;
#else
    return true;
#endif
}

#endif /* STM32F103xE || STM32F4 || STM32F7 */
