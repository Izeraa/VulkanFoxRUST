//	###################################################################
/*
🐹 Hamster_Vulkan.h — Módulo Vulkan da engine VulkanFox
═══════════════════════════════════════════════════════════════════════
Responsabilidades:
• Criação de VkInstance e VkSurfaceKHR (Wayland)
• Seleção de physical device e criação de logical device
• Swapchain (criação, recreação, query)
• Render pass
• Pipelines (retângulos + texto)
• Framebuffers
• Command pools e buffers
• Sync objects (semaphores, fences)
• Vertex buffers (retângulos e texto)
• Descriptor pool

CORREÇÕES APLICADAS:
✅ Removidos forward declarations manuais de tipos Vulkan
   (conflitavam com <vulkan/vulkan.h> do internal.h)
✅ Incluído <vulkan/vulkan.h> diretamente
✅ Incluído <stddef.h> para size_t

Dependências:
• Hamster_Types.h (tipos base)
• Hamster_Font.h (para pipeline de texto)
• <vulkan/vulkan.h> (tipos Vulkan)

ARQUITETURA:
Este módulo NÃO conhece a lógica de renderização de elementos.
Ele apenas provê a infraestrutura Vulkan. A lógica de upload de
vértices e emissão de texto fica em Hamster_Render.h.
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#ifndef HAMSTER_VULKAN_H
#define HAMSTER_VULKAN_H

#include "Hamster_Types.h"
#include <vulkan/vulkan.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ===================================================================
Forward declaration — Hamster_Font
=================================================================== */
struct HwFont;

/* ===================================================================
Constantes do módulo Vulkan
=================================================================== */
#ifndef HW_VK_MAX_FRAMES
#define HW_VK_MAX_FRAMES 2
#endif

/* ===================================================================
API PÚBLICA — Ciclo de vida
=================================================================== */
/* Inicializa Vulkan: instance, surface, device, swapchain, render pass.
   Retorna 0 em sucesso, -1 em erro. */
int hw_vulkan_init(HwContext *ctx);

/* Libera todos os recursos Vulkan. */
void hw_vulkan_destroy(HwContext *ctx);

/* ===================================================================
API PÚBLICA — Setup de pipelines e buffers
=================================================================== */
/* Cria pipelines de retângulos e texto.
   ✅ Busca shaders do módulo Parse automaticamente se vk->vert_spv for NULL. */
int hw_vulkan_create_pipelines(HwContext *ctx);

/* Cria framebuffers (um por swapchain image). */
int hw_vulkan_create_framebuffers(HwContext *ctx);

/* Cria command pool e command buffers. */
int hw_vulkan_create_commands(HwContext *ctx);

/* Cria semaphores e fences para sincronização. */
int hw_vulkan_create_sync(HwContext *ctx);

/* Cria vertex buffers para retângulos e texto. */
int hw_vulkan_create_vertex_buffers(HwContext *ctx);

/* Cria descriptor pool (necessário para a fonte).
   ✅ Idempotente: pode ser chamada várias vezes sem problema. */
int hw_vulkan_create_descriptor_pool(HwContext *ctx);

/* ===================================================================
API PÚBLICA — Renderização
=================================================================== */
/* Renderiza um frame.
   Retorna:
   •  0 = sucesso
   •  1 = precisa recriar swapchain
   • <0 = erro */
int hw_vulkan_render_frame(HwContext *ctx);

/* ===================================================================
API PÚBLICA — Query
=================================================================== */
uint32_t hw_vulkan_get_width(const HwContext *ctx);
uint32_t hw_vulkan_get_height(const HwContext *ctx);
VkDevice hw_vulkan_get_device(const HwContext *ctx);
VkPhysicalDevice hw_vulkan_get_physical_device(const HwContext *ctx);
VkQueue hw_vulkan_get_queue(const HwContext *ctx);
uint32_t hw_vulkan_get_queue_family(const HwContext *ctx);
VkDescriptorPool hw_vulkan_get_descriptor_pool(const HwContext *ctx);

/* ===================================================================
API PÚBLICA — Upload de vértices (usado por Hamster_Render)
=================================================================== */
void hw_vulkan_get_vertex_buffer_info(HwContext *ctx,
                                      VkBuffer *out_rect_buffer,
                                      VkDeviceMemory *out_rect_memory,
                                      uint32_t *out_rect_max_vertices,
                                      VkBuffer *out_text_buffer,
                                      VkDeviceMemory *out_text_memory,
                                      uint32_t *out_text_max_vertices);

void hw_vulkan_set_rect_vertex_count(HwContext *ctx, uint32_t count);
void hw_vulkan_set_text_vertex_count(HwContext *ctx, uint32_t count);
uint32_t hw_vulkan_get_rect_vertex_count(const HwContext *ctx);
uint32_t hw_vulkan_get_text_vertex_count(const HwContext *ctx);

/* ===================================================================
API PÚBLICA — Fonte
=================================================================== */
struct HwFont *hw_vulkan_get_font(const HwContext *ctx);
void hw_vulkan_set_font(HwContext *ctx, struct HwFont *font);

/* ===================================================================
API PÚBLICA — Shaders SPIR-V
=================================================================== */
void hw_vulkan_set_shaders(HwContext *ctx,
                           uint32_t *vert, size_t vert_size,
                           uint32_t *frag, size_t frag_size,
                           uint32_t *textfrag, size_t textfrag_size);

/* ===================================================================
API PÚBLICA — 3D (malhas com profundidade)
O 3D é desenhado ANTES da UI 2D, no mesmo render pass. A UI 2D tem teste
de profundidade desligado e sempre aparece por cima.
Formato do vértice: 12 floats = pos(x,y,z) normal(x,y,z) uv(u,v) cor(r,g,b,a)
(o mesmo VfoxGltfVertex da libwolfstorm_gltf). Os índices são locais à malha.
=================================================================== */
/* Zera a lista de desenhos 3D do quadro atual (chamar antes dos _add).
   Deve ser chamado depois do vkWaitForFences do quadro (o render_frame
   já garante isso, pois chama hw_render_upload_vertices nesse ponto). */
void hw_vulkan_mesh_begin_frame(HwContext *ctx);

/* Acrescenta uma malha indexada (lista de triângulos) com a sua matriz MVP.
   Copia vértices e índices para o buffer do quadro; o chamador pode liberar
   os seus dados logo depois. index_count deve ser múltiplo de 3.
   Retorna true se entrou; false se o 3D está desligado ou o buffer encheu. */
bool hw_vulkan_mesh_add(HwContext *ctx,
                        const float *vertices, uint32_t vertex_count,
                        const uint32_t *indices, uint32_t index_count,
                        const float mvp[16]);

/* true se o pipeline 3D foi criado (shaders presentes). */
bool hw_vulkan_is_3d_ready(const HwContext *ctx);

/* ===================================================================
API PÚBLICA — Swapchain
=================================================================== */
/* Recria swapchain (após resize da janela).
   ✅ CORRIGIDO: também recria command buffers. */
int hw_vulkan_recreate_swapchain(HwContext *ctx);

/* Espera a GPU terminar todas as operações. */
void hw_vulkan_wait_idle(HwContext *ctx);

#ifdef __cplusplus
}
#endif

#endif /* HAMSTER_VULKAN_H */