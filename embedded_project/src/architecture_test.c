/**
 * @file architecture_test.c
 * @brief 架构验证测试代码
 * 
 * 验证内容：
 * 1. LCD 驱动基本功能
 * 2. LVGL 显示刷新
 * 3. UI 事件 → Rust 回调链路
 * 4. Rust 状态 → UI 更新链路
 */

#include "lcd.h"
#include "ui.h"
#include "c_glue.h"
#include <stdint.h>

/* ============================================
 * 测试 1: LCD 基础功能测试
 * ============================================ */

void test_lcd_basic(void) {
    /* 初始化 LCD */
    lcd_init();
    
    /* 清屏 - 红色 */
    lcd_clear(LCD_COLOR_RED);
    
    /* 绘制矩形 */
    lcd_fill_rect(50, 50, 140, 100, LCD_COLOR_BLUE);
    
    /* 绘制文字区域（用矩形模拟） */
    lcd_fill_rect(70, 80, 100, 40, LCD_COLOR_WHITE);
}

/* ============================================
 * 测试 2: UI 显示测试
 * ============================================ */

void test_ui_display(void) {
    /* 初始化 UI */
    ui_init();
    
    /* 测试状态更新 */
    ui_update_state(25, 0, 0);  /* 25°C, 停止，进度 0 */
    
    /* 模拟状态变化 */
    ui_update_state(30, 1, 50);  /* 30°C, 运行，进度 50 */
}

/* ============================================
 * 测试 3: 事件回调链路测试
 * ============================================ */

/* 外部 Rust 函数声明 */
extern void rust_on_button_clicked(void);

/* 测试按钮点击 */
void test_button_callback(void) {
    /* 直接调用 Rust 回调 */
    rust_on_button_clicked();
    
    /* 验证 UI 是否更新 */
    /* 观察屏幕上的状态变化 */
}

/* ============================================
 * 测试 4: 状态驱动更新测试
 * ============================================ */

void test_state_driven_update(void) {
    int test_cases[][3] = {
        {20, 0, 0},    /* 20°C, 停止，0% */
        {25, 1, 25},   /* 25°C, 运行，25% */
        {30, 1, 50},   /* 30°C, 运行，50% */
        {35, 1, 75},   /* 35°C, 运行，75% */
        {40, 0, 100},  /* 40°C, 停止，100% */
    };
    
    for (int i = 0; i < 5; i++) {
        ui_update_state(test_cases[i][0], test_cases[i][1], test_cases[i][2]);
        
        /* 延时观察 */
        for (volatile int j = 0; j < 100000; j++);
    }
}

/* ============================================
 * 综合测试
 * ============================================ */

void architecture_test_run(void) {
    /* 1. LCD 基础测试 */
    test_lcd_basic();
    
    /* 2. UI 显示测试 */
    test_ui_display();
    
    /* 3. 事件回调测试 */
    test_button_callback();
    
    /* 4. 状态驱动测试 */
    test_state_driven_update();
}
