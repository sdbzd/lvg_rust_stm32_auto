/**
 * @file lcd.c
 * @brief LCD 驱动实现 - FSMC 并口驱动
 * 
 * 支持芯片：STM32F103/F4/F7 系列
 * LCD 驱动：ILI9341/ST7789/NT35510 等
 * 
 * 注意：本文件需要 STM32 HAL 库支持
 * 在 PC 模拟环境下，这些函数不会被调用
 */

/* 仅在嵌入式目标下编译 */
#if defined(STM32F103xE) || defined(STM32F4) || defined(STM32F7)

#include "lcd.h"
#include <string.h>

/* ============================================
 * 硬件相关配置（根据实际硬件修改）
 * ============================================ */

/* LCD 驱动芯片型号选择 */
#define LCD_DRIVER_ILI9341
/* #define LCD_DRIVER_ST7789 */
/* #define LCD_DRIVER_NT35510 */

/* 屏幕方向配置 */
#define LCD_USE_HORIZONTAL    0  /* 0=竖屏，1=横屏 */

#if LCD_USE_HORIZONTAL
    #undef  DISP_HOR_RES
    #undef  DISP_VER_RES
    #define DISP_HOR_RES    320
    #define DISP_VER_RES    240
#endif

/* ============================================
 * STM32 寄存器定义（以 STM32F103 为例）
 * 如果使用其他系列，需要调整这些定义
 * ============================================ */

/* FSMC 寄存器结构 */
typedef struct {
    volatile uint32_t BTCR[8];   /* FSMC_Bank1_NORSRAM 定时器寄存器 */
    volatile uint32_t BWTR[8];   /* FSMC_Bank1_NORSRAM 写定时器寄存器 */
} FSMC_Bank1_TypeDef;

typedef struct {
    volatile uint32_t PCR;       /* NAND Flash 控制寄存器 */
    volatile uint32_t SR;        /* NAND Flash 状态寄存器 */
    volatile uint32_t PMEM;      /* NAND Flash 通用内存空间定时器寄存器 */
    volatile uint32_t PATT;      /* NAND Flash 通用属性空间定时器寄存器 */
    volatile uint32_t RESERVED0; /* 保留 */
    volatile uint32_t ECCR;      /* NAND Flash ECC 结果寄存器 */
} FSMC_Bank2_TypeDef;

/* FSMC 基地址 */
#define FSMC_Bank1_NORSRAM1    ((uint32_t)0x60000000)
#define FSMC_Bank1_NORSRAM2    ((uint32_t)0x64000000)
#define FSMC_Bank1_NORSRAM3    ((uint32_t)0x68000000)
#define FSMC_Bank1_NORSRAM4    ((uint32_t)0x6C000000)

/* LCD 地址映射（根据实际接线调整 A[16] 引脚） */
/* RS 引脚连接到 A[16]，则：CMD=0x60000000, DAT=0x60020000 */
#define LCD_BASE_ADDR          FSMC_Bank1_NORSRAM1
#define LCD_CMD_ADDR           (*(volatile uint16_t *)(LCD_BASE_ADDR + 0x0000))
#define LCD_DAT_ADDR           (*(volatile uint16_t *)(LCD_BASE_ADDR + 0x0002))

/* GPIO 端口定义（根据实际接线修改） */
#define LCD_RST_PORT           GPIOB
#define LCD_RST_PIN            GPIO_PIN_0
#define LCD_BLK_PORT           GPIOB
#define LCD_BLK_PIN            GPIO_PIN_1

/* ============================================
 * 外部函数声明（STM32 HAL/标准库）
 * 根据使用的库取消相应注释
 * ============================================ */

/* 使用 STM32 HAL 库 */
#ifdef USE_HAL_DRIVER
    #include "stm32f1xx_hal.h"
    #define LCD_DELAY_MS(ms)   HAL_Delay(ms)
    #define GPIO_WRITE(port, pin, val)  HAL_GPIO_WritePin(port, pin, val)
#else
    /* 使用标准外设库或裸机实现 */
    #define LCD_DELAY_MS(ms)   lcd_delay_ms(ms)
    #define GPIO_WRITE(port, pin, val)  lcd_gpio_write(port, pin, val)
    
    /* 裸机延时函数 */
    static void lcd_delay_ms(uint32_t ms) {
        volatile uint32_t count;
        /* 假设 72MHz，每 ms 约 72000 次循环 */
        while (ms--) {
            for (count = 0; count < 7200; count++);
        }
    }
    
    /* 裸机 GPIO 写入（需要根据实际 GPIO 地址实现） */
    static void lcd_gpio_write(void *port, uint16_t pin, int val) {
        /* TODO: 实现 GPIO 写入 */
        (void)port;
        (void)pin;
        (void)val;
    }
#endif

/* ============================================
 * 硬件抽象层实现
 * ============================================ */

/**
 * @brief FSMC 初始化
 * @note 配置 FSMC 时序以匹配 LCD 要求
 */
static void lcd_fsmc_init(void) {
    /* 
     * TODO: 根据使用的库实现 FSMC 初始化
     * 以下是伪代码示例：
     */
    
#ifdef USE_HAL_DRIVER
    /* HAL 库示例 */
    FSMC_NORSRAM_InitTypeDef fsmc_init = {0};
    FSMC_NORSRAM_TimingTypeDef timing = {0};
    
    /* 配置时序参数（根据 LCD 数据手册调整） */
    timing.AddressSetupTime      = 1;    /* 地址建立时间 */
    timing.AddressHoldTime       = 2;    /* 地址保持时间 */
    timing.DataSetupTime         = 5;    /* 数据建立时间 */
    timing.BusTurnAroundDuration = 0;    /* 总线翻转时间 */
    timing.CLKDivision           = 1;    /* 时钟分频 */
    timing.DataLatency           = 1;    /* 数据延迟 */
    timing.AccessMode            = FSMC_ACCESS_MODE_A;
    
    fsmc_init.NSBank             = FSMC_NORSRAM_BANK1;
    fsmc_init.DataAddressMux     = FSMC_DATA_ADDRESS_MUX_DISABLE;
    fsmc_init.MemoryType         = FSMC_MEMORY_TYPE_SRAM;
    fsmc_init.MemoryDataWidth    = FSMC_NORSRAM_MEM_BUS_WIDTH_16;
    fsmc_init.BurstAccessMode    = FSMC_BURST_ACCESS_MODE_DISABLE;
    fsmc_init.WaitSignalPolarity = FSMC_WAIT_SIGNAL_POLARITY_LOW;
    fsmc_init.WrapMode           = FSMC_WRAP_MODE_DISABLE;
    fsmc_init.WaitSignalActive   = FSMC_WAIT_TIMING_BEFORE_WS;
    fsmc_init.WriteOperation     = FSMC_WRITE_OPERATION_ENABLE;
    fsmc_init.WaitSignal         = FSMC_WAIT_SIGNAL_DISABLE;
    fsmc_init.ExtendedMode       = FSMC_EXTENDED_MODE_DISABLE;
    fsmc_init.AsynchronousWait   = FSMC_ASYNCHRONOUS_WAIT_DISABLE;
    fsmc_init.WriteBurst         = FSMC_WRITE_BURST_DISABLE;
    
    HAL_FSMC_NORSRAM_Init(&fsmc_init);
    HAL_FSMC_NORSRAM_Setup(&timing, &timing, FSMC_NORSRAM_BANK1);
    HAL_FSMC_NORSRAM_Enable(&fsmc_init);
#else
    /* 裸机实现示例 */
    /* 使能 FSMC 时钟 */
    /* RCC->AHBENR |= RCC_AHBENR_FSMCEN; */
    
    /* 配置 PD 口为 FSMC 功能 */
    /* GPIO 配置代码... */
    
    /* 配置 FSMC_Bank1_NORSRAM1 时序 */
    /* FSMC_Bank1->BTCR[0] = 0x000010DB; */
    /* FSMC_Bank1->BTCR[1] = 0x00030501; */
#endif
}

/**
 * @brief LCD 复位引脚初始化
 */
static void lcd_gpio_init(void) {
    /* 
     * TODO: 初始化 GPIO 引脚
     * - RST 引脚：推挽输出
     * - BLK 引脚：PWM 输出或推挽输出
     */
    
#ifdef USE_HAL_DRIVER
    /* HAL 库 GPIO 初始化代码 */
    /* GPIO_InitTypeDef GPIO_InitStruct = {0}; */
    /* __HAL_RCC_GPIOB_CLK_ENABLE(); */
    /* GPIO_InitStruct.Pin = LCD_RST_PIN | LCD_BLK_PIN; */
    /* GPIO_InitStruct.Mode = GPIO_MODE_OUTPUT_PP; */
    /* GPIO_InitStruct.Speed = GPIO_SPEED_FREQ_HIGH; */
    /* HAL_GPIO_Init(LCD_RST_PORT, &GPIO_InitStruct); */
#endif
}

/**
 * @brief LCD 硬件复位
 */
void lcd_hw_reset(void) {
    /* 拉低复位引脚 */
    GPIO_WRITE(LCD_RST_PORT, LCD_RST_PIN, 0);
    LCD_DELAY_MS(10);
    
    /* 释放复位 */
    GPIO_WRITE(LCD_RST_PORT, LCD_RST_PIN, 1);
    LCD_DELAY_MS(50);
}

/**
 * @brief 写入命令
 */
void lcd_write_cmd(uint16_t cmd) {
    LCD_CMD_ADDR = cmd;
    __asm volatile("dsb" ::: "memory");
}

/**
 * @brief 写入数据
 */
void lcd_write_data(uint16_t data) {
    LCD_DAT_ADDR = data;
    __asm volatile("dsb" ::: "memory");
}

/**
 * @brief 写入数据块（高性能版本）
 * @note 使用指针直接访问，避免函数调用开销
 */
void lcd_write_data_bulk(const uint16_t *data, uint32_t len) {
    volatile uint16_t *dat_reg = &LCD_DAT_ADDR;
    
    /* 使用 word 对齐访问优化（如果数据对齐） */
    const uint16_t *end = data + len;
    
    while (data < end) {
        *dat_reg = *data++;
    }
    
    __asm volatile("dsb" ::: "memory");
}

/**
 * @brief 背光控制
 */
void lcd_set_backlight(uint8_t brightness) {
    /* 
     * TODO: 实现 PWM 背光控制
     * 如果使用 GPIO 控制，只需开关：
     */
    if (brightness > 0) {
        GPIO_WRITE(LCD_BLK_PORT, LCD_BLK_PIN, 1);
    } else {
        GPIO_WRITE(LCD_BLK_PORT, LCD_BLK_PIN, 0);
    }
}

/* ============================================
 * LCD 初始化序列
 * ============================================ */

/* ILI9341 初始化序列 */
#ifdef LCD_DRIVER_ILI9341
static const struct {
    uint8_t cmd;
    uint8_t len;
    uint8_t data[15];
    uint8_t delay;
} ili9341_init_seq[] = {
    {0xCB, 1, {0x39}, 0},
    {0xCF, 1, {0x00}, 0},
    {0xE8, 1, {0x85}, 0},
    {0xEA, 1, {0x00}, 0},
    {0xDF, 1, {0x02}, 0},
    {0xF7, 1, {0x20}, 0},
    {0xC0, 1, {0x23}, 0},
    {0xC1, 1, {0x10}, 0},
    {0xC5, 2, {0x3E, 0x28}, 0},
    {0xC7, 1, {0x86}, 0},
    {0x36, 1, {0x48}, 0},  /* 内存数据访问方向：BGR+MV */
    {0x3A, 1, {0x55}, 0},  /* 像素格式：RGB565 */
    {0xB1, 2, {0x00, 0x18}, 0},
    {0xB6, 2, {0x08, 0x82}, 0},
    {0xF2, 1, {0x00}, 0},
    {0x26, 1, {0x01}, 0},
    {0xE0, 15, {0x0F, 0x31, 0x2B, 0x0C, 0x0E, 0x08, 0x4E, 0xF1, 0x37, 0x07, 0x10, 0x03, 0x0E, 0x09, 0x00}, 0},
    {0xE1, 15, {0x00, 0x0E, 0x14, 0x03, 0x11, 0x07, 0x31, 0xC1, 0x48, 0x08, 0x0F, 0x0C, 0x31, 0x36, 0x0F}, 0},
    {0x11, 0, {0}, 120},   /* 退出睡眠模式 */
    {0x29, 0, {0}, 120},   /* 开启显示 */
    {0x00, 0, {0}, 0}      /* 结束标志 */
};
#endif

/* ST7789 初始化序列 */
#ifdef LCD_DRIVER_ST7789
static const struct {
    uint8_t cmd;
    uint8_t len;
    uint8_t data[15];
    uint8_t delay;
} st7789_init_seq[] = {
    {0x11, 0, {0}, 120},   /* 退出睡眠 */
    {0x36, 1, {0x00}, 0},  /* 数据顺序 */
    {0x3A, 1, {0x55}, 0},  /* RGB565 */
    {0xB2, 5, {0x0C, 0x0C, 0x00, 0x33, 0x33}, 0},  /* 波特率 */
    {0xB7, 1, {0x35}, 0},  /* VGH/VGL */
    {0xBB, 1, {0x19}, 0},  /* VCOM */
    {0xC0, 1, {0x2C}, 0},  /* LCM */
    {0xC2, 1, {0x01}, 0},  /* VDV+VRH */
    {0xC3, 1, {0x12}, 0},  /* VRH */
    {0xC4, 1, {0x20}, 0},  /* VDV */
    {0xC6, 1, {0x0F}, 0},  /* FRCTRL2 */
    {0xD0, 2, {0xA4, 0xA1}, 0},  /* 电源控制 */
    {0xE0, 14, {0xD0, 0x04, 0x0D, 0x11, 0x13, 0x2B, 0x3F, 0x54, 0x4C, 0x18, 0x0D, 0x0B, 0x1F, 0x23}, 0},
    {0xE1, 14, {0xD0, 0x04, 0x0C, 0x11, 0x13, 0x2C, 0x3F, 0x44, 0x51, 0x2F, 0x1F, 0x1F, 0x20, 0x23}, 0},
    {0x21, 0, {0}, 0},     /* 开启反色（根据屏幕调整） */
    {0x29, 0, {0}, 120},   /* 开启显示 */
    {0x00, 0, {0}, 0}
};
#endif

/**
 * @brief 执行初始化序列
 */
static void lcd_execute_init_seq(const void *seq) {
    const uint8_t *p = (const uint8_t *)seq;
    
    while (1) {
        uint8_t cmd = p[0];
        uint8_t len = p[1];
        const uint8_t *data = &p[2];
        uint8_t delay = p[2 + len];
        
        if (cmd == 0x00) break;  /* 结束标志 */
        
        lcd_write_cmd(cmd);
        
        for (uint8_t i = 0; i < len; i++) {
            lcd_write_data(data[i]);
        }
        
        if (delay) {
            LCD_DELAY_MS(delay);
        }
        
        /* 移动到下一条命令 */
        p = data + len + 1;
    }
}

/* ============================================
 * 公开 API 实现
 * ============================================ */

/**
 * @brief 初始化 LCD
 */
int lcd_init(void) {
    /* 1. GPIO 初始化 */
    lcd_gpio_init();
    
    /* 2. FSMC 初始化 */
    lcd_fsmc_init();
    
    /* 3. 硬件复位 */
    lcd_hw_reset();
    
    /* 4. 执行初始化序列 */
#ifdef LCD_DRIVER_ILI9341
    lcd_execute_init_seq(ili9341_init_seq);
#elif defined(LCD_DRIVER_ST7789)
    lcd_execute_init_seq(st7789_init_seq);
#endif
    
    /* 5. 设置显示窗口 */
    lcd_set_window(0, 0, DISP_HOR_RES - 1, DISP_VER_RES - 1);
    
    /* 6. 清屏 */
    lcd_clear(LCD_COLOR_BLACK);
    
    /* 7. 开启背光 */
    lcd_set_backlight(100);
    
    return 0;
}

/**
 * @brief 清屏
 */
void lcd_clear(uint16_t color) {
    lcd_set_window(0, 0, DISP_HOR_RES - 1, DISP_VER_RES - 1);
    lcd_write_cmd(0x2C);  /* RAM Write */
    
    /* 使用缓冲区批量写入 */
    static uint16_t buf[64];
    for (int i = 0; i < 64; i++) {
        buf[i] = color;
    }
    
    uint32_t total = (uint32_t)DISP_HOR_RES * DISP_VER_RES;
    for (uint32_t i = 0; i < total; i += 64) {
        uint32_t len = (total - i < 64) ? (total - i) : 64;
        lcd_write_data_bulk(buf, len);
    }
}

/**
 * @brief 设置显示窗口
 */
void lcd_set_window(uint16_t x1, uint16_t y1, uint16_t x2, uint16_t y2) {
    /* 列地址设置 */
    lcd_write_cmd(0x2A);
    lcd_write_data(x1 >> 8);
    lcd_write_data(x1 & 0xFF);
    lcd_write_data(x2 >> 8);
    lcd_write_data(x2 & 0xFF);
    
    /* 行地址设置 */
    lcd_write_cmd(0x2B);
    lcd_write_data(y1 >> 8);
    lcd_write_data(y1 & 0xFF);
    lcd_write_data(y2 >> 8);
    lcd_write_data(y2 & 0xFF);
    
    /* 准备写入数据 */
    lcd_write_cmd(0x2C);
}

/**
 * @brief 绘制像素
 */
void lcd_draw_pixel(uint16_t x, uint16_t y, uint16_t color) {
    if (x >= DISP_HOR_RES || y >= DISP_VER_RES) {
        return;
    }
    
    lcd_set_window(x, y, x, y);
    lcd_write_data(color);
}

/**
 * @brief 绘制位图（高性能）
 */
void lcd_draw_bitmap(uint16_t x, uint16_t y, uint16_t w, uint16_t h, const uint16_t *data) {
    if (x >= DISP_HOR_RES || y >= DISP_VER_RES) {
        return;
    }
    
    /* 裁剪 */
    if (x + w > DISP_HOR_RES) w = DISP_HOR_RES - x;
    if (y + h > DISP_VER_RES) h = DISP_VER_RES - y;
    
    lcd_set_window(x, y, x + w - 1, y + h - 1);
    lcd_write_data_bulk(data, (uint32_t)w * h);
}

/**
 * @brief 绘制水平线
 */
void lcd_draw_hline(uint16_t x, uint16_t y, uint16_t w, uint16_t color) {
    lcd_fill_rect(x, y, w, 1, color);
}

/**
 * @brief 绘制垂直线
 */
void lcd_draw_vline(uint16_t x, uint16_t y, uint16_t h, uint16_t color) {
    lcd_fill_rect(x, y, 1, h, color);
}

/**
 * @brief 绘制矩形
 */
void lcd_draw_rect(uint16_t x, uint16_t y, uint16_t w, uint16_t h, uint16_t color) {
    lcd_draw_hline(x, y, w, color);
    lcd_draw_hline(x, y + h - 1, w, color);
    lcd_draw_vline(x, y, h, color);
    lcd_draw_vline(x + w - 1, y, h, color);
}

/**
 * @brief 绘制填充矩形
 */
void lcd_fill_rect(uint16_t x, uint16_t y, uint16_t w, uint16_t h, uint16_t color) {
    if (x >= DISP_HOR_RES || y >= DISP_VER_RES) {
        return;
    }
    
    /* 裁剪 */
    if (x + w > DISP_HOR_RES) w = DISP_HOR_RES - x;
    if (y + h > DISP_VER_RES) h = DISP_VER_RES - y;
    
    lcd_set_window(x, y, x + w - 1, y + h - 1);
    
    /* 使用缓冲区填充 */
    static uint16_t buf[64];
    for (int i = 0; i < 64; i++) {
        buf[i] = color;
    }

    uint32_t total = (uint32_t)w * h;
    for (uint32_t i = 0; i < total; i += 64) {
        uint32_t len = (total - i < 64) ? (total - i) : 64;
        lcd_write_data_bulk(buf, len);
    }
}

#endif /* STM32F103xE || STM32F4 || STM32F7 */
