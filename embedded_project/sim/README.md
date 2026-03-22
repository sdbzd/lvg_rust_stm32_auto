# STM32 LVGL Rust 模拟器

本目录包含 PC 端模拟器，可在不依赖硬件的情况下测试 UI 逻辑和 Rust 业务代码。

## 📁 目录结构

```
sim/
├── main.c              # C/LVGL 模拟器主入口（需要 LVGL+SDL2）
├── lcd_sim.h / lcd_sim.c  # SDL2 显示模拟
├── rust_sim.rs         # 纯 Rust 模拟器（无需依赖）
└── README.md           # 本文档
```

## 🚀 快速开始

### 方法 1: 纯 Rust 模拟（推荐，无需依赖）

```bash
# 进入项目目录
cd embedded_project

# 运行 Rust 模拟器
rustc sim/rust_sim.rs -o sim_output/rust_sim.exe
sim_output/rust_sim.exe
```

**功能**：
- ✅ 测试 Rust 业务逻辑
- ✅ 测试状态机
- ✅ 控制台 UI 显示
- ❌ 无 LVGL 图形界面

### 方法 2: Rust 单元测试

```bash
# 运行单元测试
cargo test --lib

# 查看详细输出
cargo test --lib -- --nocapture
```

**测试内容**：
- `test_system_new` - 系统初始化
- `test_set_temperature` - 温度设置
- `test_set_running` - 运行状态切换
- `test_set_progress` - 进度条边界测试
- `test_button_clicked` - 按钮事件处理

### 方法 3: 完整 LVGL 模拟（需要 SDL2 和 LVGL）

```bash
# 1. 下载 LVGL 到 vendor 目录
git clone https://github.com/lvgl/lvgl.git vendor/lvgl

# 2. 安装 SDL2 (Windows MSYS2)
pacman -S mingw-w64-x86_64-SDL2

# 3. 编译模拟器
gcc -o sim_output/lv_sim.exe \
    sim/main.c \
    sim/lcd_sim.c \
    src/lcd.c \
    src/ui.c \
    src/c_glue.c \
    vendor/lvgl/lvgl.a \
    -lSDL2 -Isrc -Isim -Ivendor -O2

# 4. 运行
sim_output/lv_sim.exe
```

**功能**：
- ✅ 完整 LVGL 图形界面
- ✅ 鼠标模拟触摸
- ✅ 真实 UI 效果

## 🎮 控制说明

### Rust 模拟器
- `Enter` - 切换运行状态
- `Q` - 退出

### LVGL 模拟器
- `鼠标左键` - 模拟触摸点击
- `ESC` - 退出

## 📊 测试示例

### Rust 业务逻辑测试

```rust
// 创建系统状态
let mut system = System::new();

// 初始状态：25°C, 停止，进度 0%
assert_eq!(system.get_state().temperature, 25);
assert_eq!(system.get_state().is_running, false);

// 点击按钮 → 启动
rust_on_button_clicked();
assert_eq!(system.get_state().is_running, true);

// 点击按钮 → 停止
rust_on_button_clicked();
assert_eq!(system.get_state().is_running, false);
```

### UI 状态更新测试

```c
// 初始化 UI
ui_system_init();

// 测试状态更新
ui_update_state(25, 0, 0);   // 25°C, 停止
ui_update_state(30, 1, 50);  // 30°C, 运行，50% 进度
```

## 🔧 故障排除

### Q1: Rust 模拟器编译失败
```
error[E0433]: failed to resolve: use of undeclared crate or module
```
**解决**：确保使用 `rustc` 直接编译，不是 `cargo`

### Q2: LVGL 模拟器找不到 SDL2
```
fatal error: SDL2/SDL.h: No such file or directory
```
**解决**：
- Windows: 安装 MSYS2 `pacman -S mingw-w64-x86_64-SDL2`
- Linux: `sudo apt install libsdl2-dev`

### Q3: LVGL 链接错误
```
undefined reference to `lv_init'
```
**解决**：确保已编译 LVGL 库文件 `lvgl.a`

## 📝 下一步

1. 在模拟器中验证 UI 逻辑
2. 运行 Rust 单元测试
3. 修改 `state.rs` 添加业务逻辑
4. 添加更多测试用例
5. 部署到真实硬件

## 📚 参考资源

- [Rust 测试文档](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [LVGL 模拟器示例](https://github.com/lvgl/lv_drivers)
- [SDL2 文档](https://wiki.libsdl.org/)
