/**
 * @file lvgl_bridge.c
 * @brief LVGL C 桥接层实现
 * 
 * 提供 LVGL 与 Rust 之间的双向调用接口
 */

#include "lvgl_bridge.h"
#include "lvgl/lvgl.h"

// 显示缓冲
static lv_color_t buf1[LVGL_BUF_SIZE];
static lv_color_t buf2[LVGL_BUF_SIZE];

// 显示驱动
static lv_display_t* disp_drv = NULL;

// 输入驱动
static lv_indev_t* indev_drv = NULL;

// 触摸状态
static int32_t touch_x = 0;
static int32_t touch_y = 0;
static bool touch_pressed = false;

/**
 * @brief 显示刷新回调
 */
static void disp_flush_cb(lv_display_t* disp, const lv_area_t* area, uint8_t* px_map) {
    // TODO: 在这里实现实际的 LCD 刷新
    // 对于 STM32，可以使用 DMA2D 硬件加速
    // 对于模拟器，直接复制到 framebuffer
    
    lv_display_flush_ready(disp);
}

/**
 * @brief 触摸读取回调
 */
static void touch_read_cb(lv_indev_t* indev, lv_indev_data_t* data) {
    data->point.x = touch_x;
    data->point.y = touch_y;
    data->state = touch_pressed ? LV_INDEV_STATE_PRESSED : LV_INDEV_STATE_RELEASED;
}

void lvgl_bridge_init(void) {
    // 初始化 LVGL
    lv_init();
    
    // 初始化显示驱动
    disp_drv = lv_display_create(LVGL_DISP_HOR_RES, LVGL_DISP_VER_RES);
    lv_display_set_flush_cb(disp_drv, disp_flush_cb);
    lv_display_set_buffers(disp_drv, buf1, buf2, sizeof(buf1), LV_DISPLAY_RENDER_MODE_PARTIAL);
    
    // 初始化输入驱动
    indev_drv = lv_indev_create();
    lv_indev_set_type(indev_drv, LV_INDEV_TYPE_POINTER);
    lv_indev_set_read_cb(indev_drv, touch_read_cb);
    
    // 初始化 UI（SquareLine Studio 导出的代码）
    ui_init();
    
    // 设置默认 tick 间隔（5ms）
    lv_tick_inc(5);
}

void lvgl_bridge_tick_inc(uint32_t tick_inc) {
    lv_tick_inc(tick_inc);
}

uint32_t lvgl_bridge_task_handler(void) {
    // 处理 UI 任务
    ui_task_handler();
    
    // 处理 LVGL 任务
    return lv_timer_handler();
}

void lvgl_bridge_flush(int32_t x1, int32_t y1, int32_t x2, int32_t y2, const lv_color_t* color_p) {
    // 此函数用于模拟器模式，实际硬件使用 disp_flush_cb
    lv_area_t area;
    area.x1 = x1;
    area.y1 = y1;
    area.x2 = x2;
    area.y3 = y2;
    
    // TODO: 实现实际的 LCD 刷新
    (void)color_p;
}

bool lvgl_bridge_touch_read(int32_t* x, int32_t* y, bool* pressed) {
    *x = touch_x;
    *y = touch_y;
    *pressed = touch_pressed;
    return true;
}

/**
 * @brief 设置触摸状态（由外部调用）
 */
void lvgl_bridge_set_touch(int32_t x, int32_t y, bool pressed) {
    touch_x = x;
    touch_y = y;
    touch_pressed = pressed;
}
