/**
 * @file main_lvgl_demo.c
 * @brief E-Bike Demo PC 模拟器
 * 
 * 仿 lvgl_ebike_demo_base 风格的 UI Demo
 * 包含三个标签页：
 * 1. Profile - 用户资料（速度、电量、里程）
 * 2. Analytics - 数据分析（图表、统计）
 * 3. Shop - 在线商店（商品列表）
 */

#include <stdio.h>
#include <stdint.h>
#include <stdbool.h>

/* LVGL v8 */
#include "lvgl.h"

/* E-Bike Demo */
#include "lv_demo_ebike.h"

/* 模拟器 */
#include "lcd_sim.h"

/* 显示刷新回调 */
static void disp_flush_cb(lv_disp_drv_t *disp_drv, const lv_area_t *area, lv_color_t *color_p) {
    lcd_sim_flush(area->x1, area->y1, area->x2, area->y2, (const uint16_t *)color_p);
    lv_disp_flush_ready(disp_drv);
}

/* 触摸读取回调 */
static void touchpad_read_cb(lv_indev_drv_t *indev_drv, lv_indev_data_t *data) {
    (void)indev_drv;
    int16_t x, y;
    bool pressed;
    if (lcd_sim_get_touch(&x, &y, &pressed)) {
        data->point.x = x;
        data->point.y = y;
        data->state = pressed ? LV_INDEV_STATE_PRESSED : LV_INDEV_STATE_RELEASED;
    } else {
        data->state = LV_INDEV_STATE_RELEASED;
    }
}

int main(int argc, char *argv[]) {
    printf("===========================================\n");
    printf("  LVGL v8 Widgets Demo - PC Simulator\n");
    printf("  From lvgl_ebike_demo_base\n");
    printf("===========================================\n\n");

    /* 1. 初始化模拟器 */
    if (lcd_sim_init() != 0) {
        fprintf(stderr, "Failed to initialize LCD simulator\n");
        return -1;
    }

    /* 2. 初始化 LVGL */
    lv_init();

    /* 3. 初始化显示驱动 */
    static lv_disp_draw_buf_t draw_buf;
    static lv_color_t buf1[SIM_HOR_RES * 100];
    static lv_color_t buf2[SIM_HOR_RES * 100];
    lv_disp_draw_buf_init(&draw_buf, buf1, buf2, SIM_HOR_RES * 100);

    static lv_disp_drv_t disp_drv;
    lv_disp_drv_init(&disp_drv);
    disp_drv.draw_buf = &draw_buf;
    disp_drv.hor_res = SIM_HOR_RES;
    disp_drv.ver_res = SIM_VER_RES;
    disp_drv.flush_cb = disp_flush_cb;
    lv_disp_drv_register(&disp_drv);

    /* 4. 初始化输入设备 */
    static lv_indev_drv_t indev_drv;
    lv_indev_drv_init(&indev_drv);
    indev_drv.type = LV_INDEV_TYPE_POINTER;
    indev_drv.read_cb = touchpad_read_cb;
    lv_indev_drv_register(&indev_drv);

    /* 5. 启动 E-Bike Demo */
    printf("Starting E-Bike Demo...\n");
    printf("Features:\n");
    printf("  - Profile Tab (电量/速度/里程)\n");
    printf("  - Analytics Tab (图表统计)\n");
    printf("  - Shop Tab (在线商店)\n");
    printf("\n");
    printf("Controls:\n");
    printf("  - Mouse: Click and drag sliders\n");
    printf("  - ESC: Exit\n");
    printf("\n");

    lv_demo_ebike();

    lcd_sim_set_title("E-Bike Demo - LVGL v8");

    /* 6. 主循环 */
    while (lcd_sim_is_running()) {
        lcd_sim_handler();
        lv_timer_handler();
        SDL_Delay(5);
    }

    /* 7. 清理 */
    lcd_sim_exit();
    printf("\nDemo exited.\n");

    return 0;
}
