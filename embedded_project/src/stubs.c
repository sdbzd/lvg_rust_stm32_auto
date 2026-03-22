/**
 * @file stubs.c
 * @brief PC 模拟测试存根实现
 *
 * 在非嵌入式目标下提供空函数实现
 * 或者在使用存根模式时提供空实现
 */

/* 始终编译存根函数，以便在没有硬件的情况下链接 */

#include <stdint.h>
#include <stdbool.h>

/* UI 存根函数 */
void ui_init(void) {}

void ui_update_state(int32_t temperature, int32_t is_running, int32_t progress) {
    (void)temperature;
    (void)is_running;
    (void)progress;
}

void ui_set_label(const char *text) {
    (void)text;
}

void ui_set_progress(int32_t value) {
    (void)value;
}

void ui_set_running_indicator(bool running) {
    (void)running;
}

int32_t ui_task_handler(void) {
    return 0;
}

/* LCD 存根函数 */
int lcd_init(void) {
    return 0;
}

void lcd_clear(uint16_t color) {
    (void)color;
}

void lcd_set_window(uint16_t x1, uint16_t y1, uint16_t x2, uint16_t y2) {
    (void)x1; (void)y1; (void)x2; (void)y2;
}

void lcd_draw_pixel(uint16_t x, uint16_t y, uint16_t color) {
    (void)x; (void)y; (void)color;
}

void lcd_draw_bitmap(uint16_t x, uint16_t y, uint16_t w, uint16_t h, const uint16_t *data) {
    (void)x; (void)y; (void)w; (void)h; (void)data;
}

void lcd_dma_system_init(void) {}

/* LVGL 存根函数 */
void lv_tick_inc(uint32_t tick_period) {
    (void)tick_period;
}
