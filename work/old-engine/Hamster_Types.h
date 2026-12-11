//	###################################################################
/*
🐹 Hamster_Types.h — Tipos, constantes e enums da engine VulkanFox
FONTE ÚNICA DE TIPOS:
• Constantes (HW_MAX_ELEMENTS, camadas, etc.)
• Enums (HwTag)
• Structs (HwElement, HwUiState, HwModule)
• Forward declaration de HwContext (opaco)

IMPORTANTE:
• Este arquivo NÃO contém implementação.
• Este arquivo NÃO define HwContext completo.
• HwContext é definido somente em Hamster_Window.c.
• As funções públicas ficam nos headers específicos:
  Hamster_Window.h  (API pública de alto nível)
  Hamster_Parse.h   (parsing e loading)
  Hamster_Vulkan.h  (Vulkan)
  Hamster_Wayland.h (Wayland)
  Hamster_Render.h  (renderização)
  Hamster_Input.h   (input)
*/
//	###################################################################

#ifndef HAMSTER_TYPES_H
#define HAMSTER_TYPES_H

#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ===================================================================
Forward declarations — Wayland
Evita incluir <wayland-client.h> em todos os módulos.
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

/* ===================================================================
Constantes — Limites gerais
=================================================================== */
#define HW_MAX_ELEMENTS      256
#define HW_MAX_VERTICES      4096
#define HW_MAX_FRAMES        2
#define HW_MAX_CHILDREN      64
#define HW_MAX_MENU_ITEMS    64
#define HW_MAX_TEXT          256
#define HW_MAX_ID            128
#define HW_MAX_ACTION        32
#define HW_MAX_MODULES       8

/* ===================================================================
Constantes — Camadas e modos
• 1..150   → conteúdo 3D (renderizado pelo renderer Vulkan)
• 151..200 → UI 2D
• 201      → MiniApp 2D (1D)
• 202..210 → LightApps 2D (9L)
=================================================================== */
#define HW_LAYER_MIN          1
#define HW_LAYER_MAX        210
#define HW_LAYER_2D_COUNT    50
#define HW_LAYER_2D_MIN     151
#define HW_LAYER_3D_MAX     150
#define HW_LAYER_3D_MIN      HW_LAYER_MIN

/* ===================================================================
Constantes — Bandas 2D semânticas
=================================================================== */
#define HW_L2D_SHADOW          151
#define HW_L2D_CHROME          152
#define HW_L2D_STRUCT          153
#define HW_L2D_STRUCT_TOP      154
#define HW_L2D_SIDEBAR         156
#define HW_L2D_ELEMENT         157
#define HW_L2D_BOX             158
#define HW_L2D_CONTENT         159
#define HW_L2D_TRIGGER         166
#define HW_L2D_POPOVER         167
#define HW_L2D_OVERLAY         173
#define HW_L2D_BACKDROP        174
#define HW_L2D_MODAL           175
#define HW_L2D_TEXT            183
#define HW_L2D_TEXT_POPOVER    184
#define HW_L2D_TEXT_OVERLAY    185
#define HW_L2D_TEXT_MODAL      186
#define HW_L2D_TOOLTIP         191
#define HW_L2D_TOAST           192
#define HW_L2D_DEBUG           200

/* ===================================================================
Enum — Tags de elemento renderizável
=================================================================== */
typedef enum HwTag {
    HW_TAG_BUTTON = 0,
    HW_TAG_DROPDOWN_BUTTON,
    HW_TAG_HAMBURGER_BUTTON,
    HW_TAG_DROPDOWN,
    HW_TAG_SIDEBAR,
    HW_TAG_BODY,
    HW_TAG_TEXT,
    HW_TAG_MESSAGE,
    HW_TAG_DIV,
    HW_TAG_CHILDREN,
    HW_TAG_HEAD,
    HW_TAG_FOOT,
    HW_TAG_BODY3D,
    HW_TAG_LAYER,
    HW_TAG_CONNECTED_BOX,
    HW_TAG_FLYING_BOX,
    HW_TAG_FULLBOX,
    HW_TAG_WINDOW_CONTROL,
    HW_TAG_DOCK_AREA,
    HW_TAG_DOCK_PANEL,
    HW_TAG_SPECIAL_DOCK,
    HW_TAG_TIMELINE,
    HW_TAG_UNKNOWN
} HwTag;

typedef enum HwLayoutMode {
    HW_LAYOUT_AUTO = 0,
    HW_LAYOUT_DESKTOP,
    HW_LAYOUT_MOBILE
} HwLayoutMode;

/* ===================================================================
Struct — Elemento renderizável
Este é o elemento consumido por:
• Hamster_Parse.c
• Hamster_Render.c
• Hamster_Input.c
• Hamster_Vulkan.c
=================================================================== */
typedef struct HwElement {
    char     id[HW_MAX_ID];
    char     label[HW_MAX_TEXT];
    /* Fonte externa da cena 3D (caminho relativo ao app ou absoluto). */
    char     asset_file[HW_MAX_TEXT];
    char     asset_format[16];
    void    *gltf_scene; /* handle de cena pertencente ao importador Rust */
    size_t   gltf_primitive_count;
    float    gltf_bounds_min[3], gltf_bounds_max[3];
    HwTag    tag;
    int      element_index;
    int      layer;
    float    x;
    float    y;
    float    w;
    float    h;
    float    fg[4];
    float    bg[4];
    float    font_size;
    float    border_radius;
    float    design_x, design_y, design_w, design_h;
    /* Medidas explícitas preservadas pelo WolfTranslate: cada valor é px ou %. */
    char     layout_parent_id[HW_MAX_ID];
    float    layout_x, layout_y, layout_w, layout_h;
    uint8_t  layout_measure_mask;
    uint8_t  layout_percent_mask;
    uint8_t  layout_vw_mask;
    uint8_t  layout_vh_mask;
    float    mobile_x, mobile_y, mobile_w, mobile_h;
    bool     mobile_x_set, mobile_y_set, mobile_w_set, mobile_h_set;
    float    dock_width, dock_height;
    float    dock_min_width, dock_max_width;
    float    dock_min_height, dock_max_height;
    float    dock_rotation;
    char     text_align[24];
    bool     open;
    bool     dock_enabled;
    bool     dock_movable;
    bool     dock_resizable;
    bool     dock_accepts_panels;
    bool     auto_generated;
    bool     mobile_only;
    int      generated_role; /* 1=hamburger, 2=timeline control, 3=timeline track */
    int      timeline_track_type; /* 1=video, 2=audio */
    char     generated_parent_id[HW_MAX_ID];
    char     dock_region[16];
    char     dock_orientation[16];
    char     dock_target_area[HW_MAX_ID];
    char     direction[16];
    char     side[16];
    char     trigger_id[HW_MAX_ID];
    char     target_sidebar[HW_MAX_ID];
    char     engine_action[HW_MAX_ACTION];
    char     on_pointer_button[HW_MAX_TEXT];
    char     on_pointer_motion[HW_MAX_TEXT];
    char     on_pointer_enter[HW_MAX_TEXT];
    char     on_pointer_leave[HW_MAX_TEXT];
    char     on_keyboard_key[HW_MAX_TEXT];
    char     on_change[HW_MAX_TEXT];
    char     on_focus[HW_MAX_TEXT];
    char     on_blur[HW_MAX_TEXT];
    int      child_ids[HW_MAX_CHILDREN];
    int      child_count;
    int      menu_item_ids[HW_MAX_MENU_ITEMS];
    int      menu_item_count;
    uint64_t sort_key;
} HwElement;

/* ===================================================================
Struct — Estado global da UI
=================================================================== */
typedef struct HwUiState {
    int dropdown_open_id;
    int sidebar_open_id;
    int sidebar_closed_id;
    HwLayoutMode layout_mode;
    bool mobile_mode;
    bool timeline_video_added;
    bool timeline_audio_added;
    uint32_t layout_width, layout_height;
    uint32_t design_view_width, design_view_height;
    uint32_t responsive_breakpoint;
    uint32_t active_layer_min, active_layer_max;
    bool responsive_enabled;
    bool mobile_sidebars_hamburger;
    bool mobile_docks_hamburger;
    int focused_id;
    int hovered_id;
} HwUiState;

/* ===================================================================
Struct — Módulo dinâmico
=================================================================== */
typedef struct HwModule {
    void    *handle;
    char     name[64];
    uint32_t module_id;
    bool     loaded;
} HwModule;

/* ===================================================================
Contexto opaco
A definição real fica em Hamster_Window.c.
Nenhum módulo deve acessar HwContext diretamente.
Use os accessors definidos em Hamster_Window.c.
=================================================================== */
typedef struct HwContext HwContext;

#ifdef __cplusplus
}
#endif

#endif /* HAMSTER_TYPES_H */
