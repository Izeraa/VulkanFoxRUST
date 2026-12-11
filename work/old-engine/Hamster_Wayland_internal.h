//	###################################################################
/*
🐹 Hamster_Wayland_internal.h — Definição interna da estrutura HwWaylandState
═══════════════════════════════════════════════════════════════════════
Este header é usado APENAS pelo Hamster_Window.c para alocar/liberar o estado,
e pelo Hamster_Wayland.c para acessar os campos internos.
NÃO deve ser incluído por outros módulos — use Hamster_Wayland.h (API pública).

CORREÇÕES APLICADAS:
✅ Comentários quebrados corrigidos (barra-asterisco no lugar errado)

IMPORTANTE:
Esta estrutura precisa ser nomeada:
    typedef struct HwWaylandState { ... } HwWaylandState;

NÃO use struct anônima aqui, porque Hamster_Window.c precisa
declarar/definir ponteiros compatíveis com HwWaylandState*.
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#ifndef HAMSTER_WAYLAND_INTERNAL_H
#define HAMSTER_WAYLAND_INTERNAL_H

#include <wayland-client.h>
#include <xkbcommon/xkbcommon.h>
#include "Hamster_Types.h"
#include "Hamster_Wayland.h"

#ifdef __cplusplus
extern "C" {
#endif

/* ===================================================================
Estrutura interna do estado Wayland
=================================================================== */
typedef struct HwWaylandState {
    /* ---------------------------------------------------------------
    Wayland objects
    --------------------------------------------------------------- */
    struct wl_display    *display;
    struct wl_registry   *registry;
    struct wl_compositor *compositor;
    struct wl_surface    *surface;
    struct wl_seat       *seat;
    struct wl_pointer    *pointer;
    struct wl_keyboard   *keyboard;

    struct xdg_wm_base   *xdg_wm_base;
    struct xdg_surface   *xdg_surface;
    struct xdg_toplevel  *xdg_toplevel;

    /* ---------------------------------------------------------------
    Estado
    --------------------------------------------------------------- */
    uint32_t width;
    uint32_t height;
    bool     running;
    bool     framebuffer_resized;
    bool     maximized;

    /* ---------------------------------------------------------------
    Input
    --------------------------------------------------------------- */
    float    mouse_x;
    float    mouse_y;

    struct xkb_context *xkb_ctx;
    struct xkb_keymap  *xkb_keymap;
    struct xkb_state   *xkb_state;

    /* ---------------------------------------------------------------
    Callbacks de input (registrados externamente)
    --------------------------------------------------------------- */
    HwWaylandInputCallbacks input_callbacks;
} HwWaylandState;

#ifdef __cplusplus
}
#endif

#endif /* HAMSTER_WAYLAND_INTERNAL_H */