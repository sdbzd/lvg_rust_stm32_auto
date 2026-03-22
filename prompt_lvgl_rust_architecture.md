# 项目：STM32 + FSMC LCD + LVGL + Rust 架构规范

## 🎯 项目目标
构建一个嵌入式 UI 系统：

- LVGL 负责 UI 渲染
- Rust 负责业务逻辑 / 状态机 / AI
- C 作为极薄胶水层（Glue Layer）
- FSMC 驱动 LCD（高性能显示）

---

## 🧱 架构原则（必须严格遵守）

### 1. 分层结构

Rust（业务逻辑）
   ↓
C Glue（接口层）
   ↓
LVGL（UI框架）
   ↓
LCD驱动（FSMC）

---

### 2. 责任划分

#### Rust 层（大脑）
负责：
- 状态机
- AI逻辑
- 数据处理
- UI状态更新

禁止：
- 直接调用 LVGL
- 操作 UI 控件指针

---

#### C Glue 层（桥接层）
负责：
- UI 初始化
- 提供 UI 操作接口（函数）
- UI 事件回调 → Rust

禁止：
- 写业务逻辑
- 写复杂判断
- 保存状态

---

#### LVGL 层
负责：
- UI 控件创建
- 界面渲染
- 动画

---

## 🔁 数据流（必须单向）

Rust → UI（调用接口）
UI → Rust（事件回调）

---

## 🧩 接口设计规范

### UI 初始化

void ui_init(void);

---

### UI 更新接口（推荐：状态驱动）

void ui_update_state(int temperature, int is_running);

---

### 单控件接口（仅在必要时使用）

void ui_set_label(const char *text);
void ui_set_progress(int value);

---

## 🔔 事件回调规范（UI → Rust）

### C 层声明：

extern void rust_on_button_clicked(void);

### LVGL 事件绑定：

static void btn_event_cb(lv_event_t *e)
{
    rust_on_button_clicked();
}

---

### Rust 实现：

#[no_mangle]
pub extern "C" fn rust_on_button_clicked() {
    // 业务逻辑
}

---

## 🔗 Rust FFI 规范

### 声明 C 接口：

extern "C" {
    fn ui_init();
    fn ui_update_state(temp: i32, running: i32);
}

---

### 调用 UI：

unsafe {
    ui_init();
    ui_update_state(25, 1);
}

---

## 🧠 状态驱动设计（推荐）

struct UiState {
    temperature: i32,
    running: bool,
}

---

## 🖥️ LCD + LVGL 要求

- 使用 FSMC 并口驱动 LCD
- 使用 RGB565（16位颜色）

---

## 🚫 禁止事项（非常重要）

- Rust 直接调用 LVGL
- 在 C 层写业务逻辑
- UI 控件暴露给 Rust
- 多线程直接操作 LVGL
- 在中断中调用 LVGL

---

## 🚀 开发步骤（执行顺序）

1. 搭建 FSMC LCD 驱动
2. 移植 LVGL 并点亮屏幕
3. 实现 flush_cb（高性能版本）
4. 编写 ui.c（最小接口）
5. Rust 调用 UI
6. 添加事件回调（按钮 → Rust）
7. 引入状态驱动

---

## 🎯 最终目标

实现一个：

- UI 与业务完全解耦
- 可维护、可扩展
- 支持 AI 逻辑驱动界面
- 可长期迭代的嵌入式系统
