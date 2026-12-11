//	###################################################################
/*
🐹 Hamster_Vulkan_internal.h — Estrutura interna do módulo Vulkan
═══════════════════════════════════════════════════════════════════════
Este header é INTERNO da engine.
Usado por:
• Hamster_Vulkan.c
• Hamster_Window.c

NÃO deve ser usado por código externo da engine.

Responsabilidade:
Definir a estrutura completa HwVulkanState, permitindo:
• calloc(1, sizeof(HwVulkanState))
• acesso direto aos campos internos
• destruição correta dos recursos Vulkan

CORREÇÕES APLICADAS:
✅ Comentários quebrados corrigidos (barra-asterisco no lugar errado)

IMPORTANTE:
Esta estrutura precisa ser nomeada:
    typedef struct HwVulkanState { ... } HwVulkanState;

NÃO use struct anônima aqui, porque Hamster_Window.c precisa
declarar/definir ponteiros compatíveis com HwVulkanState*.
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#ifndef HAMSTER_VULKAN_INTERNAL_H
#define HAMSTER_VULKAN_INTERNAL_H

#include <vulkan/vulkan.h>
#include "Hamster_Types.h"
#include "Hamster_Vulkan.h"
#include "Hamster_Font.h"

#ifdef __cplusplus
extern "C" {
#endif

/* ===================================================================
Constantes internas
=================================================================== */
#ifndef HW_VK_MAX_FRAMES
#define HW_VK_MAX_FRAMES 2
#endif

/* 3D: limites dos buffers de malhas (por quadro em voo) e da lista de desenhos. */
#ifndef HW_VK_MESH_MAX_VERTICES
#define HW_VK_MESH_MAX_VERTICES 524288u   /* 48 bytes cada = 24 MB por quadro */
#endif
#ifndef HW_VK_MESH_MAX_INDICES
#define HW_VK_MESH_MAX_INDICES 2097152u   /* uint32; 8 MB por quadro */
#endif
#ifndef HW_VK_MESH_MAX_DRAWS
#define HW_VK_MESH_MAX_DRAWS 64
#endif
/* Vértice 3D = 12 floats, IDÊNTICO ao VfoxGltfVertex da libwolfstorm_gltf:
   pos3 (0) | normal3 (3) | uv2 (6) | cor4 (8). Vai do importador à GPU sem conversão. */
#define HW_VK_MESH_FLOATS 12

typedef struct HwMeshDraw {
    uint32_t first_index;    /* relativo à região de índices do quadro */
    uint32_t index_count;
    int32_t  vertex_offset;  /* soma aos índices (início da malha na região) */
    float    mvp[16];        /* proj * view * model, coluna-major */
} HwMeshDraw;

/* ===================================================================
Estrutura interna do estado Vulkan
=================================================================== */
typedef struct HwVulkanState {
    /* ---------------------------------------------------------------
    Instance / Surface
    --------------------------------------------------------------- */
    VkInstance            instance;
    VkSurfaceKHR          surface;

    /* ---------------------------------------------------------------
    Device
    --------------------------------------------------------------- */
    VkPhysicalDevice      phys;
    VkDevice              device;
    VkQueue               queue;
    uint32_t              queue_family;

    /* ---------------------------------------------------------------
    Swapchain
    --------------------------------------------------------------- */
    VkSwapchainKHR        swapchain;
    VkFormat              format;
    VkExtent2D            extent;
    VkImage              *images;
    VkImageView          *image_views;
    uint32_t              image_count;

    /* ---------------------------------------------------------------
    Render pass
    --------------------------------------------------------------- */
    VkRenderPass          render_pass;

    /* ---------------------------------------------------------------
    Pipelines
    --------------------------------------------------------------- */
    VkPipelineLayout      pipeline_layout_rect;
    VkPipeline            pipeline_rect;
    VkPipelineLayout      pipeline_layout_text;
    VkPipeline            pipeline_text;

    /* ---------------------------------------------------------------
    Framebuffers
    --------------------------------------------------------------- */
    VkFramebuffer        *framebuffers;

    /* ---------------------------------------------------------------
    Command pool / command buffers
    --------------------------------------------------------------- */
    VkCommandPool         cmd_pool;
    VkCommandBuffer      *cmd_buffers;

    /* ---------------------------------------------------------------
    Vertex buffer — retângulos
    Layout por vértice:
      vec2 pos
      vec2 uv
      vec4 color
    Total: 8 floats
    --------------------------------------------------------------- */
    VkBuffer              vertex_buffer;
    VkDeviceMemory        vertex_memory;
    uint32_t              vertex_count;
    uint32_t              max_vertices;

    /* ---------------------------------------------------------------
    Vertex buffer — texto
    --------------------------------------------------------------- */
    VkBuffer              text_buffer;
    VkDeviceMemory        text_memory;
    uint32_t              text_vertex_count;
    uint32_t              text_max_vertices;

    /* ---------------------------------------------------------------
    Fonte / atlas
    --------------------------------------------------------------- */
    HwFont               *font;
    VkDescriptorPool      desc_pool;

    /* ---------------------------------------------------------------
    Sincronização
    --------------------------------------------------------------- */
    VkSemaphore           image_available[HW_VK_MAX_FRAMES];
    VkSemaphore           render_finished[HW_VK_MAX_FRAMES];
    VkFence               in_flight[HW_VK_MAX_FRAMES];
    uint32_t              current_frame;

    /* ---------------------------------------------------------------
    Shaders SPIR-V
    IMPORTANTE:
    Estes ponteiros podem ser emprestados pelo módulo Parse.
    Então Hamster_Vulkan.c NÃO deve dar free neles se o Parse
    também for responsável por liberar.
    --------------------------------------------------------------- */
    uint32_t             *vert_spv;
    size_t                vert_size;
    uint32_t             *frag_spv;
    size_t                frag_size;
    uint32_t             *textfrag_spv;
    size_t                textfrag_size;

    /* ---------------------------------------------------------------
    Profundidade (anexo do render pass; recriada com a swapchain)
    --------------------------------------------------------------- */
    VkFormat              depth_format;
    VkImage               depth_image;
    VkDeviceMemory        depth_memory;
    VkImageView           depth_view;

    /* ---------------------------------------------------------------
    Pipeline 3D (pos3 + normal3 + uv2 + cor4, push constant = mat4 MVP)
    Opcional: se os shaders .spv não existirem, o 3D fica desligado
    e a UI 2D continua normalmente.
    --------------------------------------------------------------- */
    VkPipelineLayout      pipeline_layout_3d;
    VkPipeline            pipeline_3d;
    uint32_t             *vert3d_spv;      /* pertence ao Vulkan (free no destroy) */
    size_t                vert3d_size;
    uint32_t             *frag3d_spv;
    size_t                frag3d_size;

    /* Buffers de malhas: HW_VK_MAX_FRAMES regiões de vértices e de índices */
    VkBuffer              mesh_buffer;
    VkDeviceMemory        mesh_memory;
    float                *mesh_mapped;     /* mapeamento persistente */
    VkBuffer              mesh_index_buffer;
    VkDeviceMemory        mesh_index_memory;
    uint32_t             *mesh_index_mapped;
    uint32_t              mesh_frame;      /* região em uso neste quadro */
    uint32_t              mesh_cursor;     /* vértices já gravados na região */
    uint32_t              mesh_index_cursor; /* índices já gravados na região */
    uint32_t              mesh_draw_count;
    HwMeshDraw            mesh_draws[HW_VK_MESH_MAX_DRAWS];
    bool                  mesh_overflow_warned;

    /* ---------------------------------------------------------------
    Estado
    --------------------------------------------------------------- */
    bool                  framebuffer_resized;
    bool                  initialized;
} HwVulkanState;

#ifdef __cplusplus
}
#endif

#endif /* HAMSTER_VULKAN_INTERNAL_H */