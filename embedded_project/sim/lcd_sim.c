/**
 * @file lcd_sim.c
 * @brief LCD 模拟器实现 - 使用 SDL2 渲染
 * 
 * 依赖：SDL2
 * 编译：gcc -o sim main.c lcd_sim.c -lSDL2
 */

#include "lcd_sim.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <SDL.h>

/* 向前声明 */
bool lcd_sim_is_running(void);

/* 模拟器状态 */
static SDL_Window *sim_window = NULL;
static SDL_Renderer *sim_renderer = NULL;
static SDL_Texture *sim_texture = NULL;
static uint16_t *sim_framebuffer = NULL;
static bool sim_running = true;

/* 鼠标状态 */
static int16_t mouse_x = -1;
static int16_t mouse_y = -1;
static bool mouse_pressed = false;

/* 窗口标题 */
static const char *window_title = "STM32 LVGL Rust Simulator";

/**
 * @brief 初始化 SDL 模拟器
 */
int lcd_sim_init(void) {
    /* 初始化 SDL */
    if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_EVENTS) < 0) {
        fprintf(stderr, "SDL init failed: %s\n", SDL_GetError());
        return -1;
    }

    /* 创建窗口 */
    sim_window = SDL_CreateWindow(
        window_title,
        SDL_WINDOWPOS_CENTERED,
        SDL_WINDOWPOS_CENTERED,
        SIM_HOR_RES * SIM_SCALE,
        SIM_VER_RES * SIM_SCALE,
        SDL_WINDOW_SHOWN
    );

    if (!sim_window) {
        fprintf(stderr, "SDL window creation failed: %s\n", SDL_GetError());
        return -1;
    }

    /* 创建渲染器 */
    sim_renderer = SDL_CreateRenderer(sim_window, -1, 
        SDL_RENDERER_ACCELERATED | SDL_RENDERER_PRESENTVSYNC);
    
    if (!sim_renderer) {
        fprintf(stderr, "SDL renderer creation failed: %s\n", SDL_GetError());
        return -1;
    }

    /* 创建纹理（RGB565 格式需要转换） */
    sim_texture = SDL_CreateTexture(
        sim_renderer,
        SDL_PIXELFORMAT_RGB24,
        SDL_TEXTUREACCESS_STREAMING,
        SIM_HOR_RES,
        SIM_VER_RES
    );

    if (!sim_texture) {
        fprintf(stderr, "SDL texture creation failed: %s\n", SDL_GetError());
        return -1;
    }

    /* 分配帧缓冲区 */
    sim_framebuffer = (uint16_t *)malloc(SIM_HOR_RES * SIM_VER_RES * sizeof(uint16_t));
    if (!sim_framebuffer) {
        fprintf(stderr, "Framebuffer allocation failed\n");
        return -1;
    }

    /* 初始化为黑色 */
    memset(sim_framebuffer, 0, SIM_HOR_RES * SIM_VER_RES * sizeof(uint16_t));

    printf("LCD Simulator initialized: %dx%d (scale %dx)\n", 
           SIM_HOR_RES, SIM_VER_RES, SIM_SCALE);
    printf("Controls:\n");
    printf("  - Mouse click: Simulate touch\n");
    printf("  - ESC: Exit\n");
    printf("  - R: Reset UI\n");

    return 0;
}

/**
 * @brief RGB565 转 RGB888
 */
static inline void rgb565_to_rgb888(uint16_t rgb565, uint8_t *r, uint8_t *g, uint8_t *b) {
    *r = ((rgb565 >> 11) & 0x1F) << 3;
    *g = ((rgb565 >> 5) & 0x3F) << 2;
    *b = (rgb565 & 0x1F) << 3;
}

/**
 * @brief 刷新屏幕显示
 */
void lcd_sim_flush(int32_t x1, int32_t y1, int32_t x2, int32_t y2, const uint16_t *data) {
    if (!sim_framebuffer || !sim_texture) return;

    /* 复制数据到帧缓冲区 */
    int32_t w = x2 - x1 + 1;
    int32_t h = y2 - y1 + 1;

    for (int32_t y = 0; y < h; y++) {
        memcpy(&sim_framebuffer[(y1 + y) * SIM_HOR_RES + x1], 
               &data[y * w], 
               w * sizeof(uint16_t));
    }

    /* 更新纹理 */
    void *pixels;
    int pitch;
    if (SDL_LockTexture(sim_texture, NULL, &pixels, &pitch) == 0) {
        uint8_t *dst = (uint8_t *)pixels;
        
        /* RGB565 转 RGB888 */
        for (int y = 0; y < SIM_VER_RES; y++) {
            for (int x = 0; x < SIM_HOR_RES; x++) {
                uint16_t pixel = sim_framebuffer[y * SIM_HOR_RES + x];
                uint8_t r, g, b;
                rgb565_to_rgb888(pixel, &r, &g, &b);
                
                dst[0] = r;
                dst[1] = g;
                dst[2] = b;
                dst += 3;
            }
        }
        
        SDL_UnlockTexture(sim_texture);
    }

    /* 渲染到屏幕 */
    SDL_RenderCopy(sim_renderer, sim_texture, NULL, NULL);
    SDL_RenderPresent(sim_renderer);
}

/**
 * @brief 处理 SDL 事件
 */
static void sim_handle_events(void) {
    SDL_Event event;
    
    while (SDL_PollEvent(&event)) {
        switch (event.type) {
            case SDL_QUIT:
                sim_running = false;
                break;
                
            case SDL_KEYDOWN:
                if (event.key.keysym.sym == SDLK_ESCAPE) {
                    sim_running = false;
                }
                break;
                
            case SDL_MOUSEBUTTONDOWN:
                if (event.button.button == SDL_BUTTON_LEFT) {
                    mouse_x = event.button.x / SIM_SCALE;
                    mouse_y = event.button.y / SIM_SCALE;
                    mouse_pressed = true;
                }
                break;
                
            case SDL_MOUSEBUTTONUP:
                if (event.button.button == SDL_BUTTON_LEFT) {
                    mouse_pressed = false;
                }
                break;
                
            case SDL_MOUSEMOTION:
                if (mouse_pressed) {
                    mouse_x = event.motion.x / SIM_SCALE;
                    mouse_y = event.motion.y / SIM_SCALE;
                }
                break;
        }
    }
}

/**
 * @brief 获取触摸状态
 */
bool lcd_sim_get_touch(int16_t *x, int16_t *y, bool *pressed) {
    if (x) *x = mouse_x;
    if (y) *y = mouse_y;
    if (pressed) *pressed = mouse_pressed;
    
    return mouse_pressed;
}

/**
 * @brief 设置窗口标题
 */
void lcd_sim_set_title(const char *title) {
    if (sim_window && title) {
        SDL_SetWindowTitle(sim_window, title);
    }
}

/**
 * @brief 模拟器主循环处理
 */
void lcd_sim_handler(void) {
    sim_handle_events();
}

/**
 * @brief 退出模拟器
 */
void lcd_sim_exit(void) {
    sim_running = false;
    
    if (sim_framebuffer) {
        free(sim_framebuffer);
        sim_framebuffer = NULL;
    }
    
    if (sim_texture) {
        SDL_DestroyTexture(sim_texture);
        sim_texture = NULL;
    }
    
    if (sim_renderer) {
        SDL_DestroyRenderer(sim_renderer);
        sim_renderer = NULL;
    }
    
    if (sim_window) {
        SDL_DestroyWindow(sim_window);
        sim_window = NULL;
    }
    
    SDL_Quit();
}

/**
 * @brief 检查模拟器是否运行中
 */
bool lcd_sim_is_running(void) {
    return sim_running;
}
