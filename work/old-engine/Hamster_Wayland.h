//	###################################################################
/*
🐹 Hamster_Wayland.h — Módulo Wayland da engine VulkanFox
═══════════════════════════════════════════════════════════════════════
Responsabilidades:
• Conexão com Wayland display
• Registry e bind de globals (compositor, xdg_wm_base, seat)
• Criação de surface e xdg_toplevel
• Listeners de pointer (enter, leave, motion, button, axis)
• Listeners de keyboard (keymap, key, modifiers)
• Listeners de seat (capabilities)
• Callbacks de janela (ping, configure, close)

CORREÇÕES APLICADAS:
✅ HwWaylandInputCallbacks: hit_test e dispatch_click recebem
   HwContext * (ponteiro) em vez de HwContext (por valor)
✅ Comentários quebrados (barra-asterisco no lugar errado) corrigidos

Dependências:
• Hamster_Types.h (tipos base)

ARQUITETURA:
Este módulo NÃO conhece a implementação de hit-test ou dispatch.
Ele usa function pointers registrados em HwContext pelo Hamster_Window.c.
Isso evita dependência circular e permite testar isoladamente.
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#ifndef HAMSTER_WAYLAND_H
#define HAMSTER_WAYLAND_H

#include "Hamster_Types.h"

#ifdef __cplusplus
extern "C" {
#endif

/* ===================================================================
Forward declarations — Wayland (evita incluir <wayland-client.h>)
=================================================================== */
struct wl_display;
struct wl_registry;
struct wl_compositor;
struct wl_surface;
struct wl_seat;
struct wl_pointer;
struct wl_keyboard;

struct xdg_wm_base;
struct xdg_surface;
struct xdg_toplevel;

struct xkb_context;
struct xkb_keymap;
struct xkb_state;

/* ===================================================================
Callbacks de Input (registrados pelo Hamster_Window.c)

O módulo Wayland precisa chamar hit-test e dispatch de clicks,
mas não pode depender diretamente do módulo Input (circular).
Solução: function pointers registrados no contexto.

✅ CORREÇÃO: hit_test e dispatch_click recebem HwContext *
(não HwContext por valor, que é impossível para tipo opaco)
=================================================================== */
typedef struct {
    /* Hit-test: retorna índice do elemento em (x,y) ou -1 */
    int  (*hit_test)(HwContext *ctx, float x, float y);
    /* Dispatch de click no elemento idx */
    void (*dispatch_click)(HwContext *ctx, int idx);
    /* Callback de tecla pressionada (opcional) */
    void (*on_key)(HwContext *ctx, uint32_t keysym);
} HwWaylandInputCallbacks;

/* ===================================================================
API PÚBLICA — Ciclo de vida
=================================================================== */
/* Inicializa Wayland: conecta, cria surface, xdg_toplevel, etc.
   Retorna 0 em sucesso, -1 em erro. */
int hw_wayland_init(HwContext *ctx);

/* Libera todos os recursos Wayland */
void hw_wayland_destroy(HwContext *ctx);

/* Dispatch de eventos Wayland (chamar no loop principal) */
void hw_wayland_dispatch(HwContext *ctx);

/* ===================================================================
API PÚBLICA — Configuração da janela
=================================================================== */
/* Define título da janela */
void hw_wayland_set_title(HwContext *ctx, const char *title);

/* Define app_id da janela */
void hw_wayland_set_app_id(HwContext *ctx, const char *app_id);

/* Minimiza a janela */
void hw_wayland_minimize(HwContext *ctx);

/* Maximiza a janela */
void hw_wayland_maximize(HwContext *ctx);
void hw_wayland_toggle_maximize(HwContext *ctx);

/* ===================================================================
API PÚBLICA — Callbacks
=================================================================== */
/* Registra callbacks de input (chamar após hw_create) */
void hw_wayland_set_input_callbacks(HwContext *ctx,
                                    const HwWaylandInputCallbacks *callbacks);

/* ===================================================================
API PÚBLICA — Query
=================================================================== */
/* Query: framebuffer foi redimensionado? */
bool hw_wayland_framebuffer_resized(const HwContext *ctx);

/* Query: limpa flag de redimensionamento */
void hw_wayland_clear_resize_flag(HwContext *ctx);

/* Query: largura/altura atual da janela */
uint32_t hw_wayland_get_width(const HwContext *ctx);
uint32_t hw_wayland_get_height(const HwContext *ctx);

/* Query: janela está rodando? */
bool hw_wayland_is_running(const HwContext *ctx);

/* Query: para a janela */
void hw_wayland_stop(HwContext *ctx);

#ifdef __cplusplus
}
#endif

#endif /* HAMSTER_WAYLAND_H */