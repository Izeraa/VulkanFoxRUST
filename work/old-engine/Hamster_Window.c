//	###################################################################
/*
🐹 Hamster_Window.c — Contexto da engine e loop principal
═══════════════════════════════════════════════════════════════════════
Este arquivo é a "cola" da arquitetura modular.
Define a estrutura real de HwContext e os accessors.

CORREÇÕES APLICADAS:
✅ HwPaths paths (não ponteiro) — consistente em TODO o arquivo
✅ hw_context_get_paths() retorna &ctx->paths
✅ hw_hit_test_callback_ recebe HwContext * (ponteiro)
✅ hw_create() inicializa paths diretamente (não calloc)
✅ hw_destroy() libera paths diretamente (não free)
✅ hw_run() carrega Screen 0 PRIMEIRO
✅ hw_run() cria descriptor pool ANTES da fonte
✅ Includes sem espaços
✅ Comentários quebrados corrigidos

Dependências:
• Hamster_Window.h (API pública)
• Hamster_Parse_internal.h (estrutura HwParseState)
• Hamster_Vulkan_internal.h (estrutura HwVulkanState)
• Hamster_Wayland_internal.h (estrutura HwWaylandState)
• Hamster_Font.h (implementação single-header)
• Hamster_Paths.h (caminhos dinâmicos)
• Hamster_Parse.h (hw_load_main_screen)
• Hamster_Input.h (hw_input_dispatch_click, etc.)
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#define _POSIX_C_SOURCE 199309L
#define HAMSTER_FONT_IMPLEMENTATION

#include "Hamster_Window.h"
#include "Hamster_Render.h"
#include "Hamster_Parse_internal.h"
#include "Hamster_Vulkan_internal.h"
#include "Hamster_Wayland_internal.h"
#include "Hamster_Font.h"
#include "Hamster_Paths.h"
#include "Hamster_Parse.h"
#ifndef VFOX_NO_GLTF
#include "Hamster_Gltf.h"
#endif
#include "Hamster_Input.h"
#include "Hamster_Input_internal.h"
#include "Hamster_Layers.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <stddef.h>
#include <errno.h>
#include <sys/stat.h>

/* ===================================================================
Definição REAL do HwContext
✅ paths é HwPaths (não ponteiro) — consistente com struct
=================================================================== */
struct HwContext {
    HwParseState   *parse;
    HwVulkanState  *vulkan;
    HwWaylandState *wayland;
    HwInputState   *input;
    HwPaths         paths;        /* ✅ NÃO é ponteiro */
    HwElement       elements[HW_MAX_ELEMENTS];
    int             element_count;
    HwUiState       ui;
    HwLayerState    layers;       /* camadas em tempo de execução */
    uint32_t        width, height;
    bool            running;
    bool            active_3d;
    bool            has_activation;   /* mode.conf trouxe activation_call= reconhecida */
    HwLayerMode     activation_mode;  /* modo pedido pela linha de ativação */
    bool            debug_overlay;
    uint32_t        current_screen;
    uint64_t        last_frame_time_ns;
};

/* ===================================================================
ACCESSORS — Parse
=================================================================== */
HwParseState *hw_context_get_parse(HwContext *ctx) {
    return ctx ? ctx->parse : NULL;
}

const HwParseState *hw_context_get_parse_const(const HwContext *ctx) {
    return ctx ? ctx->parse : NULL;
}

/* ===================================================================
ACCESSORS — Vulkan
=================================================================== */
HwVulkanState *hw_context_get_vulkan(HwContext *ctx) {
    return ctx ? ctx->vulkan : NULL;
}

const HwVulkanState *hw_context_get_vulkan_const(const HwContext *ctx) {
    return ctx ? ctx->vulkan : NULL;
}

/* ===================================================================
ACCESSORS — Wayland
=================================================================== */
HwWaylandState *hw_context_get_wayland(HwContext *ctx) {
    return ctx ? ctx->wayland : NULL;
}

const HwWaylandState *hw_context_get_wayland_const(const HwContext *ctx) {
    return ctx ? ctx->wayland : NULL;
}

/* ===================================================================
ACCESSORS — Input
=================================================================== */
HwInputState *hw_context_get_input(HwContext *ctx) {
    return ctx ? ctx->input : NULL;
}

const HwInputState *hw_context_get_input_const(const HwContext *ctx) {
    return ctx ? ctx->input : NULL;
}

/* ===================================================================
✅ ACCESSORS — Paths (caminhos dinâmicos)
RETORNA PONTEIRO para ctx->paths (que NÃO é ponteiro)
=================================================================== */
HwPaths *hw_context_get_paths(HwContext *ctx) {
    return ctx ? &ctx->paths : NULL;   /* ✅ Retorna endereço */
}

const HwPaths *hw_context_get_paths_const(const HwContext *ctx) {
    return ctx ? &ctx->paths : NULL;   /* ✅ Retorna endereço */
}

/* ===================================================================
ACCESSORS — Elementos
=================================================================== */
HwElement *hw_context_get_elements(HwContext *ctx) {
    return ctx ? ctx->elements : NULL;
}

const HwElement *hw_context_get_element_const(const HwContext *ctx, int id) {
    if (!ctx || id < 0 || id >= ctx->element_count) return NULL;
    return &ctx->elements[id];
}

int *hw_context_get_element_count_ptr(HwContext *ctx) {
    return ctx ? &ctx->element_count : NULL;
}

int hw_context_get_element_count(const HwContext *ctx) {
    return ctx ? ctx->element_count : 0;
}

/* ===================================================================
ACCESSORS — UI State
=================================================================== */
HwUiState *hw_context_get_ui_state(HwContext *ctx) {
    return ctx ? &ctx->ui : NULL;
}

/* ===================================================================
ACCESSORS — Camadas
=================================================================== */
HwLayerState *hw_context_get_layers(HwContext *ctx) {
    return ctx ? &ctx->layers : NULL;
}

const HwLayerState *hw_context_get_layers_const(const HwContext *ctx) {
    return ctx ? &ctx->layers : NULL;
}

void hw_context_layers_changed(HwContext *ctx) {
    if (!ctx) return;
    hw_layers_apply_ui(&ctx->layers, &ctx->ui, &ctx->active_3d);
    fprintf(stderr, "[layers] modo=%s faixa=%u..%u (rev %u)\n", hw_layers_mode_name(ctx->layers.mode),
            ctx->layers.min, ctx->layers.max, ctx->layers.revision);
}

const HwUiState *hw_context_get_ui_state_const(const HwContext *ctx) {
    return ctx ? &ctx->ui : NULL;
}

/* ===================================================================
ACCESSORS — 3D
=================================================================== */
bool *hw_context_get_active_3d_ptr(HwContext *ctx) {
    return ctx ? &ctx->active_3d : NULL;
}

/* ===================================================================
ACCESSORS — Dimensões
=================================================================== */
uint32_t hw_context_get_width(HwContext *ctx) {
    if (!ctx) return 0;
    if (ctx->wayland && ctx->wayland->width > 0) return ctx->wayland->width;
    return ctx->width;
}

uint32_t hw_context_get_height(HwContext *ctx) {
    if (!ctx) return 0;
    if (ctx->wayland && ctx->wayland->height > 0) return ctx->wayland->height;
    return ctx->height;
}

bool hw_save_resolution_config(HwContext *ctx) {
    if (!ctx || !ctx->paths.conf_dir) return false;
    uint32_t width = hw_context_get_width(ctx), height = hw_context_get_height(ctx);
    if (!width || !height) return false;
    if (mkdir(ctx->paths.conf_dir, 0755) != 0 && errno != EEXIST) {
        fprintf(stderr, "[config] não consegui criar %s: %s\n", ctx->paths.conf_dir, strerror(errno));
        return false;
    }

    char *path = hw_paths_join(ctx->paths.conf_dir, "conf.txt");
    if (!path) return false;
    size_t tmp_size = strlen(path) + sizeof(".tmp");
    char *tmp_path = (char *)malloc(tmp_size);
    if (!tmp_path) { free(path); return false; }
    snprintf(tmp_path, tmp_size, "%s.tmp", path);

    FILE *in = fopen(path, "r");
    FILE *out = fopen(tmp_path, "w");
    if (!out) {
        fprintf(stderr, "[config] não consegui gravar %s: %s\n", tmp_path, strerror(errno));
        if (in) fclose(in);
        free(path); free(tmp_path); return false;
    }

    bool ok = true;
    if (in) {
        char line[1024];
        while (fgets(line, sizeof(line), in)) {
            if (!strncmp(line, "ui_name=", 8) ||
                !strncmp(line, "turtle_backend=", 15) ||
                !strncmp(line, "data_format=", 12) ||
                !strncmp(line, "window_width=", 13) ||
                !strncmp(line, "window_height=", 14) ||
                !strncmp(line, "resolution=", 11) ||
                !strncmp(line, "layout_mode=", 12)) continue;
            if (fputs(line, out) == EOF) { ok = false; break; }
        }
        if (ferror(in)) ok = false;
        fclose(in);
    }
    const char *layout_mode = ctx->ui.layout_mode == HW_LAYOUT_DESKTOP ? "pc" :
                              ctx->ui.layout_mode == HW_LAYOUT_MOBILE ? "cell" : "auto";
    if (ok && fprintf(out,
        "# Squirrel UI — dimensões atuais da janela (Wayland)\n"
        "ui_name=Squirrel\n"
        "turtle_backend=TurtleBackend.bin\ndata_format=DataRabbit\ndynamic_backends=disabled\n"
        "window_width=%u\nwindow_height=%u\nresolution=%ux%u\nlayout_mode=%s\n",
        width, height, width, height, layout_mode) < 0) ok = false;
    if (fclose(out) != 0) ok = false;
    if (ok && rename(tmp_path, path) != 0) {
        fprintf(stderr, "[config] não consegui atualizar %s: %s\n", path, strerror(errno));
        ok = false;
    }
    if (!ok) remove(tmp_path);
    else fprintf(stderr, "[config] resolução da Squirrel UI salva: %ux%u\n", width, height);
    free(path); free(tmp_path);
    return ok;
}

static void hw_load_layout_mode_config_(HwContext *ctx) {
    if (!ctx || !ctx->paths.conf_dir) return;
    char *path = hw_paths_join(ctx->paths.conf_dir, "conf.txt");
    if (!path) return;
    FILE *file = fopen(path, "r");
    free(path);
    char line[256];
    if (file) {
        while (fgets(line, sizeof(line), file)) {
            if (strncmp(line, "layout_mode=", 12) != 0) continue;
            char *value = line + 12;
            value[strcspn(value, "\r\n")] = '\0';
            if (!strcmp(value, "pc") || !strcmp(value, "desktop")) ctx->ui.layout_mode = HW_LAYOUT_DESKTOP;
            else if (!strcmp(value, "cell") || !strcmp(value, "mobile")) ctx->ui.layout_mode = HW_LAYOUT_MOBILE;
            else ctx->ui.layout_mode = HW_LAYOUT_AUTO;
            break;
        }
        fclose(file);
    }

    /* mode.conf seleciona a faixa ativa (2D, 3D, 200L, 1D ou 9L). */
    char *mode_path = hw_paths_join(ctx->paths.conf_dir, "mode.conf");
    FILE *mode_file = mode_path ? fopen(mode_path, "r") : NULL;
    free(mode_path);
    if (!mode_file && ctx->paths.root) {
        mode_path = hw_paths_join(ctx->paths.root, "conf/mode.conf");
        mode_file = mode_path ? fopen(mode_path, "r") : NULL;
        free(mode_path);
    }
    if (!mode_file) return;
    uint32_t min_layer = ctx->ui.active_layer_min, max_layer = ctx->ui.active_layer_max;
    while (fgets(line, sizeof(line), mode_file)) {
        if (!strncmp(line, "layer_min=", 10)) min_layer = (uint32_t)strtoul(line + 10, NULL, 10);
        else if (!strncmp(line, "layer_max=", 10)) max_layer = (uint32_t)strtoul(line + 10, NULL, 10);
        else if (!strncmp(line, "activation_call=", 16)) {
            /* Linha de ativação do build (2D_Activate(), 3D_Activate(), ...):
               decide o que a engine liga. Modos sem 3D ficam com a UI leve. */
            char *call = line + 16;
            call[strcspn(call, "\r\n")] = '\0';
            HwLayerMode am;
            if (hw_layers_mode_from_activation(call, &am)) {
                ctx->activation_mode = am;
                ctx->has_activation = true;
                fprintf(stderr, "[mode] linha de ativação: %s\n", call);
            } else if (*call) {
                fprintf(stderr, "[mode] aviso: linha de ativação desconhecida: '%s'\n", call);
            }
        }
    }
    fclose(mode_file);
    if (min_layer >= HW_LAYER_MIN && max_layer <= HW_LAYER_MAX && min_layer <= max_layer) {
        ctx->ui.active_layer_min = min_layer;
        ctx->ui.active_layer_max = max_layer;
        if (min_layer <= HW_LAYER_3D_MAX) ctx->active_3d = true;
        fprintf(stderr, "[mode] camadas ativas: %u-%u\n", min_layer, max_layer);
    }
}

/* ===================================================================
ACCESSORS — Wayland objects
=================================================================== */
struct wl_display *hw_context_get_wl_display(HwContext *ctx) {
    return ctx && ctx->wayland ? ctx->wayland->display : NULL;
}

struct wl_surface *hw_context_get_wl_surface(HwContext *ctx) {
    return ctx && ctx->wayland ? ctx->wayland->surface : NULL;
}

/* ===================================================================
Recuperar HwContext a partir de HwWaylandState
=================================================================== */
HwContext *hw_context_from_wayland_state(HwWaylandState *wl) {
    if (!wl) return NULL;
    return (HwContext *)((char *)wl - offsetof(HwContext, wayland));
}

/* ===================================================================
Ações de janela
=================================================================== */
void hw_context_minimize_window(HwContext *ctx) {
    if (ctx && ctx->wayland) hw_wayland_minimize(ctx);
}

void hw_context_maximize_window(HwContext *ctx) {
    if (ctx && ctx->wayland) hw_wayland_maximize(ctx);
}

void hw_context_toggle_maximize_window(HwContext *ctx) {
    if (ctx && ctx->wayland) hw_wayland_toggle_maximize(ctx);
}

void hw_context_stop(HwContext *ctx) {
    if (ctx) {
        ctx->running = false;
        if (ctx->wayland) ctx->wayland->running = false;
    }
}

void hw_context_wait_vulkan_idle(HwContext *ctx) {
    if (ctx && ctx->vulkan) hw_vulkan_wait_idle(ctx);
}

uint32_t hw_context_get_modifiers(HwContext *ctx) {
    (void)ctx;
    return 0;
}

/* ===================================================================
CICLO DE VIDA
=================================================================== */
static uint64_t hw_get_time_ns_(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

/* ===================================================================
✅ MODIFICADO: hw_create inicializa paths DIRETAMENTE (não ponteiro)
=================================================================== */
HwContext *hw_create(uint32_t width, uint32_t height) {
    HwContext *ctx = (HwContext *)calloc(1, sizeof(HwContext));
    if (!ctx) return NULL;

    ctx->width = width;
    ctx->height = height;
    ctx->running = false;
    ctx->active_3d = false;
    ctx->debug_overlay = false;
    ctx->current_screen = 0;
    ctx->ui.dropdown_open_id = -1;
    ctx->ui.sidebar_open_id = -1;
    ctx->ui.sidebar_closed_id = -1;
    ctx->ui.layout_mode = HW_LAYOUT_AUTO;
    ctx->ui.active_layer_min = HW_LAYER_MIN;
    ctx->ui.active_layer_max = 200;
    ctx->ui.responsive_enabled = true;
    ctx->ui.mobile_sidebars_hamburger = true;
    ctx->ui.mobile_docks_hamburger = true;
    ctx->ui.focused_id = -1;
    ctx->ui.hovered_id = -1;

    ctx->parse = (HwParseState *)calloc(1, sizeof(HwParseState));
    ctx->vulkan = (HwVulkanState *)calloc(1, sizeof(HwVulkanState));
    ctx->wayland = (HwWaylandState *)calloc(1, sizeof(HwWaylandState));
    ctx->input = (HwInputState *)calloc(1, sizeof(HwInputState));

    /* ✅ paths NÃO é ponteiro — inicializa diretamente */
    if (hw_paths_init(&ctx->paths) != 0) {
        fprintf(stderr, "[hamster] erro ao inicializar caminhos\n");
        hw_destroy(ctx);
        return NULL;
    }

    hw_load_layout_mode_config_(ctx);

    /* Camadas em execução: parte do que o mode.conf antigo já deixou em ui.active_layer_*
       e lê o mode.conf novo (escondidas, travadas, nomes) por cima. */
    hw_layers_init(&ctx->layers, HW_LMODE_3DMAX);
    hw_layers_import_range(&ctx->layers, ctx->ui.active_layer_min, ctx->ui.active_layer_max);
    if (ctx->has_activation) hw_layers_set_mode(&ctx->layers, ctx->activation_mode);
    {
        char *layers_path = hw_paths_join(ctx->paths.conf_dir, "mode.conf");
        if (layers_path) { hw_layers_load(&ctx->layers, layers_path); free(layers_path); }
    }
    if (ctx->has_activation) {
        uint32_t amin = 0, amax = 0;
        if (hw_layers_mode_range(ctx->activation_mode, &amin, &amax) &&
            (amin != ctx->layers.min || amax != ctx->layers.max))
            fprintf(stderr, "[mode] aviso: camadas %u-%u do mode.conf diferem da linha de ativação (%u-%u); valem as do mode.conf\n",
                    ctx->layers.min, ctx->layers.max, amin, amax);
    }
    hw_layers_apply_ui(&ctx->layers, &ctx->ui, &ctx->active_3d);
    fprintf(stderr, "[mode] %s — 3D %s\n", hw_layers_mode_name(ctx->layers.mode),
            ctx->active_3d ? "ligado" : "desligado (UI leve)");

    if (!ctx->parse || !ctx->vulkan || !ctx->wayland || !ctx->input) {
        hw_destroy(ctx);
        return NULL;
    }

    /* Turtle/Hare são plugins compartilhados ao lado do executável.
       A UI continua abrindo se um backend opcional não estiver presente. */
    (void)hw_load_runtime_backends(ctx);

    ctx->last_frame_time_ns = hw_get_time_ns_();
    fprintf(stderr, "[hamster] contexto criado (%ux%u)\n", width, height);
    return ctx;
}

/* ===================================================================
✅ MODIFICADO: hw_destroy libera paths DIRETAMENTE (não ponteiro)
=================================================================== */
void hw_destroy(HwContext *ctx) {
    if (!ctx) return;

#ifndef VFOX_NO_GLTF
    hw_gltf_release_all(ctx);
#endif
    fprintf(stderr, "[hamster] destruindo contexto...\n");

    if (ctx->vulkan) {
        hw_vulkan_destroy(ctx);
        free(ctx->vulkan);
        ctx->vulkan = NULL;
    }

    if (ctx->wayland) {
        hw_wayland_destroy(ctx);
        free(ctx->wayland);
        ctx->wayland = NULL;
    }

    if (ctx->input) {
        free(ctx->input);
        ctx->input = NULL;
    }

    /* ✅ paths NÃO é ponteiro — libera diretamente */
    hw_paths_destroy(&ctx->paths);

    if (ctx->parse) {
        hw_unload_runtime_backends(ctx);
        free(ctx->parse->vert_spv);
        free(ctx->parse->frag_spv);
        free(ctx->parse->textfrag_spv);
        free(ctx->parse->backend_blob);
        free(ctx->parse->extras_blob);
        free(ctx->parse->basic_blob);
        free(ctx->parse->eagleheart_blob);
        free(ctx->parse->dbheart_blob);
        free(ctx->parse->rabbit_txt_blob);

        if (ctx->parse->style_lines) {
            for (size_t i = 0; i < ctx->parse->style_line_count; i++)
                free(ctx->parse->style_lines[i]);
            free(ctx->parse->style_lines);
        }

        for (uint32_t i = 0; i < ctx->parse->module_count; i++) {
            if (ctx->parse->modules[i].handle) hw_unload_module(ctx, i);
        }

        free(ctx->parse);
        ctx->parse = NULL;
    }

    free(ctx);
    fprintf(stderr, "[hamster] contexto destruído\n");
}

/* ===================================================================
API PÚBLICA — 3D
=================================================================== */
void hw_activate_3d(HwContext *ctx) {
    if (ctx) ctx->active_3d = true;
}

void hw_deactivate_3d(HwContext *ctx) {
    if (ctx) ctx->active_3d = false;
}

bool hw_is_3d_active(const HwContext *ctx) {
    return ctx ? ctx->active_3d : false;
}

/* ===================================================================
API PÚBLICA — Consultas
=================================================================== */
const HwUiState *hw_get_ui_state(const HwContext *ctx) {
    return ctx ? &ctx->ui : NULL;
}

int hw_get_element_count(const HwContext *ctx) {
    return ctx ? ctx->element_count : 0;
}

const HwElement *hw_get_element(const HwContext *ctx, int index) {
    if (!ctx || index < 0 || index >= ctx->element_count) return NULL;
    return &ctx->elements[index];
}

int hw_find_element(const HwContext *ctx, const char *id) {
    if (!ctx || !id) return -1;
    for (int i = 0; i < ctx->element_count; i++)
        if (strcmp(ctx->elements[i].id, id) == 0) return i;
    return -1;
}

void hw_set_debug_overlay(HwContext *ctx, bool enabled) {
    if (ctx) ctx->debug_overlay = enabled;
}

int hw_get_animation_count(const HwContext *ctx) {
    return hw_input_get_animation_count(ctx);
}

/* ===================================================================
LOOP PRINCIPAL
✅ CORRIGIDO: hw_hit_test_callback_ recebe HwContext * (ponteiro)
✅ NOVO: Carrega Screen 0 (main/home) PRIMEIRO
✅ NOVO: Cria descriptor pool ANTES de carregar fonte
✅ NOVO: Usa hw_render_hit_test para hit-test real
=================================================================== */
static int hw_hit_test_callback_(HwContext *ctx, float x, float y) {
    /* ✅ Agora recebe ponteiro e usa hit-test real */
    return hw_render_hit_test(ctx, x, y);
}

static void hw_dispatch_click_callback_(HwContext *ctx, int idx) {
    hw_input_dispatch_click(ctx, idx);
}

static void hw_on_key_callback_(HwContext *ctx, uint32_t keysym) {
    hw_input_dispatch_key(ctx, keysym);
}

int hw_run(HwContext *ctx) {
    if (!ctx) return -1;

    if (hw_backend_is_loaded(ctx, "Turtle")) {
        int next_screen = hw_turtle_screen_next(ctx);
        if (next_screen >= 0)
            fprintf(stderr, "[squirrel] Turtle leu Screen/; próximo índice disponível: %d\n", next_screen);
    }

    /* ✅ NOVO: Carrega Screen 0 (main/home) PRIMEIRO */
    fprintf(stderr, "[hamster] carregando Screen 0 (main/home)...\n");
    if (!hw_load_main_screen(ctx)) {
        fprintf(stderr, "[hamster] aviso: Screen 0 não carregada, continuando...\n");
    }

    if (hw_wayland_init(ctx) != 0) {
        fprintf(stderr, "[hamster] erro ao inicializar Wayland\n");
        return -1;
    }

    HwWaylandInputCallbacks cbs = {
        .hit_test = hw_hit_test_callback_,
        .dispatch_click = hw_dispatch_click_callback_,
        .on_key = hw_on_key_callback_
    };
    hw_wayland_set_input_callbacks(ctx, &cbs);

    if (hw_vulkan_init(ctx) != 0) {
        fprintf(stderr, "[hamster] erro ao inicializar Vulkan\n");
        return -1;
    }

    /* ✅ NOVO: Cria descriptor pool ANTES de carregar a fonte */
    if (hw_vulkan_create_descriptor_pool(ctx) != 0) {
        fprintf(stderr, "[hamster] erro ao criar descriptor pool\n");
        return -1;
    }

    /* Carrega fonte */
    const char *font_path = hw_parse_get_font_path(ctx);
    HwFont *font = NULL;
    if (font_path) {
        font = hw_font_load(
            ctx->vulkan->device,
            ctx->vulkan->phys,
            ctx->vulkan->queue_family,
            ctx->vulkan->queue,
            font_path,
            16.0f
        );
        if (font) {
            hw_vulkan_set_font(ctx, font);
            hw_font_create_descriptor(font, ctx->vulkan->desc_pool);
        }
    }

    if (hw_vulkan_create_pipelines(ctx) != 0 ||
        hw_vulkan_create_framebuffers(ctx) != 0 ||
        hw_vulkan_create_commands(ctx) != 0 ||
        hw_vulkan_create_sync(ctx) != 0 ||
        hw_vulkan_create_vertex_buffers(ctx) != 0) {
        fprintf(stderr, "[hamster] erro ao criar recursos Vulkan\n");
        return -1;
    }

    ctx->running = true;
    fprintf(stderr, "[hamster] loop principal iniciado\n");

    while (ctx->running && hw_wayland_is_running(ctx)) {
        hw_wayland_dispatch(ctx);

        if (hw_wayland_framebuffer_resized(ctx)) {
            hw_wayland_clear_resize_flag(ctx);
            hw_save_resolution_config(ctx);
            hw_ui_layout(ctx, hw_context_get_width(ctx), hw_context_get_height(ctx));
            if (hw_vulkan_recreate_swapchain(ctx) != 0) break;
        }

        uint64_t now = hw_get_time_ns_();
        float delta_ms = (float)(now - ctx->last_frame_time_ns) / 1000000.0f;
        ctx->last_frame_time_ns = now;

        hw_input_tick_animations(ctx, delta_ms);

        int result = hw_vulkan_render_frame(ctx);
        if (result == 1) {
            if (hw_vulkan_recreate_swapchain(ctx) != 0) break;
        } else if (result < 0) {
            break;
        }
    }

    fprintf(stderr, "[hamster] loop principal encerrado\n");
    return 0;
}

void hw_stop(HwContext *ctx) {
    hw_context_stop(ctx);
}
