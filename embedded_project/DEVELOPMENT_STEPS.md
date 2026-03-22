# STM32 + LVGL + Rust 开发步骤指南

本文档按照架构规范，详细说明从 0 到 1 的开发步骤。

## 📋 开发步骤总览

```
Step 1: 搭建 FSMC LCD 驱动
    ↓
Step 2: 移植 LVGL 并点亮屏幕
    ↓
Step 3: 实现 flush_cb 高性能刷屏
    ↓
Step 4: 编写 ui.c 最小接口
    ↓
Step 5: Rust 调用 UI (FFI)
    ↓
Step 6: 添加事件回调
    ↓
Step 7: 引入状态驱动
    ↓
✅ 架构闭环验证
```

---

## Step 1: 搭建 FSMC LCD 驱动

### 目标
- 点亮 LCD 屏幕
- 实现基本的绘图功能

### 文件
- `src/lcd.h` - LCD 驱动接口
- `src/lcd.c` - LCD 驱动实现

### 关键代码

```c
// lcd.c 中需要完成的硬件相关代码
void lcd_hw_reset(void) {
    // TODO: 实现 GPIO 复位控制
    HAL_GPIO_WritePin(LCD_RST_PORT, LCD_RST_PIN, GPIO_PIN_RESET);
    HAL_Delay(10);
    HAL_GPIO_WritePin(LCD_RST_PORT, LCD_RST_PIN, GPIO_PIN_SET);
    HAL_Delay(50);
}

static void lcd_fsmc_init(void) {
    // TODO: 配置 FSMC 时序
    // 根据 LCD 数据手册设置建立时间、保持时间等
}
```

### 验证方法
```c
lcd_init();
lcd_clear(LCD_COLOR_RED);  // 屏幕应变为红色
```

---

## Step 2: 移植 LVGL 并点亮屏幕

### 目标
- LVGL 正常运行
- 能在屏幕上显示简单图形

### 文件
- `src/lv_conf.h` - LVGL 配置
- `src/lvgl_port.c` - LVGL 端口层

### 关键配置

```c
// lv_conf.h
#define LV_COLOR_DEPTH     16          // RGB565
#define LV_HOR_RES_MAX     240         // 屏幕宽度
#define LV_VER_RES_MAX     320         // 屏幕高度
#define LV_MEM_SIZE        (32U * 1024U)  // 32KB 堆内存
```

### 验证方法
```c
lvgl_init_all();

// 创建一个按钮
lv_obj_t *btn = lv_btn_create(lv_scr_act());
lv_obj_set_size(btn, 100, 50);
lv_obj_center(btn);
```

---

## Step 3: 实现 flush_cb 高性能刷屏

### 目标
- 实现 DMA 优化的显示刷新
- 减少刷屏闪烁

### 文件
- `src/lcd_dma.h` - DMA 传输接口
- `src/lcd_dma.c` - DMA 传输实现
- `src/lvgl_port.c` - flush_cb 实现

### 关键代码

```c
// lvgl_port.c
void disp_flush(lv_disp_drv_t *disp_drv, const lv_area_t *area, lv_color_t *color_p) {
    uint16_t x = area->x1;
    uint16_t y = area->y1;
    uint16_t w = area->x2 - area->x1 + 1;
    uint16_t h = area->y2 - area->y1 + 1;
    
    // 使用 DMA 优化的位图绘制
    lcd_draw_bitmap_dma(x, y, w, h, (const uint16_t *)color_p);
    
    lv_disp_flush_ready(disp_drv);  // 通知 LVGL 完成
}
```

### 性能优化
- 使用 DMA 传输减少 CPU 占用
- 行缓冲区大小建议：`DISP_HOR_RES * 10`
- 启用双缓冲可进一步减少闪烁

---

## Step 4: 编写 ui.c 最小接口

### 目标
- 创建基础 UI 界面
- 实现状态驱动的 UI 更新

### 文件
- `src/ui.h` - UI 接口
- `src/ui.c` - UI 实现

### 最小接口集

```c
// 初始化
void ui_system_init(void);

// 状态驱动更新（推荐）
void ui_update_state(int32_t temperature, int32_t is_running, int32_t progress);

// 单控件更新（可选）
void ui_update_temperature(int32_t temperature);
void ui_update_running(bool running);
void ui_update_progress(int32_t value);
```

### 验证方法
```c
ui_system_init();
ui_update_state(25, 1, 50);  // 显示 25°C，运行中，进度 50%
```

---

## Step 5: Rust 调用 UI (FFI)

### 目标
- 建立 Rust → C → LVGL 调用链路
- 验证 FFI 接口正确性

### 文件
- `src/state.rs` - Rust 业务逻辑
- `src/c_glue.h` - C 接口声明

### 关键代码

```rust
// state.rs
extern "C" {
    fn ui_update_state(temperature: i32, is_running: i32, progress: i32);
}

pub fn update_ui_from_state() {
    let state = get_current_state();
    unsafe {
        ui_update_state(
            state.temperature,
            if state.is_running { 1 } else { 0 },
            state.progress,
        );
    }
}
```

### 验证方法
```rust
system_init();
update_ui_from_state();  // 观察 UI 是否更新
```

---

## Step 6: 添加事件回调

### 目标
- 建立 UI → Rust 事件链路
- 按钮点击触发 Rust 业务逻辑

### 文件
- `src/ui.c` - LVGL 事件绑定
- `src/c_glue.c` - 回调转发
- `src/state.rs` - Rust 事件处理

### 关键代码

```c
// ui.c - LVGL 事件绑定
static void btn_event_cb(lv_event_t *e) {
    if (lv_event_get_code(e) == LV_EVENT_CLICKED) {
        rust_on_button_clicked();  // 调用 Rust
    }
}

lv_obj_add_event_cb(run_btn, btn_event_cb, LV_EVENT_CLICKED, NULL);
```

```rust
// state.rs - Rust 事件处理
#[no_mangle]
pub extern "C" fn rust_on_button_clicked() {
    // 业务逻辑：切换运行状态
    toggle_running_state();
    update_ui_from_state();  // 刷新 UI
}
```

### 验证方法
1. 点击屏幕上的按钮
2. 观察状态标签变化
3. 观察按钮文本变化

---

## Step 7: 引入状态驱动

### 目标
- 实现完整的状态驱动架构
- 验证数据流单向性

### 架构数据流

```
┌─────────────┐         ┌─────────────┐
│   Rust      │ ──────→ │    UI       │
│  业务逻辑   │  调用   │   显示      │
└─────────────┘         └─────────────┘
       ↑                       │
       │      事件回调         │
       └───────────────────────┘
```

### 状态结构

```rust
pub struct UiState {
    pub temperature: i32,
    pub is_running: bool,
    pub progress: i32,
    pub mode: SystemMode,
}
```

### 验证方法

```rust
// 主循环中
loop {
    // 处理 LVGL 任务
    handle_ui_task();
    
    // 周期性更新状态（模拟传感器）
    if should_update() {
        let new_temp = read_temperature();
        system.set_temperature(new_temp);
        update_ui_from_state();
    }
}
```

---

## ✅ 架构闭环验证清单

### 功能验证
- [ ] LCD 能正常点亮
- [ ] LVGL 能显示控件
- [ ] 按钮点击有响应
- [ ] 状态变化能刷新 UI

### 架构验证
- [ ] Rust 不直接调用 LVGL
- [ ] C 层不包含业务逻辑
- [ ] UI 控件指针未暴露
- [ ] 数据流单向

### 性能验证
- [ ] 刷屏无明显闪烁
- [ ] 按钮响应延迟 < 100ms
- [ ] CPU 占用合理

---

## 🛠️ 硬件适配检查清单

### LCD 驱动
- [ ] 确认 LCD 驱动芯片型号（ILI9341/ST7789 等）
- [ ] 确认屏幕分辨率
- [ ] 确认 FSMC 引脚连接
- [ ] 确认 RST 和 BLK 引脚

### 触摸驱动
- [ ] 确认触摸芯片型号
- [ ] 实现 `touchpad_read()` 函数
- [ ] 校准触摸坐标

### 内存配置
- [ ] 根据 MCU 调整 `LV_MEM_SIZE`
- [ ] 根据 MCU 调整 `memory.x`

---

## 📝 常见问题

### Q1: 屏幕显示花屏
- 检查 `LV_COLOR_DEPTH` 配置
- 检查 FSMC 时序参数
- 检查 LCD 初始化序列

### Q2: 按钮点击无响应
- 检查 `lv_timer_handler()` 是否周期性调用
- 检查事件回调是否正确绑定
- 检查 Rust 回调函数符号是否正确导出

### Q3: 刷屏速度慢
- 启用 DMA 传输
- 减小行缓冲区大小
- 优化 FSMC 时序

### Q4: 编译错误 "undefined reference"
- 检查 `build.rs` 是否正确包含 C 文件
- 检查函数是否正确声明 `extern "C"`
- 检查 `#[no_mangle]` 属性是否正确添加

---

## 📚 参考资源

- [LVGL 官方文档](https://docs.lvgl.io/)
- [Rust Embedded 开发指南](https://docs.rust-embedded.org/)
- [STM32 FSMC 应用笔记](https://www.st.com/)
