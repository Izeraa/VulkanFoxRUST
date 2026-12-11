//	###################################################################
/*
🐹 Hamster_Window.h — API pública da engine VulkanFox
═══════════════════════════════════════════════════════════════════════
Este é o header principal da engine.
Ele expõe:
• Ciclo de vida (create/destroy/run/stop)
• Accessors para o contexto (elementos, UI state, dimensões)
• Integração com Wayland e Vulkan
• Sistema de 3D
• Consulta de elementos
• ✅ Caminhos dinâmicos (HwPaths)

CORREÇÕES APLICADAS:
✅ Comentários quebrados corrigidos (barra-asterisco no lugar errado)
✅ Alinhado com Hamster_Window.c (paths é HwPaths, não ponteiro)
✅ hw_context_get_paths() retorna &ctx->paths

Dependências:
• Hamster_Types.h (tipos base)
• Hamster_Paths.h (caminhos dinâmicos)
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#ifndef HAMSTER_WINDOW_H
#define HAMSTER_WINDOW_H

#include "Hamster_Types.h"
#include "Hamster_Paths.h"
#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ===================================================================
Forward declarations — Wayland (evita incluir <wayland-client.h>)
=================================================================== */
struct wl_display;
struct wl_surface;

/* ===================================================================
API PÚBLICA — Ciclo de vida
=================================================================== */
/* Cria o contexto da engine com as dimensões iniciais.
   Inicializa todos os sub-estados (Parse, Vulkan, Wayland, Input, Paths).
   Retorna NULL em erro. */
HwContext *hw_create(uint32_t width, uint32_t height);

/* Libera todos os recursos da engine.
   Libera: Vulkan, Wayland, Input, Parse, Paths. */
void hw_destroy(HwContext *ctx);

/* Executa o loop principal (Wayland + Vulkan).
   ✅ Carrega Screen 0 (main/home) PRIMEIRO.
   Retorna 0 em sucesso, -1 em erro. */
int hw_run(HwContext *ctx);

/* Para o loop principal (chamado por ESC, btn_close, etc.). */
void hw_stop(HwContext *ctx);

/* ===================================================================
API PÚBLICA — Accessors: Parse
=================================================================== */
struct HwParseState;
struct HwParseState *hw_context_get_parse(HwContext *ctx);
const struct HwParseState *hw_context_get_parse_const(const HwContext *ctx);

/* ===================================================================
API PÚBLICA — Accessors: Vulkan
=================================================================== */
struct HwVulkanState;
struct HwVulkanState *hw_context_get_vulkan(HwContext *ctx);
const struct HwVulkanState *hw_context_get_vulkan_const(const HwContext *ctx);

/* ===================================================================
API PÚBLICA — Accessors: Wayland
=================================================================== */
struct HwWaylandState;
struct HwWaylandState *hw_context_get_wayland(HwContext *ctx);
const struct HwWaylandState *hw_context_get_wayland_const(const HwContext *ctx);

/* ===================================================================
API PÚBLICA — Accessors: Input
=================================================================== */
struct HwInputState;
struct HwInputState *hw_context_get_input(HwContext *ctx);
const struct HwInputState *hw_context_get_input_const(const HwContext *ctx);

/* ===================================================================
API PÚBLICA — Accessors: Camadas (HwLayerState, ver Hamster_Layers.h)
=================================================================== */
struct HwLayerState;
struct HwLayerState *hw_context_get_layers(HwContext *ctx);
const struct HwLayerState *hw_context_get_layers_const(const HwContext *ctx);
/* Chamar depois de mudar as camadas: copia a faixa ativa para o HwUiState. */
void hw_context_layers_changed(HwContext *ctx);

/* ===================================================================
API PÚBLICA — Accessors: Elementos
=================================================================== */
HwElement *hw_context_get_elements(HwContext *ctx);
const HwElement *hw_context_get_element_const(const HwContext *ctx, int id);
int *hw_context_get_element_count_ptr(HwContext *ctx);
int hw_context_get_element_count(const HwContext *ctx);

/* ===================================================================
API PÚBLICA — Accessors: UI State
=================================================================== */
HwUiState *hw_context_get_ui_state(HwContext *ctx);
const HwUiState *hw_context_get_ui_state_const(const HwContext *ctx);
void hw_ui_set_layout_mode(HwContext *ctx, HwLayoutMode mode);
void hw_auto_mode(HwContext *ctx);
void hw_pc_mode(HwContext *ctx);
void hw_cell_mode(HwContext *ctx);

/* ===================================================================
API PÚBLICA — Accessors: 3D
=================================================================== */
bool *hw_context_get_active_3d_ptr(HwContext *ctx);

/* ===================================================================
API PÚBLICA — Accessors: Dimensões
=================================================================== */
uint32_t hw_context_get_width(HwContext *ctx);
uint32_t hw_context_get_height(HwContext *ctx);
bool hw_save_resolution_config(HwContext *ctx);

/* ===================================================================
API PÚBLICA — Accessors: Wayland objects
=================================================================== */
struct wl_display *hw_context_get_wl_display(HwContext *ctx);
struct wl_surface *hw_context_get_wl_surface(HwContext *ctx);

/* ===================================================================
✅ Accessors: Paths (caminhos dinâmicos)
=================================================================== */
/* Retorna o ponteiro para a estrutura de caminhos dinâmicos.
   Usado por Hamster_Parse.c, Hamster_Font.h, etc. para resolver
   caminhos absolutos em runtime (descobertos via /proc/self/exe).

   IMPORTANTE: Em Hamster_Window.c, paths é HwPaths (não ponteiro),
   então esta função retorna &ctx->paths. */
HwPaths *hw_context_get_paths(HwContext *ctx);
const HwPaths *hw_context_get_paths_const(const HwContext *ctx);

/* ===================================================================
API PÚBLICA — Recuperação de contexto
=================================================================== */
/* Recupera o HwContext a partir de um HwWaylandState.
   Usado pelos callbacks do Wayland para acessar o contexto. */
HwContext *hw_context_from_wayland_state(struct HwWaylandState *wl);

/* ===================================================================
API PÚBLICA — Ações de janela
=================================================================== */
void hw_context_minimize_window(HwContext *ctx);
void hw_context_maximize_window(HwContext *ctx);
void hw_context_toggle_maximize_window(HwContext *ctx);
void hw_context_stop(HwContext *ctx);
void hw_context_wait_vulkan_idle(HwContext *ctx);
uint32_t hw_context_get_modifiers(HwContext *ctx);

/* ===================================================================
API PÚBLICA — 3D
=================================================================== */
void hw_activate_3d(HwContext *ctx);
void hw_deactivate_3d(HwContext *ctx);
bool hw_is_3d_active(const HwContext *ctx);

/* ===================================================================
API PÚBLICA — Consultas
=================================================================== */
const HwUiState *hw_get_ui_state(const HwContext *ctx);
int hw_get_element_count(const HwContext *ctx);
const HwElement *hw_get_element(const HwContext *ctx, int index);
int hw_find_element(const HwContext *ctx, const char *id);
void hw_set_debug_overlay(HwContext *ctx, bool enabled);
int hw_get_animation_count(const HwContext *ctx);

#ifdef __cplusplus
}
#endif

#endif /* HAMSTER_WINDOW_H */
