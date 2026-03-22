/**
 * @file lvgl_port.c
 * @brief LVGL 端口层 - 显示和输入设备适配
 */

/* 仅在嵌入式目标下编译 */
#if defined(STM32F103xE) || defined(STM32F4) || defined(STM32F7)

#include "lvgl.h"
#include "lcd.h"
#include "lcd_dma.h"
#include <stdint.h>

/* ============================================
 * 显示驱动端口
 * ============================================ */

/**
 * @brief 显示刷新回调（LVGL → LCD）
 * @param disp_drv 显示驱动对象
 * @param area 刷新区域
 * @param color_p 颜色缓冲区指针
 * 
 * @note 这是性能关键点，建议使用 DMA 优化
 */
void disp_flush(lv_disp_drv_t *disp_drv, const lv_area_t *area, lv_color_t *color_p) {
    /* 计算刷新区域参数 */
    uint16_t x = area->x1;
    uint16_t y = area->y1;
    uint16_t w = area->x2 - area->x1 + 1;
    uint16_t h = area->y2 - area->y1 + 1;
    
    /* 使用 DMA 优化的位图绘制 */
    lcd_draw_bitmap_dma(x, y, w, h, (const uint16_t *)color_p);
    
    /* 通知 LVGL 刷新完成 */
    lv_disp_flush_ready(disp_drv);
}

/**
 * @brief 显示驱动初始化
 * @return 0 成功，非 0 失败
 */
int lvgl_disp_init(void) {
    /* 显示缓冲区（根据内存调整大小） */
    /* 行缓冲：LV_HOR_RES_MAX * 10 行 */
    #define BUF_ROWS  10
    static lv_color_t buf1[DISP_HOR_RES * BUF_ROWS];
    static lv_color_t buf2[DISP_HOR_RES * BUF_ROWS];
    
    /* 初始化显示缓冲区 */
    lv_disp_draw_buf_t draw_buf;
    lv_disp_draw_buf_init(&draw_buf, buf1, buf2, DISP_HOR_RES * BUF_ROWS);
    
    /* 初始化显示驱动 */
    static lv_disp_drv_t disp_drv;
    lv_disp_drv_init(&disp_drv);
    
    /* 设置回调和参数 */
    disp_drv.draw_buf = &draw_buf;
    disp_drv.flush_cb = disp_flush;
    disp_drv.hor_res = DISP_HOR_RES;
    disp_drv.ver_res = DISP_VER_RES;
    
    /* 可选：直接模式优化 */
    /* disp_drv.direct_mode = 1; */
    
    /* 注册显示驱动 */
    lv_disp_drv_register(&disp_drv);
    
    return 0;
}

/* ============================================
 * 输入设备端口（触摸）
 * ============================================ */

/* 触摸状态 */
static int16_t touch_x = -1;
static int16_t touch_y = -1;
static bool touch_pressed = false;

/**
 * @brief 更新触摸状态（由硬件驱动调用）
 * @param x X 坐标
 * @param y Y 坐标
 * @param pressed 是否按下
 */
void lvgl_touch_update(int16_t x, int16_t y, bool pressed) {
    touch_x = x;
    touch_y = y;
    touch_pressed = pressed;
}

/**
 * @brief 触摸读取回调（LVGL → 触摸驱动）
 * @param indev_drv 输入驱动对象
 * @param data 输入数据
 * 
 * @note 需要根据实际触摸硬件实现
 */
void touchpad_read(lv_indev_drv_t *indev_drv, lv_indev_data_t *data) {
    (void)indev_drv;
    
    /* TODO: 替换为实际触摸读取 */
    /* 示例：
    uint16_t raw_x, raw_y;
    uint8_t touch_state;
    
    if (touch_get_position(&raw_x, &raw_y, &touch_state)) {
        data->point.x = raw_x;
        data->point.y = raw_y;
        data->state = (touch_state == TOUCH_PRESSED) ? 
                      LV_INDEV_STATE_PR : LV_INDEV_STATE_REL;
    } else {
        data->state = LV_INDEV_STATE_REL;
    }
    */
    
    /* 使用模拟数据（测试用） */
    if (touch_pressed) {
        data->point.x = touch_x;
        data->point.y = touch_y;
        data->state = LV_INDEV_STATE_PR;
    } else {
        data->state = LV_INDEV_STATE_REL;
    }
}

/**
 * @brief 输入设备初始化
 * @return 0 成功，非 0 失败
 */
int lvgl_indev_init(void) {
    static lv_indev_drv_t indev_drv;
    
    /* 初始化输入驱动 */
    lv_indev_drv_init(&indev_drv);
    
    /* 设置类型和回调 */
    indev_drv.type = LV_INDEV_TYPE_POINTER;
    indev_drv.read_cb = touchpad_read;
    
    /* 注册输入驱动 */
    lv_indev_drv_register(&indev_drv);
    
    return 0;
}

/* ============================================
 * Tick 管理
 * ============================================ */

/**
 * @brief 更新 LVGL tick
 * @param ms 经过的毫秒数
 * 
 * @note 需要周期性调用（建议 1-10ms）
 */
void lvgl_tick_update(uint32_t ms) {
    lv_tick_inc(ms);
}

/* ============================================
 * LVGL 初始化入口
 * ============================================ */

/**
 * @brief 初始化 LVGL 所有组件
 * @return 0 成功，非 0 失败
 */
int lvgl_init_all(void) {
    /* 初始化 LVGL 核心 */
    lv_init();
    
    /* 初始化显示驱动 */
    if (lvgl_disp_init() != 0) {
        return -1;
    }

    /* 初始化输入设备（可选） */
    lvgl_indev_init();

    return 0;
}

#endif /* STM32F103xE || STM32F4 || STM32F7 */
