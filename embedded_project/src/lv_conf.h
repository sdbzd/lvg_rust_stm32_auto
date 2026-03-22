/**
 * @file lv_conf.h
 * @brief LVGL v8.x 配置文件
 */

#ifndef LV_CONF_H
#define LV_CONF_H

/* ============================================
 * 基础配置
 * ============================================ */

/* 颜色深度：16 位 RGB565 */
#define LV_COLOR_DEPTH     16

/* 16 位颜色交换（某些 LCD 需要） */
#define LV_COLOR_16_SWAP   0

/* 屏幕尺寸 */
#define LV_HOR_RES_MAX     800
#define LV_VER_RES_MAX     600

/* DPI 设置 */
#define LV_DPI_DEF         130

/* ============================================
 * 内存管理
 * ============================================ */

/* 使用自定义内存分配 */
#define LV_MEM_CUSTOM      0

/* LVGL 堆内存大小 */
#define LV_MEM_SIZE        (64U * 1024U)

/* 内存监控 */
#define LV_MEM_MONITOR     1

/* ============================================
 * 显示配置
 * ============================================ */

/* 刷新周期（ms） */
#define LV_DISP_DEF_REFR_PERIOD     30

/* 双缓冲 */
#define LV_DISP_DOUBLE_BUFFER       1

/* ============================================
 * 输入设备配置
 * ============================================ */

/* 输入设备读取周期（ms） */
#define LV_INDEV_DEF_READ_PERIOD    30

/* ============================================
 * 功能启用
 * ============================================ */

/* 基础控件 */
#define LV_USE_BTN          1
#define LV_USE_LABEL        1
#define LV_USE_BAR          1
#define LV_USE_IMG          1
#define LV_USE_CONT         1

/* 交互控件 */
#define LV_USE_SWITCH       1
#define LV_USE_CHECKBOX     1
#define LV_USE_SLIDER       1
#define LV_USE_DROPDOWN     1
#define LV_USE_ROLLER       1
#define LV_USE_TEXTAREA   1
#define LV_USE_KEYBOARD   1

/* 布局控件 */
#define LV_USE_TABLE        1
#define LV_USE_LIST         1
#define LV_USE_WIN          1
#define LV_USE_MSGBOX       1

/* 特殊控件 */
#define LV_USE_ARC          1
#define LV_USE_SPINNER      1
#define LV_USE_METER        1
#define LV_USE_CHART        1
#define LV_USE_CALENDAR     1
#define LV_USE_LED          1
#define LV_USE_BTNMATRIX    1
#define LV_USE_LINE         1

/* ============================================
 * 字体配置
 * ============================================ */

#define LV_FONT_MONTSERRAT_8     1
#define LV_FONT_MONTSERRAT_10    1
#define LV_FONT_MONTSERRAT_12    1
#define LV_FONT_MONTSERRAT_14    1
#define LV_FONT_MONTSERRAT_16    1
#define LV_FONT_MONTSERRAT_18    1
#define LV_FONT_MONTSERRAT_20    1
#define LV_FONT_MONTSERRAT_22    1
#define LV_FONT_MONTSERRAT_24    1
#define LV_FONT_MONTSERRAT_26    1
#define LV_FONT_MONTSERRAT_28    1
#define LV_FONT_MONTSERRAT_30    1
#define LV_FONT_MONTSERRAT_32    1
#define LV_FONT_MONTSERRAT_34    1
#define LV_FONT_MONTSERRAT_36    1
#define LV_FONT_MONTSERRAT_38    1
#define LV_FONT_MONTSERRAT_40    1
#define LV_FONT_MONTSERRAT_42    1
#define LV_FONT_MONTSERRAT_44    1
#define LV_FONT_MONTSERRAT_46    1
#define LV_FONT_MONTSERRAT_48    1

/* 默认字体 */
#define LV_FONT_DEFAULT &lv_font_montserrat_14

/* ============================================
 * 图形渲染
 * ============================================ */

/* 图像缓存大小 */
#define LV_IMG_CACHE_DEF_SIZE       1

/* ============================================
 * 动画配置
 * ============================================ */

#define LV_USE_ANIMATION    1
#define LV_DEF_ANIM_TIME    200

/* ============================================
 * 日志配置
 * ============================================ */

#define LV_USE_LOG          1
#define LV_LOG_LEVEL        LV_LOG_LEVEL_INFO
#define LV_LOG_PRINTF       1

/* ============================================
 * 断言配置
 * ============================================ */

#define LV_USE_ASSERT_NULL          1
#define LV_USE_ASSERT_MALLOC        1
#define LV_USE_ASSERT_STYLE         0
#define LV_USE_ASSERT_MEM_INTEGRITY 0
#define LV_USE_ASSERT_OBJ           0

/* ============================================
 * 用户数据
 * ============================================ */

#define LV_USE_USER_DATA    1

/* ============================================
 * 滴答时钟
 * ============================================ */

#define LV_TICK_CUSTOM      0

/* ============================================
 * 布局
 * ============================================ */

#define LV_USE_FLEX         1
#define LV_USE_GRID         1

/* ============================================
 * 主题
 * ============================================ */

#define LV_USE_THEME_DEFAULT    1
#define LV_USE_THEME_BASIC      1
#define LV_USE_THEME_MONO       0

/* ============================================
 * Demo 配置
 * ============================================ */

#define LV_USE_DEMO_WIDGETS         1
#define LV_USE_DEMO_BENCHMARK       0
#define LV_USE_DEMO_STRESS          0
#define LV_USE_DEMO_KEYPAD_AND_ENCODER  0
#define LV_USE_DEMO_MUSIC           1
#define LV_USE_DEMO_EBIKE           1

/* Music Demo 配置 */
#define LV_DEMO_MUSIC_LARGE         1
#define LV_DEMO_MUSIC_AUTO_PLAY     1

/* Widgets Demo 幻灯片模式 */
#define LV_DEMO_WIDGETS_SLIDESHOW   0

/* E-Bike Demo 配置 */
#define LV_DEMO_EBIKE_SHOW_PROFILE  1
#define LV_DEMO_EBIKE_SHOW_ANALYTICS 1
#define LV_DEMO_EBIKE_SHOW_SHOP     1

/* ============================================
 * 结束标记
 * ============================================ */

#endif /* LV_CONF_H */
