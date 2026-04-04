/**
 * @file ui.c
 * @brief LVGL UI 层实现
 */

/* 仅在嵌入式目标下编译 */
#if defined(STM32F103xE) || defined(STM32F4) || defined(STM32F7)

#include "ui.h"
#include "lvgl_port.h"
#include <string.h>

/* ============================================
 * 静态 UI 对象引用（不暴露给外部）
 * ============================================ */

static lv_obj_t *main_screen = NULL;
static lv_obj_t *speed_label = NULL;
static lv_obj_t *speed_unit_label = NULL;
static lv_obj_t *battery_label = NULL;
static lv_obj_t *gear_label = NULL;
static lv_obj_t *trip_label = NULL;
static lv_obj_t *odo_label = NULL;
static lv_obj_t *temp_label = NULL;

/* 缓冲区 */
static char speed_buf[16];
static char battery_buf[16];
static char gear_buf[8];
static char trip_buf[16];
static char odo_buf[16];
static char temp_buf[16];

/* ============================================
 * UI 事件回调
 * ============================================ */

/**
 * @brief 按钮事件处理
 */
static void btn_event_cb(lv_event_t *e) {
    lv_event_code_t code = lv_event_get_code(e);
    
    if (code == LV_EVENT_CLICKED) {
        /* 调用 Rust 业务逻辑 */
        rust_on_button_clicked();
    }
}

/* ============================================
 * UI 初始化实现
 * ============================================ */

void ui_system_init(void) {
    /* 创建主界面容器 */
    main_screen = lv_obj_create(lv_scr_act());
    lv_obj_set_size(main_screen, 320, 240);
    lv_obj_clear_flag(main_screen, LV_OBJ_FLAG_SCROLLABLE);
    lv_obj_set_style_pad_all(main_screen, 8, 0);

    /* 速度数值（居中大号） */
    speed_label = lv_label_create(main_screen);
    lv_label_set_text(speed_label, "0");
    lv_obj_set_style_text_font(speed_label, &lv_font_montserrat_48, 0);
    lv_obj_align(speed_label, LV_ALIGN_CENTER, 0, -20);

    /* 速度单位 */
    speed_unit_label = lv_label_create(main_screen);
    lv_label_set_text(speed_unit_label, "km/h");
    lv_obj_set_style_text_font(speed_unit_label, &lv_font_montserrat_16, 0);
    lv_obj_align(speed_unit_label, LV_ALIGN_CENTER, 0, 24);

    /* 电量 */
    battery_label = lv_label_create(main_screen);
    lv_label_set_text(battery_label, "BAT 100%");
    lv_obj_set_style_text_font(battery_label, &lv_font_montserrat_16, 0);
    lv_obj_align(battery_label, LV_ALIGN_TOP_RIGHT, -4, 4);

    /* 档位 */
    gear_label = lv_label_create(main_screen);
    lv_label_set_text(gear_label, "GEAR 1");
    lv_obj_set_style_text_font(gear_label, &lv_font_montserrat_16, 0);
    lv_obj_align(gear_label, LV_ALIGN_BOTTOM_RIGHT, -4, -6);

    /* 行程里程 */
    trip_label = lv_label_create(main_screen);
    lv_label_set_text(trip_label, "TRIP 0.0");
    lv_obj_set_style_text_font(trip_label, &lv_font_montserrat_16, 0);
    lv_obj_align(trip_label, LV_ALIGN_BOTTOM_LEFT, 4, -6);

    /* 总里程 */
    odo_label = lv_label_create(main_screen);
    lv_label_set_text(odo_label, "ODO 0.0");
    lv_obj_set_style_text_font(odo_label, &lv_font_montserrat_16, 0);
    lv_obj_align(odo_label, LV_ALIGN_BOTTOM_LEFT, 4, -26);

    /* 温度显示（可选） */
    temp_label = lv_label_create(main_screen);
    lv_label_set_text(temp_label, "TEMP 25C");
    lv_obj_set_style_text_font(temp_label, &lv_font_montserrat_16, 0);
    lv_obj_align(temp_label, LV_ALIGN_TOP_LEFT, 4, 4);
}

/* ============================================
 * UI 更新实现
 * ============================================ */

void ui_update_speed(int32_t kmh) {
    if (speed_label == NULL) return;
    if (kmh < 0) kmh = 0;
    if (kmh > 99) kmh = 99;
    snprintf(speed_buf, sizeof(speed_buf), "%ld", (long)kmh);
    lv_label_set_text(speed_label, speed_buf);
}

void ui_update_battery(int32_t percent) {
    if (battery_label == NULL) return;
    if (percent < 0) percent = 0;
    if (percent > 100) percent = 100;
    snprintf(battery_buf, sizeof(battery_buf), "BAT %ld%%", (long)percent);
    lv_label_set_text(battery_label, battery_buf);
}

void ui_update_gear(int32_t gear) {
    if (gear_label == NULL) return;
    if (gear < 1) gear = 1;
    if (gear > 3) gear = 3;
    snprintf(gear_buf, sizeof(gear_buf), "GEAR %ld", (long)gear);
    lv_label_set_text(gear_label, gear_buf);
}

void ui_update_trip(float km) {
    if (trip_label == NULL) return;
    if (km < 0) km = 0;
    snprintf(trip_buf, sizeof(trip_buf), "TRIP %.1f", km);
    lv_label_set_text(trip_label, trip_buf);
}

void ui_update_odo(float km) {
    if (odo_label == NULL) return;
    if (km < 0) km = 0;
    snprintf(odo_buf, sizeof(odo_buf), "ODO %.1f", km);
    lv_label_set_text(odo_label, odo_buf);
}

void ui_update_temperature(int32_t temperature) {
    if (temp_label == NULL) return;
    snprintf(temp_buf, sizeof(temp_buf), "TEMP %ldC", (long)temperature);
    lv_label_set_text(temp_label, temp_buf);
}

#endif /* STM32F103xE || STM32F4 || STM32F7 */
