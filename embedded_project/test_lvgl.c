/**
 * @file test_lvgl.c
 * @brief 简单的 LVGL 测试程序 - 仅验证编译
 */

#include <stdio.h>
#include <stdint.h>
#include <stdbool.h>

/* LVGL */
#include "lvgl.h"

/* 简单的帧缓冲区 */
static uint8_t framebuffer[800 * 600 * 4];

/* 显示刷新回调 */
static void disp_flush_cb(lv_display_t *disp, const lv_area_t *area, uint8_t *px_map) {
    printf("Flush: x1=%d y1=%d x2=%d y2=%d\n", area->x1, area->y1, area->x2, area->y2);
    lv_display_flush_ready(disp);
}

int main(void) {
    printf("===========================================\n");
    printf("  LVGL v9 Test\n");
    printf("===========================================\n\n");

    /* 初始化 LVGL */
    lv_init();
    printf("LVGL initialized!\n");

    /* 创建显示 */
    lv_display_t *disp = lv_display_create(800, 600);
    static lv_color_t buf[800 * 100];
    lv_display_set_buffers(disp, buf, NULL, sizeof(buf), LV_DISPLAY_RENDER_MODE_PARTIAL);
    lv_display_set_flush_cb(disp, disp_flush_cb);
    printf("Display created!\n");

    /* 创建一个按钮 */
    lv_obj_t *btn = lv_btn_create(lv_screen_active());
    lv_obj_set_pos(btn, 100, 100);
    lv_obj_set_size(btn, 200, 50);
    printf("Button created!\n");

    /* 创建按钮标签 */
    lv_obj_t *label = lv_label_create(btn);
    lv_label_set_text(label, "Hello LVGL v9!");
    lv_obj_center(label);
    printf("Label created!\n");

    /* 测试 demo */
    #if LV_USE_DEMO_WIDGETS
    printf("Starting Widgets Demo...\n");
    lv_demo_widgets();
    printf("Widgets Demo started!\n");
    #else
    printf("Widgets Demo not enabled\n");
    #endif

    printf("\n===========================================\n");
    printf("  Test Complete!\n");
    printf("===========================================\n");

    return 0;
}
