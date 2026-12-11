//	###################################################################
/*
🐹 Hamster_Parse.c — Implementação do módulo de parsing e loading
═══════════════════════════════════════════════════════════════════════
Este arquivo contém toda a lógica de leitura de arquivos e parsing:
• FrontEnd_Vulkan.txt (schema [ELEMENT_N])
• Shaders SPIR-V
• Style.txt
• Blobs binários
• Módulos dinâmicos
• Sistema de Screens (SPA)
• ✅ NOVO: Sistema screen_main_menus (filhas da Screen 0)

CORREÇÕES APLICADAS:
✅ Includes sem espaços
✅ "in t " → "int "
✅ "c onst " → "const "
✅ " &  & " → "&&"
✅ Strings sem espaços ("button  " → "button", "[ELEMENT_  " → "[ELEMENT_")
✅ hw_parse_load_fonts recebe HwContext * (ponteiro)
✅ hw_context_wait_vulkan_idle (sem espaço)
✅ ui-> (sem espaço)
✅ Novas funções: hw_load_main_screen, hw_set_screen_main_menus, etc.
✅ hw_switch_screen respeita screen_main_menus

Dependências:
• Hamster_Parse.h (API pública)
• Hamster_Parse_internal.h (estrutura HwParseState)
• Hamster_Paths.h (caminhos dinâmicos)
• <stdio.h>, <stdlib.h>, <string.h>, <dlfcn.h>
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#include "Hamster_Parse.h"
#ifndef VFOX_NO_GLTF
#include "Hamster_Gltf.h"
#endif
#include "Hamster_Window.h"
#include "Hamster_Parse_internal.h"
#include "Hamster_Paths.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include <dlfcn.h>

/* ===================================================================
Helpers — acesso ao estado
=================================================================== */
static inline HwParseState *hw_parse_state(HwContext *ctx) {
    return hw_context_get_parse(ctx);
}

static HwElement *hw_ctx_elements(HwContext *ctx) {
    return hw_context_get_elements(ctx);
}

static int *hw_ctx_element_count_ptr(HwContext *ctx) {
    return hw_context_get_element_count_ptr(ctx);
}

static HwUiState *hw_ctx_ui_state(HwContext *ctx) {
    return hw_context_get_ui_state(ctx);
}

static inline HwPaths *hw_ctx_paths(HwContext *ctx) {
    return hw_context_get_paths(ctx);
}

static void *hw_open_backend_(HwContext *ctx, const char *filename,
                              const char *abi_symbol, unsigned expected_abi) {
    HwPaths *paths = hw_ctx_paths(ctx);
    if (!paths || !paths->root) return NULL;
    char *path = hw_paths_join(paths->root, filename);
    if (!path) return NULL;
    void *handle = dlopen(path, RTLD_NOW | RTLD_LOCAL);
    if (!handle) {
        free(path);
        char nested[256];
        snprintf(nested, sizeof(nested), "Libraries/BackEnd/%s", filename);
        path = hw_paths_join(paths->root, nested);
        if (!path) return NULL;
        handle = dlopen(path, RTLD_NOW | RTLD_LOCAL);
    }
    if (!handle) {
        fprintf(stderr, "[backend] %s indisponível: %s\n", filename, dlerror());
        free(path);
        return NULL;
    }
    unsigned (*abi_fn)(void) = (unsigned (*)(void))dlsym(handle, abi_symbol);
    if (!abi_fn || abi_fn() != expected_abi) {
        fprintf(stderr, "[backend] ABI incompatível em %s (esperado %u)\n", path, expected_abi);
        dlclose(handle); free(path); return NULL;
    }
    fprintf(stderr, "[backend] %s carregado (ABI %u): %s\n", filename, expected_abi, path);
    free(path);
    return handle;
}

bool hw_load_runtime_backends(HwContext *ctx) {
    HwParseState *ps = hw_parse_state(ctx);
    if (!ctx || !ps) return false;
    if (!ps->turtle_backend_handle)
        ps->turtle_backend_handle = hw_open_backend_(ctx, "TurtleBackend.bin", "turtle_abi_version", 1);
    /* A UI declarativa só exige Turtle. Hare será ligado quando FoxHat/dinâmica
       entrar no escopo; sua ausência não deve impedir a abertura das Screens. */
    return ps->turtle_backend_handle != NULL;
}

void hw_unload_runtime_backends(HwContext *ctx) {
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return;
    if (ps->hare_backend_handle) dlclose(ps->hare_backend_handle);
    if (ps->turtle_backend_handle) dlclose(ps->turtle_backend_handle);
    ps->hare_backend_handle = NULL;
    ps->turtle_backend_handle = NULL;
}

bool hw_backend_is_loaded(const HwContext *ctx, const char *name) {
    HwParseState *ps = hw_parse_state((HwContext *)ctx);
    if (!ps || !name) return false;
    if (!strcmp(name, "Turtle")) return ps->turtle_backend_handle != NULL;
    if (!strcmp(name, "Hare")) return ps->hare_backend_handle != NULL;
    return false;
}

void *hw_backend_lookup(HwContext *ctx, const char *backend, const char *symbol) {
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps || !backend || !symbol) return NULL;
    void *handle = !strcmp(backend, "Turtle") ? ps->turtle_backend_handle :
                   !strcmp(backend, "Hare") ? ps->hare_backend_handle : NULL;
    return handle ? dlsym(handle, symbol) : NULL;
}

int hw_turtle_screen_next(HwContext *ctx) {
    HwPaths *paths = hw_ctx_paths(ctx);
    typedef int (*ScreenNextFn)(const char *root);
    ScreenNextFn fn = (ScreenNextFn)hw_backend_lookup(ctx, "Turtle", "turtle_screen_next");
    if (!paths || !paths->root || !fn) return -1;
    return fn(paths->root);
}

/* ===================================================================
Helpers — I/O
=================================================================== */
static int hw_read_file_(const char *path, unsigned char **out, size_t *out_size) {
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    fseek(f, 0, SEEK_END);
    long sz = ftell(f);
    fseek(f, 0, SEEK_SET);
    if (sz <= 0) { fclose(f); return -1; }
    
    unsigned char *buf = malloc((size_t)sz);
    if (!buf) { fclose(f); return -1; }
    
    if (fread(buf, 1, (size_t)sz, f) != (size_t)sz) {
        free(buf);
        fclose(f);
        return -1;
    }
    fclose(f);
    *out = buf;
    *out_size = (size_t)sz;
    return 0;
}

static int hw_read_file_optional_(const char *path, unsigned char **out, size_t *out_size) {
    int r = hw_read_file_(path, out, out_size);
    if (r != 0) { *out = NULL; *out_size = 0; }
    return r;
}

/* ===================================================================
Helpers — Parsing de elementos
✅ CORRIGIDO: strings sem espaços
=================================================================== */
static HwTag hw_parse_tag_(const char *s) {
    if (!s) return HW_TAG_UNKNOWN;
    if (!strcmp(s, "button"))              return HW_TAG_BUTTON;
    if (!strcmp(s, "dropdown_button"))     return HW_TAG_DROPDOWN_BUTTON;
    if (!strcmp(s, "hamburger_button"))    return HW_TAG_HAMBURGER_BUTTON;
    if (!strcmp(s, "dropdown"))            return HW_TAG_DROPDOWN;
    if (!strcmp(s, "sidebar"))             return HW_TAG_SIDEBAR;
    if (!strcmp(s, "body"))                 return HW_TAG_BODY;
    if (!strcmp(s, "dockarea"))             return HW_TAG_DOCK_AREA;
    if (!strcmp(s, "dockpanel"))            return HW_TAG_DOCK_PANEL;
    if (!strcmp(s, "specialdock"))          return HW_TAG_SPECIAL_DOCK;
    if (!strcmp(s, "timeline"))             return HW_TAG_TIMELINE;
    if (!strcmp(s, "text"))                return HW_TAG_TEXT;
    if (!strcmp(s, "message"))             return HW_TAG_MESSAGE;
    if (!strcmp(s, "div"))                 return HW_TAG_DIV;
    if (!strcmp(s, "children"))            return HW_TAG_CHILDREN;
    if (!strcmp(s, "head"))                return HW_TAG_HEAD;
    if (!strcmp(s, "foot"))                return HW_TAG_FOOT;
    if (!strcmp(s, "body3d"))              return HW_TAG_BODY3D;
    if (!strcmp(s, "layer"))               return HW_TAG_LAYER;
    if (!strcmp(s, "connected_box"))       return HW_TAG_CONNECTED_BOX;
    if (!strcmp(s, "flying_box"))          return HW_TAG_FLYING_BOX;
    if (!strcmp(s, "fullbox"))             return HW_TAG_FULLBOX;
    if (!strcmp(s, "window_control"))      return HW_TAG_WINDOW_CONTROL;
    return HW_TAG_UNKNOWN;
}

static int hw_default_layer_for_tag_(HwTag tag, bool open) {
    switch (tag) {
        case HW_TAG_HEAD:
        case HW_TAG_FOOT:
        case HW_TAG_BODY:
        case HW_TAG_DOCK_AREA:
        case HW_TAG_DOCK_PANEL:
        case HW_TAG_SPECIAL_DOCK:
        case HW_TAG_TIMELINE:
        case HW_TAG_DIV:
        case HW_TAG_SIDEBAR:
        case HW_TAG_CHILDREN:
        case HW_TAG_LAYER:          return HW_L2D_STRUCT;
        case HW_TAG_BUTTON:         return HW_L2D_ELEMENT;
        case HW_TAG_FULLBOX:        return HW_L2D_MODAL;
        case HW_TAG_BODY3D:         return HW_L2D_STRUCT;
        case HW_TAG_WINDOW_CONTROL: return HW_L2D_STRUCT_TOP;
        case HW_TAG_DROPDOWN:
        case HW_TAG_DROPDOWN_BUTTON:
        case HW_TAG_HAMBURGER_BUTTON:
            return open ? HW_L2D_OVERLAY : HW_L2D_TRIGGER;
        case HW_TAG_CONNECTED_BOX:
        case HW_TAG_FLYING_BOX:     return HW_L2D_OVERLAY;
        case HW_TAG_TEXT:
        case HW_TAG_MESSAGE:        return HW_L2D_TEXT;
        default:                    return HW_L2D_STRUCT;
    }
}

static const char *hw_find_kv_(const char *section, const char *key) {
    if (!section || !key) return NULL;
    size_t klen = strlen(key);
    const char *p = section;
    while ((p = strstr(p, key)) != NULL) {
        const char *a = p + klen;
        while (*a == ' ' || *a == '\t') a++;
        if (*a == '=') {
            a++;
            while (*a == ' ' || *a == '\t') a++;
            return a;
        }
        p++;
    }
    return NULL;
}

static void hw_copy_val_(const char *src, char *dst, size_t dst_cap) {
    if (!src || !dst || dst_cap == 0) {
        if (dst && dst_cap) dst[0] = '\0';
        return;
    }
    size_t i = 0;
    while (*src && *src != '\n' && i + 1 < dst_cap) dst[i++] = *src++;
    while (i > 0 && isspace((unsigned char)dst[i-1])) i--;
    dst[i] = '\0';
}

static float hw_pfloat_(const char *s, float fb) {
    return s ? (float)atof(s) : fb;
}

static bool hw_parse_layout_measure_(const char *s, float *value, uint8_t *unit) {
    if (!s || !value || !unit) return false;
    char *end = NULL;
    float parsed = strtof(s, &end);
    if (end == s) return false;
    while (*end == ' ' || *end == '\t') end++;
    if (*end == '%') *unit = 1;
    else if (strncmp(end, "vw", 2) == 0) *unit = 2;
    else if (strncmp(end, "vh", 2) == 0) *unit = 3;
    else if (!*end || strncmp(end, "px", 2) == 0) *unit = 0;
    else return false;
    *value = parsed;
    return true;
}

#define HW_LAYOUT_X 0x01u
#define HW_LAYOUT_Y 0x02u
#define HW_LAYOUT_W 0x04u
#define HW_LAYOUT_H 0x08u

static float hw_resolve_layout_value_(const HwElement *e, uint8_t bit,
                                      float value, float parent_size,
                                      float viewport_w, float viewport_h) {
    if (e->layout_percent_mask & bit) return parent_size * value / 100.0f;
    if (e->layout_vw_mask & bit) return viewport_w * value / 100.0f;
    if (e->layout_vh_mask & bit) return viewport_h * value / 100.0f;
    return value;
}

static float hw_layout_measure_or_(const HwElement *e, uint8_t bit,
                                   float fallback, float parent_size,
                                   float viewport_w, float viewport_h) {
    if (!e || !(e->layout_measure_mask & bit)) return fallback;
    float value = bit == HW_LAYOUT_X ? e->layout_x :
                  bit == HW_LAYOUT_Y ? e->layout_y :
                  bit == HW_LAYOUT_W ? e->layout_w : e->layout_h;
    return hw_resolve_layout_value_(e, bit, value, parent_size, viewport_w, viewport_h);
}

static void hw_prgba_(const char *s, float rgba[4], const float fb[4]) {
    if (!s) { memcpy(rgba, fb, sizeof(float) * 4); return; }
    float r, g, b, a;
    if (sscanf(s, "%f,%f,%f,%f", &r, &g, &b, &a) == 4 ||
        sscanf(s, "%f, %f, %f, %f", &r, &g, &b, &a) == 4) {
        rgba[0] = r; rgba[1] = g; rgba[2] = b; rgba[3] = a;
        return;
    }
    memcpy(rgba, fb, sizeof(float) * 4);
}

static uint64_t hw_sort_key_(int layer, int element_index) {
    return ((uint64_t)(layer & 0xFF) << 40) | ((uint64_t)element_index << 8);
}

/* ===================================================================
Parse de FrontEnd_Vulkan.txt
✅ CORRIGIDO: "in t " → "int ", "c onst " → "const ", " &  & " → "&&"
✅ CORRIGIDO: "[ELEMENT_  " → "[ELEMENT_"
✅ CORRIGIDO: strings sem espaço
=================================================================== */
static int hw_parse_elements_(HwContext *ctx, const char *buf, size_t bufsz) {
    HwElement *elements = hw_ctx_elements(ctx);
    int *element_count = hw_ctx_element_count_ptr(ctx);
    int idx = 0;
    const char *p = buf;
    
    while (idx < HW_MAX_ELEMENTS && (p = strstr(p, "[ELEMENT_")) != NULL) {
        const char *bs = p;
        const char *nx = strstr(p + 1, "[ELEMENT_");
        const char *be = nx ? nx : (buf + bufsz);
        size_t blen = (size_t)(be - bs);
        char *sec = malloc(blen + 1);
        if (!sec) break;
        memcpy(sec, bs, blen);
        sec[blen] = '\0';
        
        HwElement *e = &elements[idx];
        memset(e, 0, sizeof(*e));
        e->element_index = idx;
        e->layer = HW_L2D_STRUCT;
        
        const char *v = hw_find_kv_(sec, "tag");
        if (v) {
            char tagbuf[64];
            hw_copy_val_(v, tagbuf, sizeof(tagbuf));
            e->tag = hw_parse_tag_(tagbuf);
        }
        
        hw_copy_val_(hw_find_kv_(sec, "id"),    e->id,    sizeof(e->id));
        hw_copy_val_(hw_find_kv_(sec, "label"), e->label, sizeof(e->label));
        hw_copy_val_(hw_find_kv_(sec, "asset_file"), e->asset_file, sizeof(e->asset_file));
        hw_copy_val_(hw_find_kv_(sec, "asset_format"), e->asset_format, sizeof(e->asset_format));
        
        v = hw_find_kv_(sec, "layer");
        if (v) {
            int lv = (int)strtol(v, NULL, 10);
            if (lv < HW_LAYER_MIN) lv = HW_LAYER_MIN;
            if (lv > HW_LAYER_MAX) lv = HW_LAYER_MAX;
            e->layer = lv;
        }
        
        e->x = hw_pfloat_(hw_find_kv_(sec, "x"), 20.0f);
        e->y = hw_pfloat_(hw_find_kv_(sec, "y"), 20.0f);
        e->w = hw_pfloat_(hw_find_kv_(sec, "width"),  120.0f);
        e->h = hw_pfloat_(hw_find_kv_(sec, "height"), 40.0f);
        e->design_x = e->x; e->design_y = e->y;
        e->design_w = e->w; e->design_h = e->h;
        hw_copy_val_(hw_find_kv_(sec, "layout_parent_id"),
                     e->layout_parent_id, sizeof(e->layout_parent_id));
        const char *lm = hw_find_kv_(sec, "layout_x");
        uint8_t lm_unit = 0;
        if (hw_parse_layout_measure_(lm, &e->layout_x, &lm_unit)) {
            e->layout_measure_mask |= HW_LAYOUT_X;
            if (lm_unit == 1) e->layout_percent_mask |= HW_LAYOUT_X;
            else if (lm_unit == 2) e->layout_vw_mask |= HW_LAYOUT_X;
            else if (lm_unit == 3) e->layout_vh_mask |= HW_LAYOUT_X;
        }
        lm = hw_find_kv_(sec, "layout_y"); lm_unit = 0;
        if (hw_parse_layout_measure_(lm, &e->layout_y, &lm_unit)) {
            e->layout_measure_mask |= HW_LAYOUT_Y;
            if (lm_unit == 1) e->layout_percent_mask |= HW_LAYOUT_Y;
            else if (lm_unit == 2) e->layout_vw_mask |= HW_LAYOUT_Y;
            else if (lm_unit == 3) e->layout_vh_mask |= HW_LAYOUT_Y;
        }
        lm = hw_find_kv_(sec, "layout_width"); lm_unit = 0;
        if (hw_parse_layout_measure_(lm, &e->layout_w, &lm_unit)) {
            e->layout_measure_mask |= HW_LAYOUT_W;
            if (lm_unit == 1) e->layout_percent_mask |= HW_LAYOUT_W;
            else if (lm_unit == 2) e->layout_vw_mask |= HW_LAYOUT_W;
            else if (lm_unit == 3) e->layout_vh_mask |= HW_LAYOUT_W;
        }
        lm = hw_find_kv_(sec, "layout_height"); lm_unit = 0;
        if (hw_parse_layout_measure_(lm, &e->layout_h, &lm_unit)) {
            e->layout_measure_mask |= HW_LAYOUT_H;
            if (lm_unit == 1) e->layout_percent_mask |= HW_LAYOUT_H;
            else if (lm_unit == 2) e->layout_vw_mask |= HW_LAYOUT_H;
            else if (lm_unit == 3) e->layout_vh_mask |= HW_LAYOUT_H;
        }
        const char *mx = hw_find_kv_(sec, "mobile_x");
        const char *my = hw_find_kv_(sec, "mobile_y");
        const char *mw = hw_find_kv_(sec, "mobile_width");
        const char *mh = hw_find_kv_(sec, "mobile_height");
        e->mobile_x_set = mx != NULL; e->mobile_y_set = my != NULL;
        e->mobile_w_set = mw != NULL; e->mobile_h_set = mh != NULL;
        e->mobile_x = hw_pfloat_(mx, e->design_x);
        e->mobile_y = hw_pfloat_(my, e->design_y);
        e->mobile_w = hw_pfloat_(mw, e->design_w);
        e->mobile_h = hw_pfloat_(mh, e->design_h);
        e->font_size = hw_pfloat_(hw_find_kv_(sec, "font_size"), 14.0f);
        e->border_radius = hw_pfloat_(hw_find_kv_(sec, "border_radius"), 0.0f);
        
        float dfg[4] = {0, 0, 0, 1};
        float dbg[4] = {0.5f, 0.5f, 0.5f, 1};
        hw_prgba_(hw_find_kv_(sec, "fg_rgba"), e->fg, dfg);
        hw_prgba_(hw_find_kv_(sec, "bg_rgba"), e->bg, dbg);
        
        hw_copy_val_(hw_find_kv_(sec, "text_align"),     e->text_align,     sizeof(e->text_align));
        hw_copy_val_(hw_find_kv_(sec, "direction"),      e->direction,      sizeof(e->direction));
        hw_copy_val_(hw_find_kv_(sec, "side"),           e->side,           sizeof(e->side));
        hw_copy_val_(hw_find_kv_(sec, "trigger_id"),     e->trigger_id,     sizeof(e->trigger_id));
        hw_copy_val_(hw_find_kv_(sec, "target_sidebar"), e->target_sidebar, sizeof(e->target_sidebar));
        hw_copy_val_(hw_find_kv_(sec, "engine_action"),  e->engine_action,  sizeof(e->engine_action));
        hw_copy_val_(hw_find_kv_(sec, "dock_region"), e->dock_region, sizeof(e->dock_region));
        hw_copy_val_(hw_find_kv_(sec, "dock_orientation"), e->dock_orientation, sizeof(e->dock_orientation));
        hw_copy_val_(hw_find_kv_(sec, "dock_target_area"), e->dock_target_area, sizeof(e->dock_target_area));
        v = hw_find_kv_(sec, "dock_enabled"); e->dock_enabled = v && strncmp(v, "true", 4) == 0;
        v = hw_find_kv_(sec, "dock_movable"); e->dock_movable = v && strncmp(v, "true", 4) == 0;
        v = hw_find_kv_(sec, "dock_resizable"); e->dock_resizable = v && strncmp(v, "true", 4) == 0;
        v = hw_find_kv_(sec, "dock_accepts_panels"); e->dock_accepts_panels = v && strncmp(v, "true", 4) == 0;
        e->dock_width = hw_pfloat_(hw_find_kv_(sec, "dock_width"), 0.0f);
        e->dock_height = hw_pfloat_(hw_find_kv_(sec, "dock_height"), 0.0f);
        e->dock_min_width = hw_pfloat_(hw_find_kv_(sec, "dock_min_width"), 0.0f);
        e->dock_max_width = hw_pfloat_(hw_find_kv_(sec, "dock_max_width"), 0.0f);
        e->dock_min_height = hw_pfloat_(hw_find_kv_(sec, "dock_min_height"), 0.0f);
        e->dock_max_height = hw_pfloat_(hw_find_kv_(sec, "dock_max_height"), 0.0f);
        e->dock_rotation = hw_pfloat_(hw_find_kv_(sec, "dock_rotation"), 0.0f);
        
        v = hw_find_kv_(sec, "open");
        if (v) e->open = (strncmp(v, "true", 4) == 0);
        
        if (!hw_find_kv_(sec, "layer"))
            e->layer = hw_default_layer_for_tag_(e->tag, e->open);
            
        hw_copy_val_(hw_find_kv_(sec, "on_pointer_button"), e->on_pointer_button, sizeof(e->on_pointer_button));
        hw_copy_val_(hw_find_kv_(sec, "on_pointer_motion"), e->on_pointer_motion, sizeof(e->on_pointer_motion));
        hw_copy_val_(hw_find_kv_(sec, "on_pointer_enter"),  e->on_pointer_enter,  sizeof(e->on_pointer_enter));
        hw_copy_val_(hw_find_kv_(sec, "on_pointer_leave"),  e->on_pointer_leave,  sizeof(e->on_pointer_leave));
        hw_copy_val_(hw_find_kv_(sec, "on_keyboard_key"),   e->on_keyboard_key,   sizeof(e->on_keyboard_key));
        hw_copy_val_(hw_find_kv_(sec, "on_change"),         e->on_change,         sizeof(e->on_change));
        hw_copy_val_(hw_find_kv_(sec, "on_focus"),          e->on_focus,          sizeof(e->on_focus));
        hw_copy_val_(hw_find_kv_(sec, "on_blur"),           e->on_blur,           sizeof(e->on_blur));
        
        char key[32];
        int cc = 0;
        for (int c = 0; c < HW_MAX_CHILDREN; c++) {
            snprintf(key, sizeof(key), "child_button_%d", c);
            v = hw_find_kv_(sec, key);
            if (!v) break;
            cc++;
        }
        e->child_count = cc;
        
        int mc = 0;
        for (int c = 0; c < HW_MAX_MENU_ITEMS; c++) {
            snprintf(key, sizeof(key), "item_%d", c);
            v = hw_find_kv_(sec, key);
            if (!v) break;
            mc++;
        }
        e->menu_item_count = mc;
        
        e->sort_key = hw_sort_key_(e->layer, idx);
        (*element_count)++;
        idx++;
        free(sec);
        p = be;
    }
    return idx;
}

static void hw_resolve_children_(HwContext *ctx, const char *buf, size_t bufsz) {
    HwElement *elements = hw_ctx_elements(ctx);
    int *element_count = hw_ctx_element_count_ptr(ctx);
    int idx = 0;
    const char *p = buf;
    
    while (idx < *element_count && (p = strstr(p, "[ELEMENT_")) != NULL) {
        const char *bs = p;
        const char *nx = strstr(p + 1, "[ELEMENT_");
        const char *be = nx ? nx : (buf + bufsz);
        size_t blen = (size_t)(be - bs);
        char *sec = malloc(blen + 1);
        if (!sec) break;
        memcpy(sec, bs, blen);
        sec[blen] = '\0';
        
        HwElement *e = &elements[idx];
        int cc = 0;
        char key[32];
        
        for (int c = 0; c < HW_MAX_CHILDREN; c++) {
            snprintf(key, sizeof(key), "child_button_%d", c);
            const char *v = hw_find_kv_(sec, key);
            if (!v) break;
            char child_id[HW_MAX_ID];
            hw_copy_val_(v, child_id, sizeof(child_id));
            for (int k = 0; k < *element_count; k++) {
                if (!strcmp(elements[k].id, child_id)) {
                    e->child_ids[cc++] = k;
                    break;
                }
            }
        }
        e->child_count = cc;
        
        int mc = 0;
        for (int c = 0; c < HW_MAX_MENU_ITEMS; c++) {
            snprintf(key, sizeof(key), "item_%d", c);
            const char *v = hw_find_kv_(sec, key);
            if (!v) break;
            char item_id[HW_MAX_ID];
            hw_copy_val_(v, item_id, sizeof(item_id));
            for (int k = 0; k < *element_count; k++) {
                if (!strcmp(elements[k].id, item_id)) {
                    e->menu_item_ids[mc++] = k;
                    break;
                }
            }
        }
        e->menu_item_count = mc;
        
        idx++;
        free(sec);
        p = be;
    }
}

/* ===================================================================
API Pública — Parsing de FrontEnd
=================================================================== */
bool hw_parse_frontend_vulkan(HwContext *ctx, const char *path) {
    if (!ctx || !path) return false;
    unsigned char *buf = NULL;
    size_t sz = 0;
    if (hw_read_file_(path, &buf, &sz) != 0) return false;
    char *text = (char *)malloc(sz + 1);
    if (!text) { free(buf); return false; }
    memcpy(text, buf, sz);
    text[sz] = '\0';
    free(buf);
    buf = (unsigned char *)text;

#ifndef VFOX_NO_GLTF
    hw_gltf_release_all(ctx);
#endif
    
    int *element_count = hw_ctx_element_count_ptr(ctx);
    *element_count = 0;
    HwUiState *parse_ui = hw_ctx_ui_state(ctx);
    if (parse_ui) {
        parse_ui->sidebar_open_id = -1; parse_ui->dropdown_open_id = -1;
        parse_ui->timeline_video_added = false; parse_ui->timeline_audio_added = false;
        if (!parse_ui->responsive_breakpoint) parse_ui->responsive_breakpoint = 720;
        parse_ui->responsive_enabled = true;
        parse_ui->mobile_sidebars_hamburger = true;
        parse_ui->mobile_docks_hamburger = true;
        const char *window = strstr(text, "[WINDOW]");
        if (window) {
            const char *end = strstr(window + 1, "\n[");
            size_t section_size = end ? (size_t)(end - window) : strlen(window);
            char *section = (char *)malloc(section_size + 1);
            if (section) {
                memcpy(section, window, section_size); section[section_size] = '\0';
                const char *bp = hw_find_kv_(section, "responsive_breakpoint");
                if (bp) {
                    long value = strtol(bp, NULL, 10);
                    if (value >= 240 && value <= 10000) parse_ui->responsive_breakpoint = (uint32_t)value;
                }
                const char *responsive = hw_find_kv_(section, "responsive");
                if (responsive) parse_ui->responsive_enabled = strncmp(responsive, "true", 4) == 0;
                const char *sidebars = hw_find_kv_(section, "mobile_sidebars");
                if (sidebars) parse_ui->mobile_sidebars_hamburger = strncmp(sidebars, "hamburger", 9) == 0;
                const char *docks = hw_find_kv_(section, "mobile_side_docks");
                if (docks) parse_ui->mobile_docks_hamburger = strncmp(docks, "hamburger", 9) == 0;
                free(section);
            }
        }
    }
    int n = hw_parse_elements_(ctx, text, sz);
    hw_resolve_children_(ctx, text, sz);
    HwElement *parsed = hw_ctx_elements(ctx);
#ifndef VFOX_NO_GLTF
    bool *active_3d = hw_context_get_active_3d_ptr(ctx);
    for (int i = 0; i < n; ++i) {
        if (parsed[i].asset_file[0] && hw_gltf_load_element(ctx, &parsed[i]) && active_3d)
            *active_3d = true;
    }
#else
    for (int i = 0; i < n; ++i)
        if (parsed[i].asset_file[0]) fprintf(stderr, "[gltf] este runtime foi compilado sem glTF; asset ignorado\n");
#endif
    free(buf);
    HwUiState *ui = hw_ctx_ui_state(ctx);
    if (ui) { ui->design_view_width = 0; ui->design_view_height = 0; }
    hw_ui_layout(ctx, hw_context_get_width(ctx), hw_context_get_height(ctx));
    return n > 0;
}

static bool hw_yes_(const char *s) { return s && strncmp(s, "true", 4) == 0; }

static HwElement *hw_add_generated_(HwElement *els, int *count, const char *id,
                                   const char *label, HwTag tag, int role,
                                   const char *parent) {
    if (*count >= HW_MAX_ELEMENTS) return NULL;
    for (int i = 0; i < *count; ++i) if (!strcmp(els[i].id, id)) return &els[i];
    HwElement *e = &els[(*count)++];
    memset(e, 0, sizeof(*e));
    snprintf(e->id, sizeof(e->id), "%s", id);
    snprintf(e->label, sizeof(e->label), "%s", label);
    snprintf(e->generated_parent_id, sizeof(e->generated_parent_id), "%s", parent ? parent : "");
    e->tag = tag;
    e->layer = tag == HW_TAG_BUTTON ? HW_L2D_TRIGGER :
               tag == HW_TAG_WINDOW_CONTROL ? HW_L2D_STRUCT_TOP : HW_L2D_BOX;
    e->element_index = *count - 1; e->w = e->design_w = 72.0f; e->h = e->design_h = 34.0f;
    e->auto_generated = true; e->generated_role = role;
    e->bg[0] = 0.22f; e->bg[1] = 0.30f; e->bg[2] = 0.42f; e->bg[3] = 1.0f;
    e->fg[0] = e->fg[1] = e->fg[2] = e->fg[3] = 1.0f;
    e->sort_key = hw_sort_key_(e->layer, e->element_index);
    return e;
}

static void hw_add_window_controls_(HwElement *els, int *count) {
    bool has_head = false;
    for (int i = 0; i < *count; ++i) {
        if (els[i].tag == HW_TAG_HEAD) { has_head = true; break; }
    }

    /* Toda Screen ganha uma faixa superior, mesmo quando o preset não declara head. */
    if (!has_head) {
        HwElement *head = hw_add_generated_(els, count, "__runtime_head", "",
                                            HW_TAG_HEAD, 0, NULL);
        if (head) {
            head->auto_generated = false;
            head->layer = HW_L2D_CHROME;
            head->design_h = head->h = 44.0f;
            head->bg[0] = 0.48f; head->bg[1] = 0.53f;
            head->bg[2] = 0.60f; head->bg[3] = 1.0f;
        }
    }

    static const char *ids[] = {
        "__window_minimize", "__window_maximize", "__window_close"
    };
    static const int roles[] = { 4, 5, 6 };
    for (int i = 0; i < 3; ++i) {
        HwElement *button = hw_add_generated_(els, count, ids[i], "",
                                              HW_TAG_WINDOW_CONTROL,
                                              roles[i], NULL);
        if (!button) continue;
        button->layer = HW_L2D_STRUCT_TOP;
        button->w = button->design_w = 36.0f;
        button->h = button->design_h = 30.0f;
        button->bg[0] = button->bg[1] = button->bg[2] = 0.0f;
        button->bg[3] = 1.0f;
        button->fg[0] = button->fg[1] = button->fg[2] = button->fg[3] = 1.0f;
        button->open = true;
    }
}

static void hw_add_mobile_triggers_(HwElement *els, int *count, bool sidebars, bool docks) {
    int original = *count;
    for (int i = 0; i < original && *count < HW_MAX_ELEMENTS; ++i) {
        bool side_dock = els[i].dock_enabled &&
            (!strcmp(els[i].dock_region, "left") || !strcmp(els[i].dock_region, "right")) &&
            !(els[i].tag == HW_TAG_DOCK_PANEL && els[i].dock_target_area[0]);
        if ((els[i].tag != HW_TAG_SIDEBAR || !sidebars) && (!side_dock || !docks)) continue;
        char id[HW_MAX_ID];
        snprintf(id, sizeof(id), "__mobile_menu_%s", els[i].id[0] ? els[i].id : (i ? "right" : "left"));
        bool exists = false;
        for (int k = 0; k < *count; ++k) if (!strcmp(els[k].id, id)) { exists = true; break; }
        if (exists) continue;
        HwElement *b = hw_add_generated_(els, count, id, "☰", HW_TAG_HAMBURGER_BUTTON, 1, NULL);
        if (b) { snprintf(b->target_sidebar, sizeof(b->target_sidebar), "%s", els[i].id); b->w = b->design_w = 56.0f; b->h = b->design_h = 40.0f; b->mobile_only = true; }
    }
    original = *count;
    for (int i = 0; i < original && *count < HW_MAX_ELEMENTS; ++i) {
        if (els[i].tag != HW_TAG_TIMELINE) continue;
        const char *labels[] = { "Video +", "Audio +", "REC", "Cut" };
        const char *actions[] = { "timeline:add_video", "timeline:add_audio", "timeline:record", "timeline:cut" };
        for (int k = 0; k < 4; ++k) {
            char id[HW_MAX_ID]; snprintf(id, sizeof(id), "__%s_control_%d", els[i].id, k);
            HwElement *b = hw_add_generated_(els, count, id, labels[k], HW_TAG_BUTTON, 2, els[i].id);
            if (b) { snprintf(b->engine_action, sizeof(b->engine_action), "%s", actions[k]); b->w = b->design_w = k < 2 ? 88.0f : 56.0f; }
        }
        const char *track_labels[] = { "Video 1", "Audio 1" };
        for (int k = 0; k < 2; ++k) {
            char id[HW_MAX_ID]; snprintf(id, sizeof(id), "__%s_track_%d", els[i].id, k);
            HwElement *lane = hw_add_generated_(els, count, id, track_labels[k], HW_TAG_DIV, 3, els[i].id);
            if (lane) { lane->timeline_track_type = k + 1; lane->h = lane->design_h = 34.0f; lane->bg[0] = k ? 0.18f : 0.15f; lane->bg[1] = k ? 0.40f : 0.34f; lane->bg[2] = k ? 0.30f : 0.52f; }
        }
    }
}

void hw_ui_layout(HwContext *ctx, uint32_t width, uint32_t height) {
    if (!ctx || !width || !height) return;
    HwElement *els = hw_ctx_elements(ctx);
    int *countp = hw_ctx_element_count_ptr(ctx);
    HwUiState *ui = hw_ctx_ui_state(ctx);
    if (!els || !countp || !ui) return;
    hw_add_window_controls_(els, countp);
    hw_add_mobile_triggers_(els, countp, ui->mobile_sidebars_hamburger, ui->mobile_docks_hamburger);
    float W = (float)width, H = (float)height;
    if (!ui->design_view_width || !ui->design_view_height) {
        ui->design_view_width = width; ui->design_view_height = height;
    }
    float baseW = (float)ui->design_view_width, baseH = (float)ui->design_view_height;
    uint32_t breakpoint = ui->responsive_breakpoint ? ui->responsive_breakpoint : 720;
    bool mobile = ui->layout_mode == HW_LAYOUT_MOBILE ||
                  (ui->layout_mode == HW_LAYOUT_AUTO && ui->responsive_enabled && W < (float)breakpoint);
    ui->mobile_mode = mobile; ui->layout_width = width; ui->layout_height = height;

    float head = 0.0f, foot = 0.0f, bottom_dock = 0.0f;
    float left = 0.0f, right = 0.0f;
    for (int i = 0; i < *countp; ++i) {
        HwElement *e = &els[i];
        if (e->auto_generated) continue;
        if (e->tag == HW_TAG_HEAD) {
            float dh = e->design_h > 0 ? e->design_h : 44.0f;
            head = hw_layout_measure_or_(e, HW_LAYOUT_H, dh, H, W, H);
        }
        if (e->tag == HW_TAG_FOOT) {
            float dh = e->design_h > 0 ? e->design_h : 28.0f;
            foot = hw_layout_measure_or_(e, HW_LAYOUT_H, dh, H, W, H);
        }
        if (e->tag == HW_TAG_SIDEBAR) {
            float sw = e->design_w > 0 ? e->design_w : 220.0f;
            sw = hw_layout_measure_or_(e, HW_LAYOUT_W, sw, W, W, H);
            if (!mobile) {
                if (!strcmp(e->side, "right") || !strcmp(e->dock_region, "right")) right = sw;
                else left = sw;
            }
        } else if (!mobile && e->dock_enabled && (!strcmp(e->dock_region, "left") || !strcmp(e->dock_region, "right"))) {
            float dw = e->dock_width > 0 ? e->dock_width : (e->design_w > 0 ? e->design_w : 220.0f);
            dw = hw_layout_measure_or_(e, HW_LAYOUT_W, dw, W, W, H);
            if (!strcmp(e->dock_region, "right")) right += dw; else left += dw;
        }
        if ((e->tag == HW_TAG_TIMELINE || e->tag == HW_TAG_DOCK_AREA ||
             (e->tag == HW_TAG_DOCK_PANEL && !e->dock_target_area[0])) &&
            !strcmp(e->dock_region, "bottom")) {
            float dh = e->dock_height > 0 ? e->dock_height : (e->design_h > 0 ? e->design_h : 180.0f);
            bottom_dock += hw_layout_measure_or_(e, HW_LAYOUT_H, dh, H, W, H);
        }
    }
    float body_y = head, body_h = H - head - foot - bottom_dock;
    if (body_h < 0.0f) body_h = 0.0f;
    float body_x = mobile ? 0.0f : left;
    float body_w = W - (mobile ? 0.0f : left + right);
    if (body_w < 0.0f) body_w = 0.0f;
    float dock_cursor = H - foot;

    for (int i = 0; i < *countp; ++i) {
        HwElement *e = &els[i];
        if (e->auto_generated) continue;
        if (e->tag == HW_TAG_DOCK_PANEL && e->dock_target_area[0]) {
            for (int k = 0; k < *countp; ++k) if (!strcmp(els[k].id, e->dock_target_area)) {
                e->x = els[k].x; e->y = els[k].y; e->w = els[k].w; e->h = els[k].h;
                break;
            }
            continue;
        }
        const char *region = e->dock_region;
        if (!strcmp(region, "none") || !region[0]) region = "";
        if (e->tag == HW_TAG_HEAD || !strcmp(region, "top") || !strcmp(region, "head")) {
            e->x = 0; e->y = 0; e->w = W; e->h = head;
        } else if (e->tag == HW_TAG_FOOT || !strcmp(region, "foot")) {
            e->x = 0; e->y = H - foot; e->w = W; e->h = foot;
        } else if ((e->tag == HW_TAG_TIMELINE || e->tag == HW_TAG_DOCK_AREA ||
                    (e->tag == HW_TAG_DOCK_PANEL && !e->dock_target_area[0])) && !strcmp(region, "bottom")) {
            float dh = e->dock_height > 0 ? e->dock_height : (e->design_h > 0 ? e->design_h : 180.0f);
            if (e->dock_min_height > 0 && dh < e->dock_min_height) dh = e->dock_min_height;
            if (e->dock_max_height > 0 && dh > e->dock_max_height) dh = e->dock_max_height;
            e->x = 0; e->y = dock_cursor - dh; e->w = W; e->h = dh; dock_cursor -= dh;
        } else if (e->tag == HW_TAG_BODY || !strcmp(region, "center")) {
            e->x = body_x; e->y = body_y; e->w = body_w; e->h = body_h;
        } else if (e->tag == HW_TAG_SPECIAL_DOCK && e->dock_enabled) {
            if (e->dock_width > 0) e->w = e->dock_width;
            if (e->dock_height > 0) e->h = e->dock_height;
            if (e->dock_min_width > 0 && e->w < e->dock_min_width) e->w = e->dock_min_width;
            if (e->dock_max_width > 0 && e->w > e->dock_max_width) e->w = e->dock_max_width;
            if (e->dock_min_height > 0 && e->h < e->dock_min_height) e->h = e->dock_min_height;
            if (e->dock_max_height > 0 && e->h > e->dock_max_height) e->h = e->dock_max_height;
            if (!strcmp(region, "left")) { e->x = 0.0f; e->y = body_y; }
            else if (!strcmp(region, "right")) { e->x = W - e->w; e->y = body_y; }
            else { e->x = e->design_x; e->y = e->design_y; }
            if (!strcmp(region, "left") || !strcmp(region, "right")) {
                if (mobile && e->w > W * 0.82f) e->w = W * 0.82f;
                e->h = body_h;
                e->x = !strcmp(region, "right") ? W - e->w : 0.0f;
                e->y = body_y;
                e->open = mobile && ui->mobile_docks_hamburger ? ui->sidebar_open_id == i : true;
            }
        } else if (e->tag == HW_TAG_SIDEBAR) {
            float sw = e->design_w > 0 ? e->design_w : 220.0f;
            if (mobile && sw > W * 0.82f) sw = W * 0.82f;
            if (e->dock_min_width > 0 && sw < e->dock_min_width) sw = e->dock_min_width;
            if (e->dock_max_width > 0 && sw > e->dock_max_width) sw = e->dock_max_width;
            bool is_right = !strcmp(e->side, "right") || !strcmp(region, "right");
            e->x = is_right ? W - sw : 0.0f; e->y = body_y; e->w = sw; e->h = body_h;
            if (mobile && ui->mobile_sidebars_hamburger) e->open = ui->sidebar_open_id == i;
            else e->open = true;
        } else if (!strcmp(region, "left")) {
            e->w = mobile ? (e->dock_width > 0 ? e->dock_width : (e->design_w > 0 ? e->design_w : 220.0f)) : left;
            if (mobile && e->w > W * 0.82f) e->w = W * 0.82f;
            e->x = 0; e->y = body_y; e->h = body_h;
            e->open = mobile && ui->mobile_docks_hamburger ? ui->sidebar_open_id == i : true;
        } else if (!strcmp(region, "right")) {
            e->w = mobile ? (e->dock_width > 0 ? e->dock_width : (e->design_w > 0 ? e->design_w : 220.0f)) : right;
            if (mobile && e->w > W * 0.82f) e->w = W * 0.82f;
            e->x = W - e->w; e->y = body_y; e->h = body_h;
            e->open = mobile && ui->mobile_docks_hamburger ? ui->sidebar_open_id == i : true;
        } else {
            e->x = mobile && e->mobile_x_set ? e->mobile_x : e->design_x * W / baseW;
            e->y = mobile && e->mobile_y_set ? e->mobile_y : e->design_y * H / baseH;
            e->w = mobile && e->mobile_w_set ? e->mobile_w : e->design_w * W / baseW;
            e->h = mobile && e->mobile_h_set ? e->mobile_h : e->design_h * H / baseH;
            if (mobile) {
                if (e->w > W) e->w = W;
                if (e->x < 0.0f) e->x = 0.0f;
                if (e->x + e->w > W) e->x = W - e->w;
            }
        }
    }

    /* Resolve medidas WolfStorm a partir da área atual do pai, sempre usando
       os valores originais. Isso evita acumular escala quando a janela muda. */
    for (int i = 0; i < *countp; ++i) {
        HwElement *e = &els[i];
        if (e->auto_generated || !e->layout_measure_mask) continue;
        float px = body_x, py = body_y, pw = body_w, ph = body_h;
        if (!strcmp(e->layout_parent_id, "__window__")) {
            px = 0.0f; py = 0.0f; pw = W; ph = H;
        } else if (e->layout_parent_id[0] && strcmp(e->layout_parent_id, "__body__")) {
            for (int p = 0; p < *countp; ++p) {
                if (p == i || strcmp(els[p].id, e->layout_parent_id)) continue;
                px = els[p].x; py = els[p].y; pw = els[p].w; ph = els[p].h;
                break;
            }
        }

        if (mobile && e->mobile_x_set) e->x = e->mobile_x;
        else if (e->layout_measure_mask & HW_LAYOUT_X)
            e->x = px + hw_resolve_layout_value_(e, HW_LAYOUT_X, e->layout_x, pw, W, H);
        if (mobile && e->mobile_y_set) e->y = e->mobile_y;
        else if (e->layout_measure_mask & HW_LAYOUT_Y)
            e->y = py + hw_resolve_layout_value_(e, HW_LAYOUT_Y, e->layout_y, ph, W, H);
        if (mobile && e->mobile_w_set) e->w = e->mobile_w;
        else if (e->layout_measure_mask & HW_LAYOUT_W)
            e->w = hw_resolve_layout_value_(e, HW_LAYOUT_W, e->layout_w, pw, W, H);
        if (mobile && e->mobile_h_set) e->h = e->mobile_h;
        else if (e->layout_measure_mask & HW_LAYOUT_H)
            e->h = hw_resolve_layout_value_(e, HW_LAYOUT_H, e->layout_h, ph, W, H);

        /* px e % ficam contidos no pai; vw/vh mantêm a referência à janela. */
        bool viewport_x = ((e->layout_vw_mask | e->layout_vh_mask) &
                           (HW_LAYOUT_X | HW_LAYOUT_W)) != 0;
        bool viewport_y = ((e->layout_vw_mask | e->layout_vh_mask) &
                           (HW_LAYOUT_Y | HW_LAYOUT_H)) != 0;
        if (!viewport_x) {
            if (pw > 0.0f && e->w > pw) e->w = pw;
            if (e->x < px) e->x = px;
            if (pw > 0.0f && e->x + e->w > px + pw) e->x = px + pw - e->w;
        }
        if (!viewport_y) {
            if (ph > 0.0f && e->h > ph) e->h = ph;
            if (e->y < py) e->y = py;
            if (ph > 0.0f && e->y + e->h > py + ph) e->y = py + ph - e->h;
        }
    }

    for (int i = 0; i < *countp; ++i) if (els[i].auto_generated) {
        HwElement *b = &els[i]; int target = -1;
        if (b->generated_role >= 4 && b->generated_role <= 6) {
            const float button_w = 36.0f, gap = 0.0f, right_margin = 8.0f;
            float head_h = 44.0f;
            for (int h = 0; h < *countp; ++h)
                if (els[h].tag == HW_TAG_HEAD) { head_h = els[h].h; break; }
            b->x = W - right_margin - 3.0f * button_w - 2.0f * gap +
                   (float)(b->generated_role - 4) * (button_w + gap);
            b->y = (head_h - b->h) * 0.5f;
            b->open = true;
            continue;
        }
        if (b->generated_role == 2 || b->generated_role == 3) {
            for (int k = 0; k < *countp; ++k) if (!strcmp(els[k].id, b->generated_parent_id)) { target = k; break; }
            if (target < 0) continue;
            if (b->generated_role == 2) {
                static const int bx[] = { 12, 108, 204, 268 };
                int slot = (strstr(b->id, "_control_0") ? 0 : strstr(b->id, "_control_1") ? 1 : strstr(b->id, "_control_2") ? 2 : 3);
                b->x = els[target].x + bx[slot]; b->y = els[target].y + 8.0f;
            } else {
                b->x = els[target].x + 12.0f; b->y = els[target].y + (b->timeline_track_type == 1 ? 52.0f : 96.0f);
                b->w = els[target].w - 24.0f;
            }
            b->open = true;
            continue;
        }
        for (int k = 0; k < *countp; ++k) if (!strcmp(els[k].id, b->target_sidebar)) { target = k; break; }
        bool on_right = target >= 0 &&
            (!strcmp(els[target].side, "right") || !strcmp(els[target].dock_region, "right"));
        b->open = mobile; b->x = on_right ? W - b->w - 8.0f : 8.0f;
        b->y = 8.0f;
        if (mobile && !on_right) {
            for (int h = 0; h < *countp; ++h) if (els[h].tag == HW_TAG_HEAD) {
                for (int c = 0; c < els[h].child_count; ++c) {
                    int child = els[h].child_ids[c];
                    if (child >= 0 && child < *countp && els[child].tag == HW_TAG_TEXT && els[child].design_x < 64.0f)
                        els[child].x = b->w + 16.0f;
                }
            }
        }
    }
}

void hw_ui_set_layout_mode(HwContext *ctx, HwLayoutMode mode) {
    if (!ctx || mode < HW_LAYOUT_AUTO || mode > HW_LAYOUT_MOBILE) return;
    HwUiState *ui = hw_ctx_ui_state(ctx); if (!ui) return;
    ui->layout_mode = mode;
    (void)hw_save_resolution_config(ctx);
    hw_ui_layout(ctx, hw_context_get_width(ctx), hw_context_get_height(ctx));
}

void hw_auto_mode(HwContext *ctx) { hw_ui_set_layout_mode(ctx, HW_LAYOUT_AUTO); }
void hw_pc_mode(HwContext *ctx) { hw_ui_set_layout_mode(ctx, HW_LAYOUT_DESKTOP); }
void hw_cell_mode(HwContext *ctx) { hw_ui_set_layout_mode(ctx, HW_LAYOUT_MOBILE); }

bool hw_parse_frontend_wayland(HwContext *ctx, const char *path) {
    if (!ctx || !path) return false;
    unsigned char *buf = NULL;
    size_t sz = 0;
    if (hw_read_file_(path, &buf, &sz) != 0) return false;
    free(buf);
    return sz > 0;
}

/* ===================================================================
API Pública — Shaders SPIR-V
=================================================================== */
bool hw_parse_load_shaders(HwContext *ctx) {
    if (!ctx) return false;
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return false;
    
    HwPaths *paths = hw_ctx_paths(ctx);
    if (!paths) {
        fprintf(stderr, "[parse] erro: caminhos não inicializados\n");
        return false;
    }
    
    unsigned char *buf = NULL;
    size_t sz = 0;
    if (hw_read_file_(paths->vert_spv, &buf, &sz) == 0) {
        ps->vert_size = sz;
        ps->vert_spv = (uint32_t *)malloc(sz);
        memcpy(ps->vert_spv, buf, sz);
        free(buf);
    } else {
        fprintf(stderr, "[parse] aviso: %s ausente\n", paths->vert_spv);
    }
    
    if (hw_read_file_(paths->frag_spv, &buf, &sz) == 0) {
        ps->frag_size = sz;
        ps->frag_spv = (uint32_t *)malloc(sz);
        memcpy(ps->frag_spv, buf, sz);
        free(buf);
    } else {
        fprintf(stderr, "[parse] aviso: %s ausente\n", paths->frag_spv);
    }
    
    if (hw_read_file_(paths->textfrag_spv, &buf, &sz) == 0) {
        ps->textfrag_size = sz;
        ps->textfrag_spv = (uint32_t *)malloc(sz);
        memcpy(ps->textfrag_spv, buf, sz);
        free(buf);
    } else {
        fprintf(stderr, "[parse] aviso: %s ausente\n", paths->textfrag_spv);
    }
    return true;
}

/* ===================================================================
API Pública — Style
=================================================================== */
bool hw_parse_load_style(HwContext *ctx, const char *path) {
    if (!ctx || !path) return false;
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return false;
    
    unsigned char *buf = NULL;
    size_t sz = 0;
    if (hw_read_file_(path, &buf, &sz) != 0) return false;
    
    char *text = (char *)buf;
    size_t cap = 16, count = 0;
    char **lines = malloc(cap * sizeof(char *));
    if (!lines) { free(buf); return false; }
    
    char *start = text;
    for (size_t i = 0; i <= sz; i++) {
        if (text[i] == '\n' || text[i] == '\0') {
            size_t len = (size_t)(&text[i] - start);
            if (len > 0) {
                if (count == cap) {
                    cap *= 2;
                    char **nl = realloc(lines, cap * sizeof(char *));
                    if (!nl) { free(lines); free(buf); return false; }
                    lines = nl;
                }
                lines[count] = malloc(len + 1);
                if (!lines[count]) { free(lines); free(buf); return false; }
                memcpy(lines[count], start, len);
                lines[count][len] = '\0';
                count++;
            }
            start = &text[i + 1];
        }
    }
    free(buf);
    ps->style_lines = lines;
    ps->style_line_count = count;
    return true;
}

/* ===================================================================
API Pública — Blobs binários
=================================================================== */
static bool hw_load_blob_(HwContext *ctx, const char *path,
                          unsigned char **out_blob, size_t *out_size) {
    if (!ctx || !path) return false;
    unsigned char *buf = NULL;
    size_t sz = 0;
    if (hw_read_file_optional_(path, &buf, &sz) != 0) {
        fprintf(stderr, "[parse] aviso: %s ausente — ignorado\n", path);
        return true;
    }
    if (sz == 0) { free(buf); return true; }
    free(*out_blob);
    *out_blob = buf;
    *out_size = sz;
    return true;
}

bool hw_parse_load_backend(HwContext *ctx, const char *path) {
    HwParseState *ps = hw_parse_state(ctx);
    return ps ? hw_load_blob_(ctx, path, &ps->backend_blob, &ps->backend_size) : false;
}

bool hw_parse_load_extras(HwContext *ctx, const char *path) {
    HwParseState *ps = hw_parse_state(ctx);
    return ps ? hw_load_blob_(ctx, path, &ps->extras_blob, &ps->extras_size) : false;
}

bool hw_parse_load_basic(HwContext *ctx, const char *path) {
    HwParseState *ps = hw_parse_state(ctx);
    return ps ? hw_load_blob_(ctx, path, &ps->basic_blob, &ps->basic_size) : false;
}

bool hw_parse_load_eagleheart(HwContext *ctx, const char *path) {
    HwParseState *ps = hw_parse_state(ctx);
    return ps ? hw_load_blob_(ctx, path, &ps->eagleheart_blob, &ps->eagleheart_size) : false;
}

bool hw_parse_load_dbheart(HwContext *ctx, const char *path) {
    HwParseState *ps = hw_parse_state(ctx);
    return ps ? hw_load_blob_(ctx, path, &ps->dbheart_blob, &ps->dbheart_size) : false;
}

bool hw_parse_load_rabbit_txt(HwContext *ctx, const char *path) {
    HwParseState *ps = hw_parse_state(ctx);
    return ps ? hw_load_blob_(ctx, path, &ps->rabbit_txt_blob, &ps->rabbit_txt_size) : false;
}

bool hw_parse_load_rabbit_db(HwContext *ctx, const char *path) {
    if (!ctx || !path) return false;
    (void)path;
    fprintf(stderr, "[parse] aviso: rabbit_db (sqlite3) ainda nao integrado\n");
    HwParseState *ps = hw_parse_state(ctx);
    if (ps) ps->rabbit_db = NULL;
    return true;
}

/* ✅ CORRIGIDO: agora recebe HwContext * (ponteiro) */
bool hw_parse_load_fonts(HwContext *ctx) {
    if (!ctx) return false;
    /* Placeholder — fonte é carregada pelo módulo Vulkan */
    return true;
}

/* ===================================================================
API Pública — Módulos dinâmicos
=================================================================== */
bool hw_load_module(HwContext *ctx, uint32_t module_id) {
    if (!ctx) return false;
    if (module_id >= HW_MAX_MODULES) return false;
    
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return false;
    if (ps->modules[module_id].loaded) return true;
    
    HwPaths *paths = hw_ctx_paths(ctx);
    if (!paths) return false;
    
    char path[512];
    if (hw_paths_module_path(paths, module_id, path, sizeof(path)) != 0) {
        return false;
    }
    
    void *handle = dlopen(path, RTLD_NOW | RTLD_LOCAL);
    if (!handle) {
        fprintf(stderr, "[parse] aviso: modulo %u (%s) nao carregado: %s\n",
                module_id, path, dlerror());
        return false;
    }
    
    ps->modules[module_id].handle = handle;
    ps->modules[module_id].module_id = module_id;
    ps->modules[module_id].loaded = true;
    snprintf(ps->modules[module_id].name, sizeof(ps->modules[module_id].name),
             "Module%u", module_id + 1);
    if (ps->module_count <= module_id) ps->module_count = module_id + 1;
    
    fprintf(stderr, "[parse] modulo %u carregado: %s\n", module_id, path);
    return true;
}

bool hw_unload_module(HwContext *ctx, uint32_t module_id) {
    if (!ctx || module_id >= HW_MAX_MODULES) return false;
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return false;
    if (!ps->modules[module_id].loaded) return true;
    
    if (ps->modules[module_id].handle)
        dlclose(ps->modules[module_id].handle);
    ps->modules[module_id].handle = NULL;
    ps->modules[module_id].loaded = false;
    return true;
}

/* ===================================================================
API Pública — Sistema de Screens (SPA)
=================================================================== */
static void hw_screen_path_(HwContext *ctx, char *buf, size_t cap,
                            uint32_t sid, const char *file) {
    HwPaths *paths = hw_ctx_paths(ctx);
    if (paths) {
        hw_paths_screen_path(paths, sid, file, buf, cap);
    } else {
        buf[0] = '\0';
    }
}

bool hw_load_screen(HwContext *ctx, uint32_t screen_id) {
    if (!ctx) return false;
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return false;
    
    char path[512];
    bool ok = true;
    
    hw_screen_path_(ctx, path, sizeof(path), screen_id, "FrontEnd/FrontEnd_Vulkan.txt");
    ok &= hw_parse_frontend_vulkan(ctx, path);
    
    hw_screen_path_(ctx, path, sizeof(path), screen_id, "FrontEnd/FrontEnd_Wayland.txt");
    ok &= hw_parse_frontend_wayland(ctx, path);
    
    hw_screen_path_(ctx, path, sizeof(path), screen_id, "FrontEnd/Style.txt");
    ok &= hw_parse_load_style(ctx, path);
    
    if (!ps->vert_spv) ok &= hw_parse_load_shaders(ctx);
    
    hw_screen_path_(ctx, path, sizeof(path), screen_id, "BackEnd/BackEnD.bin");
    ok &= hw_parse_load_backend(ctx, path);
    
    hw_screen_path_(ctx, path, sizeof(path), screen_id, "BackEnd/Extras.bin");
    ok &= hw_parse_load_extras(ctx, path);
    
    hw_screen_path_(ctx, path, sizeof(path), screen_id, "BackEnd/Basic.bin");
    ok &= hw_parse_load_basic(ctx, path);
    
    ps->current_screen = screen_id;
    fprintf(stderr, "[parse] screen %u carregada\n", screen_id);
    return ok;
}

/* ===================================================================
✅ NOVO: Screen Main (Home) — Carregar e salvar menus
=================================================================== */
bool hw_load_main_screen(HwContext *ctx) {
    if (!ctx) return false;
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return false;
    
    fprintf(stderr, "[parse] carregando Screen 0 (main/home)...\n");
    if (!hw_load_screen(ctx, 0)) {
        fprintf(stderr, "[parse] erro: não foi possível carregar Screen 0\n");
        return false;
    }
    
    /* Salva elementos de menu (head, foot, sidebar, hamburger) */
    HwElement *elements = hw_ctx_elements(ctx);
    int *element_count = hw_ctx_element_count_ptr(ctx);
    ps->main_menu_count = 0;
    ps->main_menus_loaded = true;
    
    for (int i = 0; i < *element_count && ps->main_menu_count < 16; i++) {
        HwElement *e = &elements[i];
        if (e->tag == HW_TAG_HEAD ||
            e->tag == HW_TAG_FOOT ||
            e->tag == HW_TAG_SIDEBAR ||
            e->tag == HW_TAG_HAMBURGER_BUTTON) {
            ps->main_menus[ps->main_menu_count] = *e;
            ps->main_menu_count++;
        }
    }
    
    fprintf(stderr, "[parse] Screen 0 carregada, %d elementos de menu salvos\n",
            ps->main_menu_count);
    return true;
}

/* ===================================================================
✅ NOVO: API Pública — screen_main_menus
=================================================================== */
void hw_set_screen_main_menus(HwContext *ctx, bool enabled) {
    if (!ctx) return;
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return;
    ps->screen_main_menus = enabled;
    fprintf(stderr, "[parse] screen_main_menus = %s\n", enabled ? "true" : "false");
}

bool hw_is_main_menu_screen(const HwContext *ctx) {
    if (!ctx) return false;
    const HwParseState *ps = hw_context_get_parse_const(ctx);
    return ps ? ps->screen_main_menus : false;
}

int hw_get_main_menu_count(const HwContext *ctx) {
    if (!ctx) return 0;
    const HwParseState *ps = hw_context_get_parse_const(ctx);
    return (ps && ps->main_menus_loaded) ? ps->main_menu_count : 0;
}

/* ===================================================================
✅ NOVO: Navegação entre screens
=================================================================== */
void hw_go_to_home(HwContext *ctx) {
    if (!ctx) return;
    hw_set_screen_main_menus(ctx, false);
    hw_switch_screen(ctx, 0);
    fprintf(stderr, "[parse] navegando para Home (Screen 0)\n");
}

void hw_go_to_config(HwContext *ctx) {
    if (!ctx) return;
    hw_set_screen_main_menus(ctx, true);
    hw_switch_screen(ctx, 1);
    fprintf(stderr, "[parse] navegando para Config (Screen 1)\n");
}

/* ===================================================================
✅ MODIFICADO: hw_switch_screen — respeita screen_main_menus
=================================================================== */
bool hw_switch_screen(HwContext *ctx, uint32_t screen_id) {
    if (!ctx) return false;
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return false;
    
    hw_context_wait_vulkan_idle(ctx);
    
    /* Se a screen é "filha" da main, mantém os menus */
    bool keep_menus = ps->screen_main_menus;
    
    if (!keep_menus) {
        /* Screen normal: limpa tudo */
        int *element_count = hw_ctx_element_count_ptr(ctx);
        *element_count = 0;
        
        HwUiState *ui = hw_ctx_ui_state(ctx);
        if (ui) {
            ui->dropdown_open_id = -1;
            ui->sidebar_open_id = -1;
            ui->focused_id = -1;
            ui->hovered_id = -1;
        }
        
        free(ps->backend_blob); ps->backend_blob = NULL; ps->backend_size = 0;
        free(ps->extras_blob);  ps->extras_blob = NULL;  ps->extras_size = 0;
        free(ps->basic_blob);   ps->basic_blob = NULL;   ps->basic_size = 0;
        
        if (ps->style_lines) {
            for (size_t i = 0; i < ps->style_line_count; i++)
                free(ps->style_lines[i]);
            free(ps->style_lines);
            ps->style_lines = NULL;
            ps->style_line_count = 0;
        }
    } else {
        /* Screen filha: mantém menus, só limpa body */
        int *element_count = hw_ctx_element_count_ptr(ctx);
        HwElement *elements = hw_ctx_elements(ctx);
        int new_count = 0;
        
        for (int i = 0; i < *element_count; i++) {
            HwElement *e = &elements[i];
            if (e->tag == HW_TAG_HEAD ||
                e->tag == HW_TAG_FOOT ||
                e->tag == HW_TAG_SIDEBAR ||
                e->tag == HW_TAG_HAMBURGER_BUTTON) {
                elements[new_count] = *e;
                new_count++;
            }
        }
        *element_count = new_count;
        fprintf(stderr, "[parse] screen filha: mantidos %d elementos de menu\n", new_count);
    }
    
    /* Carrega a nova screen */
    bool ok = hw_load_screen(ctx, screen_id);
    
    /* Se é screen filha, adiciona os menus salvos da Screen 0 */
    if (keep_menus && ps->main_menus_loaded) {
        int *element_count = hw_ctx_element_count_ptr(ctx);
        HwElement *elements = hw_ctx_elements(ctx);
        for (int i = 0; i < ps->main_menu_count && *element_count < HW_MAX_ELEMENTS; i++) {
            elements[*element_count] = ps->main_menus[i];
            (*element_count)++;
        }
        fprintf(stderr, "[parse] screen filha: adicionados %d elementos de menu da Screen 0\n",
                ps->main_menu_count);
    }
    
    /* Reseta flag para a próxima screen */
    ps->screen_main_menus = false;
    return ok;
}

uint32_t hw_current_screen(const HwContext *ctx) {
    if (!ctx) return 0;
    const HwParseState *ps = hw_context_get_parse_const(ctx);
    return ps ? ps->current_screen : 0;
}

/* ===================================================================
API Pública — Artefatos padrão
=================================================================== */
bool hw_load_default_artifacts(HwContext *ctx) {
    if (!ctx) return false;
    HwPaths *paths = hw_ctx_paths(ctx);
    if (!paths) {
        fprintf(stderr, "[parse] erro: caminhos não inicializados\n");
        return false;
    }
    
    bool ok = true;
    ok &= hw_parse_frontend_vulkan(ctx, paths->vulkan);
    ok &= hw_parse_frontend_wayland(ctx, paths->wayland);
    ok &= hw_parse_load_shaders(ctx);
    ok &= hw_parse_load_style(ctx, paths->style);
    ok &= hw_parse_load_backend(ctx, paths->backend_bin);
    ok &= hw_parse_load_extras(ctx, paths->extras_bin);
    ok &= hw_parse_load_basic(ctx, paths->basic_bin);
    ok &= hw_parse_load_eagleheart(ctx, paths->eagleheart_bin);
    ok &= hw_parse_load_dbheart(ctx, paths->dbheart_bin);
    ok &= hw_parse_load_rabbit_txt(ctx, paths->rabbit_txt);
    ok &= hw_parse_load_rabbit_db(ctx, paths->rabbit_db);
    return ok;
}

/* ===================================================================
API Pública — Query de dados parseados
=================================================================== */
void hw_parse_get_shaders(HwContext *ctx,
                          uint32_t **out_vert, size_t *out_vert_size,
                          uint32_t **out_frag, size_t *out_frag_size,
                          uint32_t **out_textfrag, size_t *out_textfrag_size) {
    if (!ctx) return;
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return;
    
    if (out_vert)       *out_vert       = ps->vert_spv;
    if (out_vert_size)  *out_vert_size  = ps->vert_size;
    if (out_frag)       *out_frag       = ps->frag_spv;
    if (out_frag_size)  *out_frag_size  = ps->frag_size;
    if (out_textfrag)       *out_textfrag       = ps->textfrag_spv;
    if (out_textfrag_size)  *out_textfrag_size  = ps->textfrag_size;
}

void hw_parse_get_backend(HwContext *ctx,
                          unsigned char **out_blob, size_t *out_size) {
    if (!ctx) return;
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return;
    if (out_blob) *out_blob = ps->backend_blob;
    if (out_size) *out_size = ps->backend_size;
}

void hw_parse_get_style(HwContext *ctx,
                        char ***out_lines, size_t *out_count) {
    if (!ctx) return;
    HwParseState *ps = hw_parse_state(ctx);
    if (!ps) return;
    if (out_lines) *out_lines = ps->style_lines;
    if (out_count) *out_count = ps->style_line_count;
}

const char *hw_parse_get_font_path(HwContext *ctx) {
    if (!ctx) return NULL;
    HwPaths *paths = hw_ctx_paths(ctx);
    return paths ? paths->font : NULL;
}
