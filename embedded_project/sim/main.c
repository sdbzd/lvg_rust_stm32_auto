/**
 * @file main.c
 * @brief PC 端模拟器主入口
 *
 * 编译方法:
 * Windows (MSYS2):
 *   gcc -o sim.exe main.c lcd_sim.c -lSDL2 -I. -I../src -I../vendor -O2
 *
 * Linux:
 *   gcc -o sim main.c lcd_sim.c `pkg-config --cflags --libs sdl2` -I. -I../src -I../vendor -O2
 */

#include <stdio.h>
#include <stdint.h>
#include <stdbool.h>

/* LVGL */
#include "lvgl.h"

/* LVGL Demos */
#include "lv_demos.h"

/* 模拟器 */
#include "lcd_sim.h"

/* LVGL tick 计时器 */
static uint32_t last_tick = 0;

/* 显示刷新回调 */
static void disp_flush_sim(lv_display_t *disp, const lv_area_t *area, uint8_t *px_map) {
    lcd_sim_flush(area->x1, area->y1, area->x2, area->y2, (const uint16_t *)px_map);
    lv_display_flush_ready(disp);
}

/* 触摸读取回调 */
static void touchpad_read_sim(lv_indev_t *indev, lv_indev_data_t *data) {
    (void)indev;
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

/**
 * @brief 获取系统时间（毫秒）
 */
static uint32_t get_millis(void) {
    return SDL_GetTicks();
}

/**
 * @brief 更新 LVGL tick
 */
static void update_lvgl_tick(void) {
    uint32_t current = get_millis();
    if (current - last_tick >= 5) {
        lv_tick_inc(5);
        last_tick = current;
    }
}

/**
 * @brief 主函数
 */
int main(int argc, char *argv[]) {
    printf("===========================================\n");
    printf("  STM32 + LVGL + Rust Simulator\n");
    printf("  LVGL Widgets Demo (v9)\n");
    printf("===========================================\n\n");

    /* 1. 初始化模拟器 */
    if (lcd_sim_init() != 0) {
        fprintf(stderr, "Failed to initialize LCD simulator\n");
        return -1;
    }

    /* 2. 初始化 LVGL */
    lv_init();

    /* 初始化显示驱动（使用模拟器后端） */
    lv_display_t *disp = lv_display_create(SIM_HOR_RES, SIM_VER_RES);
    static lv_color_t buf1[SIM_HOR_RES * 10];
    static lv_color_t buf2[SIM_HOR_RES * 10];
    lv_display_set_buffers(disp, buf1, buf2, sizeof(buf1), LV_DISPLAY_RENDER_MODE_PARTIAL);
    lv_display_set_flush_cb(disp, disp_flush_sim);

    /* 初始化输入设备（使用模拟器鼠标） */
    lv_indev_t *indev = lv_indev_create();
    lv_indev_set_type(indev, LV_INDEV_TYPE_POINTER);
    lv_indev_set_read_cb(indev, touchpad_read_sim);

    /* 3. 启动 LVGL Widgets Demo */
    printf("Starting LVGL Widgets Demo...\n");
    lv_demo_widgets();

    /* 设置窗口标题 */
    lcd_sim_set_title("LVGL Widgets Demo - Mouse click to interact");

    printf("\nSimulator started!\n");
    printf("Press ESC to exit\n\n");

    /* 4. 主循环 */
    while (lcd_sim_is_running()) {
        /* 处理 SDL 事件 */
        lcd_sim_handler();

        /* 更新 LVGL tick */
        update_lvgl_tick();

        /* 处理 LVGL 任务 */
        lv_timer_handler();

        /* 延时控制帧率 */
        SDL_Delay(5);
    }

    /* 5. 清理 */
    lcd_sim_exit();

    printf("\nSimulator exited.\n");
    return 0;
}
