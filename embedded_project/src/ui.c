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
static lv_obj_t *temp_label = NULL;
static lv_obj_t *status_label = NULL;
static lv_obj_t *progress_bar = NULL;
static lv_obj_t *run_btn = NULL;

/* 缓冲区 */
static char temp_buf[32];
static const char *status_texts[] = {
    "状态：待机",
    "状态：运行",
    "状态：暂停",
    "状态：错误"
};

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
    lv_obj_set_size(main_screen, LV_PCT(100), LV_PCT(100));
    lv_obj_set_flex_flow(main_screen, LV_FLEX_FLOW_COLUMN);
    lv_obj_set_flex_align(main_screen, LV_FLEX_ALIGN_CENTER, LV_FLEX_ALIGN_CENTER, LV_FLEX_ALIGN_CENTER);
    lv_obj_set_style_pad_row(main_screen, 20, 0);
    
    /* 创建温度标签 */
    temp_label = lv_label_create(main_screen);
    lv_label_set_text(temp_label, "温度：25°C");
    lv_obj_set_style_text_font(temp_label, &lv_font_montserrat_24, 0);
    
    /* 创建状态标签 */
    status_label = lv_label_create(main_screen);
    lv_label_set_text(status_label, status_texts[0]);
    lv_obj_set_style_text_font(status_label, &lv_font_montserrat_16, 0);
    
    /* 创建进度条 */
    progress_bar = lv_bar_create(main_screen);
    lv_obj_set_size(progress_bar, 200, 20);
    lv_bar_set_range(progress_bar, 0, 100);
    lv_bar_set_value(progress_bar, 0, LV_ANIM_OFF);
    
    /* 创建运行按钮 */
    run_btn = lv_btn_create(main_screen);
    lv_obj_set_size(run_btn, 120, 50);
    
    lv_obj_t *btn_label = lv_label_create(run_btn);
    lv_label_set_text(btn_label, "启动/停止");
    lv_obj_center(btn_label);
    
    /* 绑定事件回调 */
    lv_obj_add_event_cb(run_btn, btn_event_cb, LV_EVENT_CLICKED, NULL);
}

/* ============================================
 * UI 更新实现
 * ============================================ */

void ui_update_temperature(int32_t temperature) {
    if (temp_label == NULL) return;
    
    snprintf(temp_buf, sizeof(temp_buf), "温度：%ld°C", (long)temperature);
    lv_label_set_text(temp_label, temp_buf);
}

void ui_update_running(bool running) {
    if (status_label == NULL) return;
    
    int index = running ? 1 : 0;
    lv_label_set_text(status_label, status_texts[index]);
    
    /* 更新按钮文本 */
    if (run_btn != NULL) {
        lv_obj_t *btn_label = lv_obj_get_child(run_btn, 0);
        if (btn_label != NULL) {
            lv_label_set_text(btn_label, running ? "停止" : "启动");
        }
    }
}

void ui_update_progress(int32_t value) {
    if (progress_bar == NULL) return;
    
    int v = (int)value;
    if (v < 0) v = 0;
    if (v > 100) v = 100;
    lv_bar_set_value(progress_bar, v, LV_ANIM_ON);
}

void ui_set_label_text(const char *text) {
    if (temp_label == NULL) return;
    lv_label_set_text(temp_label, text);
}

#endif /* STM32F103xE || STM32F4 || STM32F7 */
