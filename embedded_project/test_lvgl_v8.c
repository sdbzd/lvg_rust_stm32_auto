/**
 * @file test_lvgl_v8.c
 * @brief LVGL v8 测试程序
 */

#include <stdio.h>
#include <stdint.h>
#include <stdbool.h>

/* LVGL v8 */
#include "lvgl.h"

/* LVGL Demos */
#include "lv_demos.h"

int main(void) {
    printf("===========================================\n");
    printf("  LVGL v8.3 Test\n");
    printf("===========================================\n\n");

    /* 初始化 LVGL */
    lv_init();
    printf("LVGL v8 initialized!\n");

    /* 创建显示 */
    static lv_disp_draw_buf_t draw_buf;
    static lv_color_t buf1[800 * 100];
    static lv_color_t buf2[800 * 100];
    lv_disp_draw_buf_init(&draw_buf, buf1, buf2, 800 * 100);

    static lv_disp_drv_t disp_drv;
    lv_disp_drv_init(&disp_drv);
    disp_drv.draw_buf = &draw_buf;
    disp_drv.hor_res = 800;
    disp_drv.ver_res = 600;
    disp_drv.flush_cb = NULL;  /* 无实际显示 */
    lv_disp_drv_register(&disp_drv);
    printf("Display created!\n");

    /* 创建一个按钮 */
    lv_obj_t *btn = lv_btn_create(lv_scr_act());
    lv_obj_set_pos(btn, 100, 100);
    lv_obj_set_size(btn, 200, 50);
    printf("Button created!\n");

    /* 创建按钮标签 */
    lv_obj_t *label = lv_label_create(btn);
    lv_label_set_text(label, "Hello LVGL v8!");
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
