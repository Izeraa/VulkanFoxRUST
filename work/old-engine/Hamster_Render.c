//	###################################################################
/*
🐹 Hamster_Render.c — Implementação do módulo de renderização
═══════════════════════════════════════════════════════════════════════
Transforma elementos em vértices:
• Hit-testing (visibilidade + ordem de camadas)
• Upload de retângulos (backgrounds)
• Emissão de texto (atlas de fonte)

CORREÇÕES NESTA VERSÃO:
✅ NÃO ordena mais o array de elementos com qsort() a cada frame.
   Isso reembaralhava os elementos e invalidava TODOS os índices
   guardados (child_ids, menu_item_ids, focused_id, hovered_id,
   element_index) → cliques e foco caíam no elemento errado.
   Agora a ordem de desenho é um array LOCAL de índices
   (ordenação estável por camada; empate = ordem original).
✅ Hit-test respeita a camada (o topo é a maior camada), já que o
   array deixou de ser reordenado.
✅ Hit-test ignora texto puro e containers de camada (layer): ficam
   numa camada acima dos botões e "roubavam" o clique.
✅ Visibilidade calculada UMA vez por frame (antes: O(n × filhos)
   por elemento, várias vezes por frame).
✅ vkMapMemory checado (antes: ponteiro NULL era usado direto).
✅ Sem "extern" soltos: usa Hamster_Window.h.

ARQUITETURA:
Este módulo NÃO conhece Wayland. Fala com o Vulkan só pela API
pública de buffers (Hamster_Vulkan.h).
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#include "Hamster_Render.h"
#ifndef VFOX_NO_GLTF
#include "Hamster_Gltf.h"
#endif
#include "Hamster_Window.h"
#include "Hamster_Layers.h"
#include "Hamster_Vulkan.h"
#include "Hamster_Font.h"
#include <vulkan/vulkan.h>
#include <stdio.h>
#include <string.h>
#include <math.h>

/* ===================================================================
Ordem de desenho e visibilidade (calculadas uma vez e reutilizadas)
=================================================================== */
/* Preenche order[] com índices ordenados por camada (insertion sort
   ESTÁVEL: mesma camada mantém a ordem original). Retorna a contagem. */
static int hw_build_order_(const HwElement *els, int n, int *order) {
    if (n > HW_MAX_ELEMENTS) n = HW_MAX_ELEMENTS;
    int cnt = 0;
    for (int i = 0; i < n; i++) {
        int j = cnt++;
        while (j > 0 && els[order[j - 1]].layer > els[i].layer) {
            order[j] = order[j - 1];
            j--;
        }
        order[j] = i;
    }
    return cnt;
}

static bool hw_is_container_(const HwElement *e) {
    if (e->tag == HW_TAG_DROPDOWN || e->tag == HW_TAG_SIDEBAR) return true;
    return e->dock_enabled && (!strcmp(e->dock_region, "left") || !strcmp(e->dock_region, "right")) &&
           (e->tag == HW_TAG_DOCK_AREA || e->tag == HW_TAG_DOCK_PANEL || e->tag == HW_TAG_SPECIAL_DOCK);
}

static void hw_rotate_point_(const HwElement *e, float *x, float *y) {
    if (!e || e->dock_rotation == 0.0f) return;
    float cx = e->x + e->w * 0.5f, cy = e->y + e->h * 0.5f;
    float dx = *x - cx, dy = *y - cy;
    float a = e->dock_rotation * 0.017453292519943295f;
    float c = cosf(a), s = sinf(a);
    *x = cx + dx * c - dy * s;
    *y = cy + dx * s + dy * c;
}

/* vis[i] = elemento i deve ser desenhado / receber input */
static void hw_compute_visibility_(const HwElement *els, int n,
                                   bool active_3d, bool mobile_mode,
                                   bool timeline_video, bool timeline_audio,
                                   uint32_t layer_min, uint32_t layer_max,
                                   const HwLayerState *layers, bool *vis) {
    if (n > HW_MAX_ELEMENTS) n = HW_MAX_ELEMENTS;
    for (int i = 0; i < n; i++) {
        const HwElement *e = &els[i];
        vis[i] = true;
        if (e->layer < 0 || (uint32_t)e->layer < layer_min || (uint32_t)e->layer > layer_max) vis[i] = false;
        /* Camadas em execução: escondida, fora da faixa ou fora do solo não aparece. */
        if (layers && !hw_layers_is_drawn(layers, e->layer)) vis[i] = false;
        /* Elementos das camadas 1–150 exigem o modo 3D. */
        if (e->layer <= HW_LAYER_3D_MAX && !active_3d) vis[i] = false;
        if (e->mobile_only && !mobile_mode) vis[i] = false;
        if (e->timeline_track_type == 1 && !timeline_video) vis[i] = false;
        if (e->timeline_track_type == 2 && !timeline_audio) vis[i] = false;
        /* Dropdown/sidebar fechados não aparecem */
        if (hw_is_container_(e) && !e->open) vis[i] = false;
    }
    /* Filhos de dropdown/sidebar fechado também ficam ocultos */
    for (int p = 0; p < n; p++) {
        const HwElement *par = &els[p];
        if (!hw_is_container_(par) || par->open) continue;
        for (int c = 0; c < par->child_count && c < HW_MAX_CHILDREN; c++) {
            int id = par->child_ids[c];
            if (id >= 0 && id < n) vis[id] = false;
        }
        for (int c = 0; c < par->menu_item_count && c < HW_MAX_MENU_ITEMS; c++) {
            int id = par->menu_item_ids[c];
            if (id >= 0 && id < n) vis[id] = false;
        }
    }
}

/* Acesso aos dados do contexto (retorna false se algo estiver ausente) */
static bool hw_get_scene_(HwContext *ctx, HwElement **els, int *n, bool *active_3d) {
    if (!ctx) return false;
    *els = hw_context_get_elements(ctx);
    *n = hw_context_get_element_count(ctx);
    bool *a3d = hw_context_get_active_3d_ptr(ctx);
    if (!*els || !a3d || *n <= 0) return false;
    *active_3d = *a3d;
    if (*n > HW_MAX_ELEMENTS) *n = HW_MAX_ELEMENTS;
    return true;
}

/* ===================================================================
Hit-testing — visibilidade
=================================================================== */
bool hw_render_element_visible(HwContext *ctx, int idx) {
    HwElement *els; int n; bool a3d;
    if (!hw_get_scene_(ctx, &els, &n, &a3d)) return false;
    if (idx < 0 || idx >= n) return false;
    bool vis[HW_MAX_ELEMENTS];
    const HwUiState *ui = hw_context_get_ui_state_const(ctx);
    hw_compute_visibility_(els, n, a3d, ui && ui->mobile_mode,
                           ui && ui->timeline_video_added, ui && ui->timeline_audio_added,
                           ui ? ui->active_layer_min : 1, ui ? ui->active_layer_max : 200,
                           hw_context_get_layers_const(ctx), vis);
    return vis[idx];
}

/* ===================================================================
Hit-testing — point-in-rect (o TOPO é a maior camada)
=================================================================== */
int hw_render_hit_test(HwContext *ctx, float x, float y) {
    HwElement *els; int n; bool a3d;
    if (!hw_get_scene_(ctx, &els, &n, &a3d)) return -1;
    int  order[HW_MAX_ELEMENTS];
    bool vis[HW_MAX_ELEMENTS];
    int cnt = hw_build_order_(els, n, order);
    const HwUiState *ui = hw_context_get_ui_state_const(ctx);
    hw_compute_visibility_(els, n, a3d, ui && ui->mobile_mode,
                           ui && ui->timeline_video_added, ui && ui->timeline_audio_added,
                           ui ? ui->active_layer_min : 1, ui ? ui->active_layer_max : 200,
                           hw_context_get_layers_const(ctx), vis);
    const HwLayerState *layers_ = hw_context_get_layers_const(ctx);
    for (int k = cnt - 1; k >= 0; k--) {
        int i = order[k];
        if (!vis[i]) continue;
        const HwElement *e = &els[i];
        if (layers_ && !hw_layers_accepts_input(layers_, e->layer)) continue;   /* camada travada */
        /* Texto puro e containers de camada (Layer_N) não são interativos:
           não devem bloquear o que está embaixo (uma camada alta cobre a
           janela inteira e engoliria o clique nas camadas de baixo). */
        if (e->tag == HW_TAG_TEXT || e->tag == HW_TAG_MESSAGE || e->tag == HW_TAG_LAYER) continue;
        float px = x, py = y;
        if (e->dock_rotation != 0.0f) {
            float cx = e->x + e->w * 0.5f, cy = e->y + e->h * 0.5f;
            float dx = x - cx, dy = y - cy;
            float a = -e->dock_rotation * 0.017453292519943295f;
            float c = cosf(a), s = sinf(a);
            px = cx + dx * c - dy * s; py = cy + dx * s + dy * c;
        }
        if (px >= e->x && px <= e->x + e->w &&
            py >= e->y && py <= e->y + e->h) {
            float radius = e->border_radius;
            float max_radius = fminf(e->w, e->h) * 0.5f;
            if (radius > max_radius) radius = max_radius;
            if (radius > 0.0f) {
                float qx = fmaxf(e->x + radius, fminf(px, e->x + e->w - radius));
                float qy = fmaxf(e->y + radius, fminf(py, e->y + e->h - radius));
                float dx = px - qx, dy = py - qy;
                if (dx * dx + dy * dy > radius * radius) continue;
            }
            return i;
        }
    }
    return -1;
}

static bool hw_push_solid_rect_(float *data, uint32_t *count, uint32_t max,
                                float x, float y, float w, float h,
                                const float color[4]) {
    if (*count + 6 > max || w <= 0.0f || h <= 0.0f) return false;
    float verts[48] = {
        x,y,0,0,color[0],color[1],color[2],color[3],
        x+w,y,1,0,color[0],color[1],color[2],color[3],
        x+w,y+h,1,1,color[0],color[1],color[2],color[3],
        x,y,0,0,color[0],color[1],color[2],color[3],
        x+w,y+h,1,1,color[0],color[1],color[2],color[3],
        x,y+h,0,1,color[0],color[1],color[2],color[3]
    };
    memcpy(&data[(size_t)*count * 8], verts, sizeof(verts));
    *count += 6;
    return true;
}

static void hw_push_solid_line_(float *data, uint32_t *count, uint32_t max,
                                float x0, float y0, float x1, float y1,
                                float thickness, const float color[4]) {
    float dx = x1 - x0, dy = y1 - y0;
    float length = sqrtf(dx * dx + dy * dy);
    if (length <= 0.001f || *count + 6 > max) return;
    float nx = -dy / length * thickness * 0.5f;
    float ny =  dx / length * thickness * 0.5f;
    float px[4] = { x0+nx, x1+nx, x1-nx, x0-nx };
    float py[4] = { y0+ny, y1+ny, y1-ny, y0-ny };
    const int order[6] = { 0,1,2,0,2,3 };
    for (int i = 0; i < 6; ++i) {
        int q = order[i];
        size_t o = (size_t)(*count + (uint32_t)i) * 8;
        data[o] = px[q]; data[o+1] = py[q];
        data[o+2] = (q == 1 || q == 2) ? 1.0f : 0.0f;
        data[o+3] = (q >= 2) ? 1.0f : 0.0f;
        data[o+4] = color[0]; data[o+5] = color[1];
        data[o+6] = color[2]; data[o+7] = color[3];
    }
    *count += 6;
}

static void hw_draw_window_control_icon_(float *data, uint32_t *count,
                                         uint32_t max, const HwElement *e) {
    const float white[4] = {1,1,1,1};
    float cx = e->x + e->w * 0.5f, cy = e->y + e->h * 0.5f;
    if (e->generated_role == 4) { /* minimizar */
        (void)hw_push_solid_rect_(data, count, max, cx-6.0f, cy+4.0f, 12.0f, 2.0f, white);
    } else if (e->generated_role == 5) { /* maximizar/restaurar */
        (void)hw_push_solid_rect_(data, count, max, cx-6.0f, cy-6.0f, 12.0f, 1.5f, white);
        (void)hw_push_solid_rect_(data, count, max, cx-6.0f, cy+4.5f, 12.0f, 1.5f, white);
        (void)hw_push_solid_rect_(data, count, max, cx-6.0f, cy-6.0f, 1.5f, 12.0f, white);
        (void)hw_push_solid_rect_(data, count, max, cx+4.5f, cy-6.0f, 1.5f, 12.0f, white);
    } else if (e->generated_role == 6) { /* fechar */
        hw_push_solid_line_(data, count, max, cx-5.0f, cy-5.0f, cx+5.0f, cy+5.0f, 1.8f, white);
        hw_push_solid_line_(data, count, max, cx+5.0f, cy-5.0f, cx-5.0f, cy+5.0f, 1.8f, white);
    }
}

/* ===================================================================
Upload de vértices de retângulos
=================================================================== */
static void hw_upload_rect_vertices_(HwContext *ctx, const HwElement *els,
                                     const int *order, int cnt, const bool *vis) {
    VkBuffer rect_buffer = VK_NULL_HANDLE;
    VkDeviceMemory rect_memory = VK_NULL_HANDLE;
    uint32_t max_vertices = 0;
    hw_vulkan_get_vertex_buffer_info(ctx, &rect_buffer, &rect_memory, &max_vertices,
                                     NULL, NULL, NULL);
    VkDevice device = hw_vulkan_get_device(ctx);

    float *data = NULL;
    if (device == VK_NULL_HANDLE || rect_memory == VK_NULL_HANDLE || max_vertices == 0 ||
        vkMapMemory(device, rect_memory, 0, VK_WHOLE_SIZE, 0, (void **)&data) != VK_SUCCESS ||
        !data) {
        hw_vulkan_set_rect_vertex_count(ctx, 0);
        return;
    }

    uint32_t v = 0;
    for (int k = 0; k < cnt; k++) {
        int i = order[k];
        if (!vis[i]) continue;
        const HwElement *e = &els[i];
        /* Texto é emitido separadamente */
        if (e->tag == HW_TAG_TEXT || e->tag == HW_TAG_MESSAGE) continue;

        float radius = e->border_radius;
        float max_radius = fminf(e->w, e->h) * 0.5f;
        if (radius > max_radius) radius = max_radius;
        if (radius < 0.0f) radius = 0.0f;
        if (radius > 0.01f) {
            enum { ARC_SEGMENTS = 8, ARC_POINTS = 36, ROUND_VERTICES = 108 };
            if (v + ROUND_VERTICES > max_vertices) break;
            float px[ARC_POINTS], py[ARC_POINTS];
            const float cx[4] = { e->x + e->w - radius, e->x + e->w - radius,
                                  e->x + radius, e->x + radius };
            const float cy[4] = { e->y + radius, e->y + e->h - radius,
                                  e->y + e->h - radius, e->y + radius };
            const float start[4] = { -90.0f, 0.0f, 90.0f, 180.0f };
            int pcount = 0;
            for (int corner = 0; corner < 4; ++corner) {
                for (int step = 0; step <= ARC_SEGMENTS; ++step) {
                    float a = (start[corner] + 90.0f * (float)step / ARC_SEGMENTS) * 0.017453292519943295f;
                    px[pcount] = cx[corner] + cosf(a) * radius;
                    py[pcount] = cy[corner] + sinf(a) * radius;
                    pcount++;
                }
            }
            float verts[ROUND_VERTICES * 8];
            float center_x = e->x + e->w * 0.5f, center_y = e->y + e->h * 0.5f;
            for (int tri = 0; tri < ARC_POINTS; ++tri) {
                int next = (tri + 1) % ARC_POINTS;
                float tx[3] = { center_x, px[tri], px[next] };
                float ty[3] = { center_y, py[tri], py[next] };
                float uvx[3] = { 0.5f, (px[tri] - e->x) / e->w, (px[next] - e->x) / e->w };
                float uvy[3] = { 0.5f, (py[tri] - e->y) / e->h, (py[next] - e->y) / e->h };
                for (int q = 0; q < 3; ++q) {
                    hw_rotate_point_(e, &tx[q], &ty[q]);
                    size_t o = (size_t)(tri * 3 + q) * 8;
                    verts[o] = tx[q]; verts[o + 1] = ty[q];
                    verts[o + 2] = uvx[q]; verts[o + 3] = uvy[q];
                    verts[o + 4] = e->bg[0]; verts[o + 5] = e->bg[1];
                    verts[o + 6] = e->bg[2]; verts[o + 7] = e->bg[3];
                }
            }
            memcpy(&data[(size_t)v * 8], verts, sizeof(verts));
            v += ROUND_VERTICES;
        } else {
            if (v + 6 > max_vertices) break;
            float p[8] = { e->x,e->y, e->x+e->w,e->y,
                           e->x+e->w,e->y+e->h, e->x,e->y+e->h };
            for (int q = 0; q < 4; ++q) hw_rotate_point_(e, &p[q * 2], &p[q * 2 + 1]);
            float verts[48] = {
                p[0],p[1],0,0,e->bg[0],e->bg[1],e->bg[2],e->bg[3],
                p[2],p[3],1,0,e->bg[0],e->bg[1],e->bg[2],e->bg[3],
                p[4],p[5],1,1,e->bg[0],e->bg[1],e->bg[2],e->bg[3],
                p[0],p[1],0,0,e->bg[0],e->bg[1],e->bg[2],e->bg[3],
                p[4],p[5],1,1,e->bg[0],e->bg[1],e->bg[2],e->bg[3],
                p[6],p[7],0,1,e->bg[0],e->bg[1],e->bg[2],e->bg[3],
            };
            memcpy(&data[(size_t)v * 8], verts, sizeof(verts));
            v += 6;
        }
        if (e->tag == HW_TAG_WINDOW_CONTROL)
            hw_draw_window_control_icon_(data, &v, max_vertices, e);
 #ifndef VFOX_NO_GLTF
        if (e->tag == HW_TAG_BODY3D && e->gltf_scene)
            hw_gltf_append_projected(e, data, &v, max_vertices);
 #endif
    }

    vkUnmapMemory(device, rect_memory);
    hw_vulkan_set_rect_vertex_count(ctx, v);
}

/* ===================================================================
Emissão de vértices de texto
=================================================================== */
typedef struct {
    float    *data;
    uint32_t  v;
    uint32_t  max_v;
} HwTextCursor;

static void hw_emit_char_(HwTextCursor *c, const HwFont *font, char ch,
                          float *pen_x, float pen_y,
                          float r, float g, float b, float a) {
    const HwGlyph *gl = hw_font_glyph(font, ch);   /* faz cast p/ unsigned char */
    if (!gl) return;
    if (c->v + 6 > c->max_v) return;

    float x0 = *pen_x + gl->xoff;
    float y0 = pen_y + gl->yoff;
    float x1 = x0 + (float)gl->w;
    float y1 = y0 + (float)gl->h;

    float verts[48] = {
        x0, y0, gl->u0, gl->v0, r, g, b, a,
        x1, y0, gl->u1, gl->v0, r, g, b, a,
        x1, y1, gl->u1, gl->v1, r, g, b, a,
        x0, y0, gl->u0, gl->v0, r, g, b, a,
        x1, y1, gl->u1, gl->v1, r, g, b, a,
        x0, y1, gl->u0, gl->v1, r, g, b, a,
    };
    memcpy(&c->data[(size_t)c->v * 8], verts, sizeof(verts));
    c->v += 6;
    *pen_x += gl->advance;
}

static void hw_emit_string_(HwTextCursor *c, const HwFont *font, const char *s,
                            float x, float y, float r, float g, float b, float a) {
    if (!s) return;
    float pen = x;
    for (const char *p = s; *p; p++)
        hw_emit_char_(c, font, *p, &pen, y, r, g, b, a);
}

static void hw_upload_text_vertices_(HwContext *ctx, const HwElement *els,
                                     const int *order, int cnt, const bool *vis) {
    HwFont *font = hw_vulkan_get_font(ctx);
    if (!font) {
        hw_vulkan_set_text_vertex_count(ctx, 0);
        return;
    }

    VkBuffer text_buffer = VK_NULL_HANDLE;
    VkDeviceMemory text_memory = VK_NULL_HANDLE;
    uint32_t max_vertices = 0;
    hw_vulkan_get_vertex_buffer_info(ctx, NULL, NULL, NULL,
                                     &text_buffer, &text_memory, &max_vertices);
    VkDevice device = hw_vulkan_get_device(ctx);

    float *data = NULL;
    if (device == VK_NULL_HANDLE || text_memory == VK_NULL_HANDLE || max_vertices == 0 ||
        vkMapMemory(device, text_memory, 0, VK_WHOLE_SIZE, 0, (void **)&data) != VK_SUCCESS ||
        !data) {
        hw_vulkan_set_text_vertex_count(ctx, 0);
        return;
    }

    HwTextCursor cur = { data, 0, max_vertices };
    for (int k = 0; k < cnt; k++) {
        int i = order[k];
        if (!vis[i]) continue;
        const HwElement *e = &els[i];
        if (!e->label[0]) continue;

        float r = e->fg[0], g = e->fg[1], b = e->fg[2], a = e->fg[3];

        /* Ajusta contraste se fg e bg forem muito parecidos */
        float lum_bg = 0.299f * e->bg[0] + 0.587f * e->bg[1] + 0.114f * e->bg[2];
        float lum_fg = 0.299f * r + 0.587f * g + 0.114f * b;
        if (fabsf(lum_fg - lum_bg) < 0.3f) {
            if (lum_bg > 0.5f) { r = 0.0f; g = 0.0f; b = 0.0f; }
            else               { r = 1.0f; g = 1.0f; b = 1.0f; }
            a = 1.0f;
        }

        /* Centralizado vertical e horizontalmente */
        float ty = e->y + (e->h - font->size_px) * 0.5f + font->ascent * 0.6f;
        float tw = hw_font_measure(font, e->label);
        float tx = e->x + (e->w - tw) * 0.5f;

        hw_emit_string_(&cur, font, e->label, tx, ty, r, g, b, a);
    }

    vkUnmapMemory(device, text_memory);
    hw_vulkan_set_text_vertex_count(ctx, cur.v);
}

/* ===================================================================
API Pública — Upload completo
=================================================================== */
void hw_render_upload_vertices(HwContext *ctx) {
    if (!ctx) return;
    HwElement *els; int n; bool a3d;
    if (!hw_get_scene_(ctx, &els, &n, &a3d)) {
        hw_vulkan_set_rect_vertex_count(ctx, 0);
        hw_vulkan_set_text_vertex_count(ctx, 0);
        return;
    }
    int  order[HW_MAX_ELEMENTS];
    bool vis[HW_MAX_ELEMENTS];
    int cnt = hw_build_order_(els, n, order);
    const HwUiState *ui = hw_context_get_ui_state_const(ctx);
    hw_compute_visibility_(els, n, a3d, ui && ui->mobile_mode,
                           ui && ui->timeline_video_added,
                           ui && ui->timeline_audio_added,
                           ui ? ui->active_layer_min : 1, ui ? ui->active_layer_max : 200,
                           hw_context_get_layers_const(ctx), vis);
    hw_upload_rect_vertices_(ctx, els, order, cnt, vis);
    hw_upload_text_vertices_(ctx, els, order, cnt, vis);
}

/* ===================================================================
API Pública — Query
=================================================================== */
uint32_t hw_render_get_rect_vertex_count(const HwContext *ctx) {
    return hw_vulkan_get_rect_vertex_count(ctx);
}

uint32_t hw_render_get_text_vertex_count(const HwContext *ctx) {
    return hw_vulkan_get_text_vertex_count(ctx);
}
