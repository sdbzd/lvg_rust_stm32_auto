# 🚀 LVGL + Rust 本地模拟器开发模板（PC → STM32 可迁移）

## 🧠 项目目标

构建一个可在 Windows 本地运行的 UI 模拟器，实现：

- LVGL 负责 UI 渲染
- Rust 负责业务逻辑
- C 作为最小桥接层（Glue）
- 支持无缝迁移到 STM32（FSMC LCD）

---

## 🏗️ 总体架构

LVGL (C UI层)
    ↓
C Glue（桥接层）
    ↓
Rust（业务逻辑层）
    ↓
平台层（PC SDL / STM32 FSMC）

---

## 📦 工程结构

project/
├── lvgl/
├── simulator/
├── glue/
├── rust/
├── stm32_port/
└── README.md

---

## ⚙️ PC 模拟器初始化

lv_init();

---

## 🔗 Rust FFI 示例

extern "C" {
    fn ui_set_label(text: *const i8);
}

---

## 🎯 最终目标

PC开发 → STM32运行

---

**一句话总结：**

👉 PC 上开发一切，STM32 只是运行环境
