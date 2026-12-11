//	###################################################################
/*
🐹 Hamster_Wayland.c — Implementação do módulo Wayland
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
✅ Includes sem espaços (ex: <stdio.h > → <stdio.h>)
✅ Operador lógico corrigido: " & & " → "&&"
✅ Nome da função corrigido: "seat_cap s" → "seat_caps"
✅ Comentários de bloco fechados corretamente (comentarios de bloco)
✅ Ponteiros e casts verificados para evitar warnings

Dependências:
• Hamster_Wayland.h / Hamster_Wayland_internal.h
• Hamster_Window.h (para hw_context_from_wayland_state)
• wayland-client, xkbcommon, xdg-shell-client-protocol
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#include "Hamster_Wayland.h"
#include "Hamster_Wayland_internal.h"
#include "Hamster_Window.h"
#include <wayland-client.h>
#include <xkbcommon/xkbcommon.h>
#include <linux/input-event-codes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/mman.h>
#include "xdg-shell-client-protocol.h"

/* ===================================================================
Helpers
=================================================================== */
static inline HwWaylandState *hw_wl_state(HwContext *ctx) {
    extern HwWaylandState *hw_context_get_wayland(HwContext *ctx);
    return hw_context_get_wayland(ctx);
}

/* ===================================================================
Registry callbacks
=================================================================== */
static void wl_reg_global(void *data, struct wl_registry *r,
                          uint32_t name, const char *iface, uint32_t ver) {
    HwWaylandState *wl = (HwWaylandState *)data;
    if (!strcmp(iface, wl_compositor_interface.name)) {
        uint32_t v = ver < 4 ? ver : 4;
        wl->compositor = wl_registry_bind(r, name, &wl_compositor_interface, v);
    } else if (!strcmp(iface, xdg_wm_base_interface.name)) {
        uint32_t v = ver < 1 ? ver : 1;
        wl->xdg_wm_base = wl_registry_bind(r, name, &xdg_wm_base_interface, v);
    } else if (!strcmp(iface, wl_seat_interface.name)) {
        uint32_t v = ver < 7 ? ver : 7;
        wl->seat = wl_registry_bind(r, name, &wl_seat_interface, v);
    }
}

static void wl_reg_remove(void *data, struct wl_registry *r, uint32_t n) {
    (void)data; (void)r; (void)n;
}

static const struct wl_registry_listener registry_listener = {
    .global = wl_reg_global,
    .global_remove = wl_reg_remove
};

/* ===================================================================
XDG callbacks
=================================================================== */
static void wm_ping(void *data, struct xdg_wm_base *b, uint32_t serial) {
    (void)data;
    xdg_wm_base_pong(b, serial);
}

static const struct xdg_wm_base_listener wm_listener = {
    .ping = wm_ping
};

static void surf_conf(void *data, struct xdg_surface *s, uint32_t serial) {
    HwWaylandState *wl = (HwWaylandState *)data;
    xdg_surface_ack_configure(s, serial);
    wl->framebuffer_resized = true;
}

static const struct xdg_surface_listener surf_listener = {
    .configure = surf_conf
};

static void tl_conf(void *data, struct xdg_toplevel *t,
                    int32_t w, int32_t h, struct wl_array *states) {
    (void)t;
    HwWaylandState *wl = (HwWaylandState *)data;
    wl->maximized = false;
    if (states) {
        uint32_t *state;
        wl_array_for_each(state, states) {
            if (*state == XDG_TOPLEVEL_STATE_MAXIMIZED) wl->maximized = true;
        }
    }
    if (w > 0 && h > 0) {
        wl->width = (uint32_t)w;
        wl->height = (uint32_t)h;
        wl->framebuffer_resized = true;
    }
}

static void tl_close(void *data, struct xdg_toplevel *t) {
    (void)t;
    HwWaylandState *wl = (HwWaylandState *)data;
    wl->running = false;
}

static void tl_conf_bounds(void *data, struct xdg_toplevel *t,
                           int32_t w, int32_t h) {
    (void)data; (void)t; (void)w; (void)h;
}

static void tl_wm_caps(void *data, struct xdg_toplevel *t,
                       struct wl_array *caps) {
    (void)data; (void)t; (void)caps;
}

static const struct xdg_toplevel_listener tl_listener = {
    .configure = tl_conf,
    .close = tl_close,
    .configure_bounds = tl_conf_bounds,
    .wm_capabilities = tl_wm_caps
};

/* ===================================================================
Pointer callbacks
=================================================================== */
static void ptr_enter(void *data, struct wl_pointer *p, uint32_t serial,
                      struct wl_surface *s, wl_fixed_t sx, wl_fixed_t sy) {
    (void)p; (void)serial; (void)s;
    HwWaylandState *wl = (HwWaylandState *)data;
    wl->mouse_x = (float)wl_fixed_to_double(sx);
    wl->mouse_y = (float)wl_fixed_to_double(sy);
    if (wl->input_callbacks.hit_test) {
        HwContext *ctx = hw_context_from_wayland_state(wl);
        if (ctx) {
            int idx = wl->input_callbacks.hit_test(ctx, wl->mouse_x, wl->mouse_y);
            extern HwUiState *hw_context_get_ui_state(HwContext *ctx);
            HwUiState *ui = hw_context_get_ui_state(ctx);
            if (ui) ui->hovered_id = idx;
        }
    }
}

static void ptr_leave(void *data, struct wl_pointer *p, uint32_t serial,
                      struct wl_surface *s) {
    (void)p; (void)serial; (void)s;
    HwWaylandState *wl = (HwWaylandState *)data;
    HwContext *ctx = hw_context_from_wayland_state(wl);
    if (ctx) {
        extern HwUiState *hw_context_get_ui_state(HwContext *ctx);
        HwUiState *ui = hw_context_get_ui_state(ctx);
        if (ui) ui->hovered_id = -1;
    }
}

static void ptr_motion(void *data, struct wl_pointer *p, uint32_t time,
                       wl_fixed_t sx, wl_fixed_t sy) {
    (void)p; (void)time;
    HwWaylandState *wl = (HwWaylandState *)data;
    wl->mouse_x = (float)wl_fixed_to_double(sx);
    wl->mouse_y = (float)wl_fixed_to_double(sy);
}

static void ptr_button(void *data, struct wl_pointer *p, uint32_t serial,
                       uint32_t time, uint32_t button, uint32_t state) {
    (void)p; (void)time;
    HwWaylandState *wl = (HwWaylandState *)data;
    if (state != WL_POINTER_BUTTON_STATE_PRESSED || button != BTN_LEFT) return;

    /* Sem decoração do compositor, o cliente inicia resize no limite da surface. */
    if (wl->xdg_toplevel && wl->seat && wl->width > 0 && wl->height > 0) {
        const float edge_size = 8.0f;
        bool left = wl->mouse_x <= edge_size;
        bool right = wl->mouse_x >= (float)wl->width - edge_size;
        bool top = wl->mouse_y <= edge_size;
        bool bottom = wl->mouse_y >= (float)wl->height - edge_size;
        uint32_t edge = XDG_TOPLEVEL_RESIZE_EDGE_NONE;
        if (top && left) edge = XDG_TOPLEVEL_RESIZE_EDGE_TOP_LEFT;
        else if (top && right) edge = XDG_TOPLEVEL_RESIZE_EDGE_TOP_RIGHT;
        else if (bottom && left) edge = XDG_TOPLEVEL_RESIZE_EDGE_BOTTOM_LEFT;
        else if (bottom && right) edge = XDG_TOPLEVEL_RESIZE_EDGE_BOTTOM_RIGHT;
        else if (top) edge = XDG_TOPLEVEL_RESIZE_EDGE_TOP;
        else if (bottom) edge = XDG_TOPLEVEL_RESIZE_EDGE_BOTTOM;
        else if (left) edge = XDG_TOPLEVEL_RESIZE_EDGE_LEFT;
        else if (right) edge = XDG_TOPLEVEL_RESIZE_EDGE_RIGHT;
        if (edge != XDG_TOPLEVEL_RESIZE_EDGE_NONE) {
            xdg_toplevel_resize(wl->xdg_toplevel, wl->seat, serial, edge);
            wl_surface_commit(wl->surface);
            return;
        }
    }

    if (wl->input_callbacks.hit_test && wl->input_callbacks.dispatch_click) {
        HwContext *ctx = hw_context_from_wayland_state(wl);
        if (ctx) {
            int idx = wl->input_callbacks.hit_test(ctx, wl->mouse_x, wl->mouse_y);
            if (idx >= 0) {
                wl->input_callbacks.dispatch_click(ctx, idx);
            }
        }
    }
}

static void ptr_axis(void *data, struct wl_pointer *p, uint32_t time,
                     uint32_t axis, wl_fixed_t value) {
    (void)data; (void)p; (void)time; (void)axis; (void)value;
}

static void ptr_frame(void *data, struct wl_pointer *p) {
    (void)data; (void)p;
}

static void ptr_axis_source(void *data, struct wl_pointer *p, uint32_t source) {
    (void)data; (void)p; (void)source;
}

static void ptr_axis_stop(void *data, struct wl_pointer *p, uint32_t time,
                          uint32_t axis) {
    (void)data; (void)p; (void)time; (void)axis;
}

static void ptr_axis_discrete(void *data, struct wl_pointer *p,
                              uint32_t axis, int32_t discrete) {
    (void)data; (void)p; (void)axis; (void)discrete;
}

static void ptr_axis_value120(void *data, struct wl_pointer *p,
                              uint32_t axis, int32_t value120) {
    (void)data; (void)p; (void)axis; (void)value120;
}

static void ptr_axis_relative_direction(void *data, struct wl_pointer *p,
                                        uint32_t axis, uint32_t direction) {
    (void)data; (void)p; (void)axis; (void)direction;
}

static const struct wl_pointer_listener pointer_listener = {
    .enter = ptr_enter,
    .leave = ptr_leave,
    .motion = ptr_motion,
    .button = ptr_button,
    .axis = ptr_axis,
    .frame = ptr_frame,
    .axis_source = ptr_axis_source,
    .axis_stop = ptr_axis_stop,
    .axis_discrete = ptr_axis_discrete,
    .axis_value120 = ptr_axis_value120,
    .axis_relative_direction = ptr_axis_relative_direction
};

/* ===================================================================
Keyboard callbacks
=================================================================== */
static void kb_keymap(void *data, struct wl_keyboard *k, uint32_t format,
                      int32_t fd, uint32_t size) {
    (void)k; (void)format;
    HwWaylandState *wl = (HwWaylandState *)data;
    if (size == 0) { close(fd); return; }
    char *map = (char *)mmap(NULL, size, PROT_READ, MAP_PRIVATE, fd, 0);
    if (map == MAP_FAILED) { close(fd); return; }
    if (!wl->xkb_ctx) wl->xkb_ctx = xkb_context_new(XKB_CONTEXT_NO_FLAGS);
    if (wl->xkb_state) { xkb_state_unref(wl->xkb_state); wl->xkb_state = NULL; }
    if (wl->xkb_keymap) { xkb_keymap_unref(wl->xkb_keymap); wl->xkb_keymap = NULL; }
    wl->xkb_keymap = xkb_keymap_new_from_string(
        wl->xkb_ctx, map,
        XKB_KEYMAP_FORMAT_TEXT_V1,
        XKB_KEYMAP_COMPILE_NO_FLAGS
    );
    if (wl->xkb_keymap) wl->xkb_state = xkb_state_new(wl->xkb_keymap);
    munmap(map, size);
    close(fd);
}

static void kb_enter(void *data, struct wl_keyboard *k, uint32_t serial,
                     struct wl_surface *s, struct wl_array *keys) {
    (void)data; (void)k; (void)serial; (void)s; (void)keys;
}

static void kb_leave(void *data, struct wl_keyboard *k, uint32_t serial,
                     struct wl_surface *s) {
    (void)data; (void)k; (void)serial; (void)s;
}

static void kb_key(void *data, struct wl_keyboard *k, uint32_t serial,
                   uint32_t time, uint32_t key, uint32_t state) {
    (void)k; (void)serial; (void)time;
    HwWaylandState *wl = (HwWaylandState *)data;
    if (state != WL_KEYBOARD_KEY_STATE_PRESSED) return;
    xkb_keysym_t sym = XKB_KEY_NoSymbol;
    if (wl->xkb_state) sym = xkb_state_key_get_one_sym(wl->xkb_state, key + 8);
    if (wl->input_callbacks.on_key) {
        HwContext *ctx = hw_context_from_wayland_state(wl);
        if (ctx) wl->input_callbacks.on_key(ctx, (uint32_t)sym);
    }
}

static void kb_mods(void *data, struct wl_keyboard *k, uint32_t serial,
                    uint32_t mods_depressed, uint32_t mods_latched,
                    uint32_t mods_locked, uint32_t group) {
    (void)k; (void)serial;
    HwWaylandState *wl = (HwWaylandState *)data;
    if (wl->xkb_state) {
        xkb_state_update_mask(wl->xkb_state,
                              mods_depressed, mods_latched, mods_locked,
                              0, 0, group);
    }
}

static void kb_repeat_info(void *data, struct wl_keyboard *k,
                           int32_t rate, int32_t delay) {
    (void)data; (void)k; (void)rate; (void)delay;
}

static const struct wl_keyboard_listener keyboard_listener = {
    .keymap = kb_keymap,
    .enter = kb_enter,
    .leave = kb_leave,
    .key = kb_key,
    .modifiers = kb_mods,
    .repeat_info = kb_repeat_info
};

/* ===================================================================
Seat callbacks
✅ seat_caps corrigido
✅ && corrigido
=================================================================== */
static void seat_caps(void *data, struct wl_seat *s, uint32_t caps) {
    HwWaylandState *wl = (HwWaylandState *)data;
    if ((caps & WL_SEAT_CAPABILITY_POINTER) && !wl->pointer) {
        wl->pointer = wl_seat_get_pointer(s);
        wl_pointer_add_listener(wl->pointer, &pointer_listener, wl);
    }
    if ((caps & WL_SEAT_CAPABILITY_KEYBOARD) && !wl->keyboard) {
        wl->keyboard = wl_seat_get_keyboard(s);
        wl_keyboard_add_listener(wl->keyboard, &keyboard_listener, wl);
    }
}

static void seat_name(void *data, struct wl_seat *s, const char *name) {
    (void)data; (void)s; (void)name;
}

static const struct wl_seat_listener seat_listener = {
    .capabilities = seat_caps,
    .name = seat_name
};

/* ===================================================================
API Pública — Inicialização
=================================================================== */
int hw_wayland_init(HwContext *ctx) {
    if (!ctx) return -1;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (!wl) return -1;

    wl->display = wl_display_connect(NULL);
    if (!wl->display) {
        fprintf(stderr, "[wayland] erro: não foi possível conectar ao display\n");
        return -1;
    }

    wl->registry = wl_display_get_registry(wl->display);
    wl_registry_add_listener(wl->registry, &registry_listener, wl);
    wl_display_roundtrip(wl->display);

    if (!wl->compositor || !wl->xdg_wm_base) {
        fprintf(stderr, "[wayland] erro: compositor ou xdg_wm_base ausente\n");
        return -1;
    }

    xdg_wm_base_add_listener(wl->xdg_wm_base, &wm_listener, wl);
    wl->surface = wl_compositor_create_surface(wl->compositor);
    wl->xdg_surface = xdg_wm_base_get_xdg_surface(wl->xdg_wm_base, wl->surface);
    xdg_surface_add_listener(wl->xdg_surface, &surf_listener, wl);
    wl->xdg_toplevel = xdg_surface_get_toplevel(wl->xdg_surface);
    xdg_toplevel_add_listener(wl->xdg_toplevel, &tl_listener, wl);
    xdg_toplevel_set_title(wl->xdg_toplevel, "VulkanFox");
    xdg_toplevel_set_app_id(wl->xdg_toplevel, "vulkanfox");

    if (wl->seat) {
        wl_seat_add_listener(wl->seat, &seat_listener, wl);
        wl_display_roundtrip(wl->display);
    }

    wl_surface_commit(wl->surface);
    wl->running = true;
    return 0;
}

void hw_wayland_destroy(HwContext *ctx) {
    if (!ctx) return;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (!wl) return;

    if (wl->xkb_state)  xkb_state_unref(wl->xkb_state);
    if (wl->xkb_keymap) xkb_keymap_unref(wl->xkb_keymap);
    if (wl->xkb_ctx)    xkb_context_unref(wl->xkb_ctx);
    if (wl->pointer)    wl_pointer_destroy(wl->pointer);
    if (wl->keyboard)   wl_keyboard_destroy(wl->keyboard);
    if (wl->seat)       wl_seat_destroy(wl->seat);
    if (wl->xdg_toplevel) xdg_toplevel_destroy(wl->xdg_toplevel);
    if (wl->xdg_surface)  xdg_surface_destroy(wl->xdg_surface);
    if (wl->surface)      wl_surface_destroy(wl->surface);
    if (wl->xdg_wm_base)  xdg_wm_base_destroy(wl->xdg_wm_base);
    if (wl->compositor)   wl_compositor_destroy(wl->compositor);
    if (wl->registry)     wl_registry_destroy(wl->registry);
    if (wl->display)      wl_display_disconnect(wl->display);

    wl->pointer = NULL;
    wl->keyboard = NULL;
    wl->seat = NULL;
    wl->xdg_toplevel = NULL;
    wl->xdg_surface = NULL;
    wl->surface = NULL;
    wl->xdg_wm_base = NULL;
    wl->compositor = NULL;
    wl->registry = NULL;
    wl->display = NULL;
}

void hw_wayland_dispatch(HwContext *ctx) {
    if (!ctx) return;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (!wl || !wl->display) return;
    wl_display_dispatch(wl->display);
}

void hw_wayland_set_title(HwContext *ctx, const char *title) {
    if (!ctx || !title) return;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (!wl || !wl->xdg_toplevel) return;
    xdg_toplevel_set_title(wl->xdg_toplevel, title);
}

void hw_wayland_set_app_id(HwContext *ctx, const char *app_id) {
    if (!ctx || !app_id) return;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (!wl || !wl->xdg_toplevel) return;
    xdg_toplevel_set_app_id(wl->xdg_toplevel, app_id);
}

void hw_wayland_minimize(HwContext *ctx) {
    if (!ctx) return;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (!wl || !wl->xdg_toplevel) return;
    xdg_toplevel_set_minimized(wl->xdg_toplevel);
}

void hw_wayland_maximize(HwContext *ctx) {
    if (!ctx) return;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (!wl || !wl->xdg_toplevel) return;
    xdg_toplevel_set_maximized(wl->xdg_toplevel);
}

void hw_wayland_toggle_maximize(HwContext *ctx) {
    if (!ctx) return;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (!wl || !wl->xdg_toplevel) return;
    if (wl->maximized) xdg_toplevel_unset_maximized(wl->xdg_toplevel);
    else xdg_toplevel_set_maximized(wl->xdg_toplevel);
}

void hw_wayland_set_input_callbacks(HwContext *ctx,
                                    const HwWaylandInputCallbacks *callbacks) {
    if (!ctx || !callbacks) return;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (!wl) return;
    wl->input_callbacks = *callbacks;
}

bool hw_wayland_framebuffer_resized(const HwContext *ctx) {
    if (!ctx) return false;
    extern HwWaylandState *hw_context_get_wayland(HwContext *ctx);
    HwWaylandState *wl = hw_context_get_wayland((HwContext *)ctx);
    return wl ? wl->framebuffer_resized : false;
}

void hw_wayland_clear_resize_flag(HwContext *ctx) {
    if (!ctx) return;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (wl) wl->framebuffer_resized = false;
}

uint32_t hw_wayland_get_width(const HwContext *ctx) {
    if (!ctx) return 0;
    extern HwWaylandState *hw_context_get_wayland(HwContext *ctx);
    HwWaylandState *wl = hw_context_get_wayland((HwContext *)ctx);
    return wl ? wl->width : 0;
}

uint32_t hw_wayland_get_height(const HwContext *ctx) {
    if (!ctx) return 0;
    extern HwWaylandState *hw_context_get_wayland(HwContext *ctx);
    HwWaylandState *wl = hw_context_get_wayland((HwContext *)ctx);
    return wl ? wl->height : 0;
}

bool hw_wayland_is_running(const HwContext *ctx) {
    if (!ctx) return false;
    extern HwWaylandState *hw_context_get_wayland(HwContext *ctx);
    HwWaylandState *wl = hw_context_get_wayland((HwContext *)ctx);
    return wl ? wl->running : false;
}

void hw_wayland_stop(HwContext *ctx) {
    if (!ctx) return;
    HwWaylandState *wl = hw_wl_state(ctx);
    if (wl) wl->running = false;
}
