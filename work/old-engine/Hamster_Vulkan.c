//	###################################################################
/*
🐹 Hamster_Vulkan.c — Implementação do módulo Vulkan
═══════════════════════════════════════════════════════════════════════
CORREÇÕES APLICADAS:
✅ Includes sem espaços
✅ hw_vulkan_create_pipelines() busca shaders do Parse automaticamente
   (antes vk->vert_spv era NULL → janela preta!)
✅ hw_vulkan_create_descriptor_pool() é idempotente (pode chamar várias vezes)
✅ recreate_swapchain recria cmd_buffers (evita crash no resize)
✅ Ordem de destruição corrigida (font ANTES do desc_pool)
✅ Tratamento de janela minimizada (w=0/h=0)
✅ current_frame sempre avança (evita stuck no resize)
✅ Verificações de NULL em malloc
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#include "Hamster_Vulkan.h"
#include "Hamster_Vulkan_internal.h"
#include "Hamster_Font.h"
#include "Hamster_Parse.h"
#include "Hamster_Paths.h"
#include <vulkan/vulkan.h>
#include <vulkan/vulkan_wayland.h>
#include <wayland-client.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>

/* ===================================================================
Helpers — acesso ao estado Vulkan
=================================================================== */
static inline HwVulkanState *hw_vk_state(HwContext *ctx) {
    extern HwVulkanState *hw_context_get_vulkan(HwContext *ctx);
    return hw_context_get_vulkan(ctx);
}

/* ===================================================================
Helpers — Memória
=================================================================== */
static uint32_t hw_vk_find_mem_(VkPhysicalDevice phys, uint32_t filter,
                                VkMemoryPropertyFlags props) {
    VkPhysicalDeviceMemoryProperties mp;
    vkGetPhysicalDeviceMemoryProperties(phys, &mp);
    for (uint32_t i = 0; i < mp.memoryTypeCount; i++) {
        if ((filter & (1u << i)) &&
            (mp.memoryTypes[i].propertyFlags & props) == props) {
            return i;
        }
    }
    return UINT32_MAX;
}

/* ===================================================================
Helpers — Buffer genérico
=================================================================== */
static int hw_vk_create_buffer_ex_(HwVulkanState *vk, VkDeviceSize size,
                                   VkBufferUsageFlags usage,
                                   VkBuffer *buf, VkDeviceMemory *mem) {
    VkBufferCreateInfo b = {0};
    b.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO;
    b.size = size;
    b.usage = usage;
    b.sharingMode = VK_SHARING_MODE_EXCLUSIVE;

    if (vkCreateBuffer(vk->device, &b, NULL, buf) != VK_SUCCESS) return -1;

    VkMemoryRequirements req;
    vkGetBufferMemoryRequirements(vk->device, *buf, &req);

    uint32_t mt = hw_vk_find_mem_(vk->phys, req.memoryTypeBits,
                                   VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT |
                                   VK_MEMORY_PROPERTY_HOST_COHERENT_BIT);
    if (mt == UINT32_MAX) return -1;

    VkMemoryAllocateInfo a = {0};
    a.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
    a.allocationSize = req.size;
    a.memoryTypeIndex = mt;

    if (vkAllocateMemory(vk->device, &a, NULL, mem) != VK_SUCCESS) return -1;
    vkBindBufferMemory(vk->device, *buf, *mem, 0);
    return 0;
}

/* Buffer de vértices (2D: retângulos e texto). */
static int hw_vk_create_buffer_(HwVulkanState *vk, VkDeviceSize size,
                                VkBuffer *buf, VkDeviceMemory *mem) {
    return hw_vk_create_buffer_ex_(vk, size, VK_BUFFER_USAGE_VERTEX_BUFFER_BIT, buf, mem);
}

/* ===================================================================
Seleção de physical device
=================================================================== */
static int hw_vk_pick_physical_(HwVulkanState *vk) {
    uint32_t c = 0;
    vkEnumeratePhysicalDevices(vk->instance, &c, NULL);
    if (!c) return -1;

    VkPhysicalDevice *d = malloc(sizeof(VkPhysicalDevice) * c);
    if (!d) return -1;

    vkEnumeratePhysicalDevices(vk->instance, &c, d);
    for (uint32_t i = 0; i < c; i++) {
        uint32_t qc = 0;
        vkGetPhysicalDeviceQueueFamilyProperties(d[i], &qc, NULL);
        VkQueueFamilyProperties *q = malloc(sizeof(VkQueueFamilyProperties) * qc);
        if (!q) continue;

        vkGetPhysicalDeviceQueueFamilyProperties(d[i], &qc, q);
        for (uint32_t j = 0; j < qc; j++) {
            if (!(q[j].queueFlags & VK_QUEUE_GRAPHICS_BIT)) continue;
            VkBool32 sup = 0;
            vkGetPhysicalDeviceSurfaceSupportKHR(d[i], j, vk->surface, &sup);
            if (sup) {
                vk->phys = d[i];
                vk->queue_family = j;
                free(q);
                free(d);
                return 0;
            }
        }
        free(q);
    }
    free(d);
    return -1;
}

/* ===================================================================
Criação de swapchain
=================================================================== */
static int hw_vk_create_swapchain_(HwVulkanState *vk, uint32_t width, uint32_t height) {
    VkSurfaceCapabilitiesKHR caps;
    vkGetPhysicalDeviceSurfaceCapabilitiesKHR(vk->phys, vk->surface, &caps);

    uint32_t fc = 0;
    vkGetPhysicalDeviceSurfaceFormatsKHR(vk->phys, vk->surface, &fc, NULL);
    if (!fc) return -1;

    VkSurfaceFormatKHR *f = malloc(sizeof(VkSurfaceFormatKHR) * fc);
    if (!f) return -1;
    vkGetPhysicalDeviceSurfaceFormatsKHR(vk->phys, vk->surface, &fc, f);

    VkSurfaceFormatKHR ch = f[0];
    for (uint32_t i = 0; i < fc; i++) {
        if (f[i].format == VK_FORMAT_B8G8R8A8_SRGB &&
            f[i].colorSpace == VK_COLOR_SPACE_SRGB_NONLINEAR_KHR) {
            ch = f[i];
            break;
        }
    }
    free(f);
    vk->format = ch.format;

    VkExtent2D ext;
    if (caps.currentExtent.width != UINT32_MAX) {
        ext = caps.currentExtent;
    } else {
        ext.width = width;
        ext.height = height;
        if (ext.width < caps.minImageExtent.width) ext.width = caps.minImageExtent.width;
        if (ext.height < caps.minImageExtent.height) ext.height = caps.minImageExtent.height;
        if (ext.width > caps.maxImageExtent.width) ext.width = caps.maxImageExtent.width;
        if (ext.height > caps.maxImageExtent.height) ext.height = caps.maxImageExtent.height;
    }
    vk->extent = ext;

    uint32_t ic = caps.minImageCount + 1;
    if (caps.maxImageCount > 0 && ic > caps.maxImageCount) {
        ic = caps.maxImageCount;
    }

    VkSwapchainCreateInfoKHR sci = {0};
    sci.sType = VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR;
    sci.surface = vk->surface;
    sci.minImageCount = ic;
    sci.imageFormat = ch.format;
    sci.imageColorSpace = ch.colorSpace;
    sci.imageExtent = ext;
    sci.imageArrayLayers = 1;
    sci.imageUsage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT;
    sci.imageSharingMode = VK_SHARING_MODE_EXCLUSIVE;
    sci.preTransform = caps.currentTransform;
    sci.compositeAlpha = VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR;
    sci.presentMode = VK_PRESENT_MODE_FIFO_KHR;
    sci.clipped = VK_TRUE;

    if (vkCreateSwapchainKHR(vk->device, &sci, NULL, &vk->swapchain) != VK_SUCCESS) {
        return -1;
    }

    vkGetSwapchainImagesKHR(vk->device, vk->swapchain, &vk->image_count, NULL);
    vk->images = malloc(sizeof(VkImage) * vk->image_count);
    vk->image_views = malloc(sizeof(VkImageView) * vk->image_count);
    if (!vk->images || !vk->image_views) return -1;

    vkGetSwapchainImagesKHR(vk->device, vk->swapchain, &vk->image_count, vk->images);
    for (uint32_t i = 0; i < vk->image_count; i++) {
        VkImageViewCreateInfo vci = {0};
        vci.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO;
        vci.image = vk->images[i];
        vci.viewType = VK_IMAGE_VIEW_TYPE_2D;
        vci.format = ch.format;
        vci.subresourceRange.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
        vci.subresourceRange.levelCount = 1;
        vci.subresourceRange.layerCount = 1;
        if (vkCreateImageView(vk->device, &vci, NULL, &vk->image_views[i]) != VK_SUCCESS) {
            return -1;
        }
    }
    return 0;
}

/* ===================================================================
Profundidade (3D)
O anexo de profundidade existe SEMPRE no render pass; a UI 2D apenas o
ignora (teste de profundidade desligado nos pipelines 2D).
=================================================================== */
static int hw_vk_pick_depth_format_(HwVulkanState *vk) {
    const VkFormat cand[] = {
        VK_FORMAT_D32_SFLOAT,
        VK_FORMAT_D32_SFLOAT_S8_UINT,
        VK_FORMAT_D24_UNORM_S8_UINT
    };
    for (size_t i = 0; i < sizeof(cand) / sizeof(cand[0]); i++) {
        VkFormatProperties fp;
        vkGetPhysicalDeviceFormatProperties(vk->phys, cand[i], &fp);
        if (fp.optimalTilingFeatures & VK_FORMAT_FEATURE_DEPTH_STENCIL_ATTACHMENT_BIT) {
            vk->depth_format = cand[i];
            return 0;
        }
    }
    return -1;
}

static void hw_vk_destroy_depth_(HwVulkanState *vk) {
    if (!vk || !vk->device) return;
    if (vk->depth_view)   vkDestroyImageView(vk->device, vk->depth_view, NULL);
    if (vk->depth_image)  vkDestroyImage(vk->device, vk->depth_image, NULL);
    if (vk->depth_memory) vkFreeMemory(vk->device, vk->depth_memory, NULL);
    vk->depth_view = VK_NULL_HANDLE;
    vk->depth_image = VK_NULL_HANDLE;
    vk->depth_memory = VK_NULL_HANDLE;
}

static int hw_vk_create_depth_(HwVulkanState *vk) {
    if (vk->depth_view != VK_NULL_HANDLE) return 0;   /* já existe */
    if (vk->depth_format == VK_FORMAT_UNDEFINED) return -1;

    VkImageCreateInfo ici = {0};
    ici.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO;
    ici.imageType = VK_IMAGE_TYPE_2D;
    ici.format = vk->depth_format;
    ici.extent.width = vk->extent.width;
    ici.extent.height = vk->extent.height;
    ici.extent.depth = 1;
    ici.mipLevels = 1;
    ici.arrayLayers = 1;
    ici.samples = VK_SAMPLE_COUNT_1_BIT;
    ici.tiling = VK_IMAGE_TILING_OPTIMAL;
    ici.usage = VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT;
    ici.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
    ici.initialLayout = VK_IMAGE_LAYOUT_UNDEFINED;
    if (vkCreateImage(vk->device, &ici, NULL, &vk->depth_image) != VK_SUCCESS) goto fail;

    VkMemoryRequirements req;
    vkGetImageMemoryRequirements(vk->device, vk->depth_image, &req);
    uint32_t mt = hw_vk_find_mem_(vk->phys, req.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
    if (mt == UINT32_MAX) goto fail;

    VkMemoryAllocateInfo mai = {0};
    mai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
    mai.allocationSize = req.size;
    mai.memoryTypeIndex = mt;
    if (vkAllocateMemory(vk->device, &mai, NULL, &vk->depth_memory) != VK_SUCCESS) goto fail;
    if (vkBindImageMemory(vk->device, vk->depth_image, vk->depth_memory, 0) != VK_SUCCESS) goto fail;

    VkImageViewCreateInfo vci = {0};
    vci.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO;
    vci.image = vk->depth_image;
    vci.viewType = VK_IMAGE_VIEW_TYPE_2D;
    vci.format = vk->depth_format;
    vci.subresourceRange.aspectMask = VK_IMAGE_ASPECT_DEPTH_BIT;
    if (vk->depth_format != VK_FORMAT_D32_SFLOAT)
        vci.subresourceRange.aspectMask |= VK_IMAGE_ASPECT_STENCIL_BIT;
    vci.subresourceRange.levelCount = 1;
    vci.subresourceRange.layerCount = 1;
    if (vkCreateImageView(vk->device, &vci, NULL, &vk->depth_view) != VK_SUCCESS) goto fail;
    return 0;

fail:
    fprintf(stderr, "[vulkan] erro ao criar imagem de profundidade\n");
    hw_vk_destroy_depth_(vk);
    return -1;
}

/* ===================================================================
Criação de render pass (cor + profundidade)
=================================================================== */
static int hw_vk_create_render_pass_(HwVulkanState *vk) {
    if (hw_vk_pick_depth_format_(vk) != 0) {
        fprintf(stderr, "[vulkan] erro: nenhum formato de profundidade suportado\n");
        return -1;
    }

    VkAttachmentDescription at[2] = {0};
    at[0].format = vk->format;
    at[0].samples = VK_SAMPLE_COUNT_1_BIT;
    at[0].loadOp = VK_ATTACHMENT_LOAD_OP_CLEAR;
    at[0].storeOp = VK_ATTACHMENT_STORE_OP_STORE;
    at[0].stencilLoadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE;
    at[0].stencilStoreOp = VK_ATTACHMENT_STORE_OP_DONT_CARE;
    at[0].initialLayout = VK_IMAGE_LAYOUT_UNDEFINED;
    at[0].finalLayout = VK_IMAGE_LAYOUT_PRESENT_SRC_KHR;

    at[1].format = vk->depth_format;
    at[1].samples = VK_SAMPLE_COUNT_1_BIT;
    at[1].loadOp = VK_ATTACHMENT_LOAD_OP_CLEAR;
    at[1].storeOp = VK_ATTACHMENT_STORE_OP_DONT_CARE;
    at[1].stencilLoadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE;
    at[1].stencilStoreOp = VK_ATTACHMENT_STORE_OP_DONT_CARE;
    at[1].initialLayout = VK_IMAGE_LAYOUT_UNDEFINED;
    at[1].finalLayout = VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL;

    VkAttachmentReference cref = {0};
    cref.attachment = 0;
    cref.layout = VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL;

    VkAttachmentReference dref = {0};
    dref.attachment = 1;
    dref.layout = VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL;

    VkSubpassDescription s = {0};
    s.pipelineBindPoint = VK_PIPELINE_BIND_POINT_GRAPHICS;
    s.colorAttachmentCount = 1;
    s.pColorAttachments = &cref;
    s.pDepthStencilAttachment = &dref;

    VkSubpassDependency d = {0};
    d.srcSubpass = VK_SUBPASS_EXTERNAL;
    d.dstSubpass = 0;
    d.srcStageMask = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT |
                     VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT;
    d.srcAccessMask = VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
    d.dstStageMask = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT |
                     VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT;
    d.dstAccessMask = VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT |
                      VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;

    VkRenderPassCreateInfo rpci = {0};
    rpci.sType = VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO;
    rpci.attachmentCount = 2;
    rpci.pAttachments = at;
    rpci.subpassCount = 1;
    rpci.pSubpasses = &s;
    rpci.dependencyCount = 1;
    rpci.pDependencies = &d;

    return vkCreateRenderPass(vk->device, &rpci, NULL, &vk->render_pass) == VK_SUCCESS ? 0 : -1;
}

/* ===================================================================
Criação de pipeline (genérico)
=================================================================== */
static int hw_vk_create_one_pipeline_(HwVulkanState *vk,
                                      const uint32_t *vert_spv, size_t vert_size,
                                      const uint32_t *frag_spv, size_t frag_size,
                                      VkDescriptorSetLayout set_layout,
                                      VkPipelineLayout *out_layout,
                                      VkPipeline *out_pipeline) {
    if (!vert_spv || !frag_spv || vert_size == 0 || frag_size == 0) return -1;

    VkShaderModuleCreateInfo vci = {0};
    vci.sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO;
    vci.codeSize = vert_size;
    vci.pCode = vert_spv;
    VkShaderModule vm;
    if (vkCreateShaderModule(vk->device, &vci, NULL, &vm) != VK_SUCCESS) return -1;

    VkShaderModuleCreateInfo fci = {0};
    fci.sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO;
    fci.codeSize = frag_size;
    fci.pCode = frag_spv;
    VkShaderModule fm;
    if (vkCreateShaderModule(vk->device, &fci, NULL, &fm) != VK_SUCCESS) {
        vkDestroyShaderModule(vk->device, vm, NULL);
        return -1;
    }

    VkPipelineShaderStageCreateInfo st[2] = {0};
    st[0].sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO;
    st[0].stage = VK_SHADER_STAGE_VERTEX_BIT;
    st[0].module = vm;
    st[0].pName = "main";
    st[1].sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO;
    st[1].stage = VK_SHADER_STAGE_FRAGMENT_BIT;
    st[1].module = fm;
    st[1].pName = "main";

    VkVertexInputBindingDescription b = {0};
    b.binding = 0;
    b.stride = sizeof(float) * 8;
    b.inputRate = VK_VERTEX_INPUT_RATE_VERTEX;

    VkVertexInputAttributeDescription at[3] = {0};
    at[0].location = 0; at[0].binding = 0;
    at[0].format = VK_FORMAT_R32G32_SFLOAT;
    at[0].offset = 0;
    at[1].location = 1; at[1].binding = 0;
    at[1].format = VK_FORMAT_R32G32_SFLOAT;
    at[1].offset = sizeof(float) * 2;
    at[2].location = 2; at[2].binding = 0;
    at[2].format = VK_FORMAT_R32G32B32A32_SFLOAT;
    at[2].offset = sizeof(float) * 4;

    VkPipelineVertexInputStateCreateInfo vin = {0};
    vin.sType = VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO;
    vin.vertexBindingDescriptionCount = 1;
    vin.pVertexBindingDescriptions = &b;
    vin.vertexAttributeDescriptionCount = 3;
    vin.pVertexAttributeDescriptions = at;

    VkPipelineInputAssemblyStateCreateInfo ia = {0};
    ia.sType = VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO;
    ia.topology = VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST;

    VkPipelineViewportStateCreateInfo vp = {0};
    vp.sType = VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO;
    vp.viewportCount = 1;
    vp.scissorCount = 1;

    VkPipelineRasterizationStateCreateInfo rs = {0};
    rs.sType = VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO;
    rs.polygonMode = VK_POLYGON_MODE_FILL;
    rs.cullMode = VK_CULL_MODE_NONE;
    rs.frontFace = VK_FRONT_FACE_COUNTER_CLOCKWISE;
    rs.lineWidth = 1.0f;

    VkPipelineMultisampleStateCreateInfo ms = {0};
    ms.sType = VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO;
    ms.rasterizationSamples = VK_SAMPLE_COUNT_1_BIT;

    VkPipelineColorBlendAttachmentState cba = {0};
    cba.colorWriteMask = 0xF;
    cba.blendEnable = VK_TRUE;
    cba.srcColorBlendFactor = VK_BLEND_FACTOR_SRC_ALPHA;
    cba.dstColorBlendFactor = VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA;
    cba.colorBlendOp = VK_BLEND_OP_ADD;
    cba.srcAlphaBlendFactor = VK_BLEND_FACTOR_ONE;
    cba.dstAlphaBlendFactor = VK_BLEND_FACTOR_ZERO;
    cba.alphaBlendOp = VK_BLEND_OP_ADD;

    VkPipelineColorBlendStateCreateInfo cb = {0};
    cb.sType = VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO;
    cb.attachmentCount = 1;
    cb.pAttachments = &cba;

    /* UI 2D: sem teste nem escrita de profundidade (sempre por cima do 3D). */
    VkPipelineDepthStencilStateCreateInfo dss = {0};
    dss.sType = VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO;
    dss.depthTestEnable = VK_FALSE;
    dss.depthWriteEnable = VK_FALSE;
    dss.depthCompareOp = VK_COMPARE_OP_ALWAYS;

    VkDynamicState dyn[2] = { VK_DYNAMIC_STATE_VIEWPORT, VK_DYNAMIC_STATE_SCISSOR };
    VkPipelineDynamicStateCreateInfo ds = {0};
    ds.sType = VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO;
    ds.dynamicStateCount = 2;
    ds.pDynamicStates = dyn;

    VkPushConstantRange pcr = {0};
    pcr.stageFlags = VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT;
    pcr.size = sizeof(float) * 4;

    VkPipelineLayoutCreateInfo plc = {0};
    plc.sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO;
    plc.pushConstantRangeCount = 1;
    plc.pPushConstantRanges = &pcr;
    if (set_layout != VK_NULL_HANDLE) {
        plc.setLayoutCount = 1;
        plc.pSetLayouts = &set_layout;
    }

    if (vkCreatePipelineLayout(vk->device, &plc, NULL, out_layout) != VK_SUCCESS) {
        vkDestroyShaderModule(vk->device, vm, NULL);
        vkDestroyShaderModule(vk->device, fm, NULL);
        return -1;
    }

    VkGraphicsPipelineCreateInfo g = {0};
    g.sType = VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO;
    g.stageCount = 2;
    g.pStages = st;
    g.pVertexInputState = &vin;
    g.pInputAssemblyState = &ia;
    g.pViewportState = &vp;
    g.pRasterizationState = &rs;
    g.pMultisampleState = &ms;
    g.pColorBlendState = &cb;
    g.pDepthStencilState = &dss;
    g.pDynamicState = &ds;
    g.layout = *out_layout;
    g.renderPass = vk->render_pass;

    VkResult res = vkCreateGraphicsPipelines(vk->device, VK_NULL_HANDLE, 1, &g, NULL, out_pipeline);
    vkDestroyShaderModule(vk->device, vm, NULL);
    vkDestroyShaderModule(vk->device, fm, NULL);

    return res == VK_SUCCESS ? 0 : -1;
}

/* ===================================================================
Pipeline 3D (pos3 + normal3 + uv2 + cor4; push constant = mat4 MVP, 64 bytes)
Convenções de hamster_Camera.h: projeção com Y invertido e depth [0,1].
O Y invertido troca o sentido dos triângulos na tela; por isso o culling
fica DESLIGADO por enquanto (ao ligar, usar frontFace CLOCKWISE para
faces CCW do glTF).
=================================================================== */
static int hw_vk_create_pipeline_3d_(HwVulkanState *vk) {
    if (!vk->vert3d_spv || !vk->frag3d_spv || !vk->vert3d_size || !vk->frag3d_size) return -1;

    VkShaderModuleCreateInfo vci = {0};
    vci.sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO;
    vci.codeSize = vk->vert3d_size;
    vci.pCode = vk->vert3d_spv;
    VkShaderModule vm;
    if (vkCreateShaderModule(vk->device, &vci, NULL, &vm) != VK_SUCCESS) return -1;

    VkShaderModuleCreateInfo fci = {0};
    fci.sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO;
    fci.codeSize = vk->frag3d_size;
    fci.pCode = vk->frag3d_spv;
    VkShaderModule fm;
    if (vkCreateShaderModule(vk->device, &fci, NULL, &fm) != VK_SUCCESS) {
        vkDestroyShaderModule(vk->device, vm, NULL);
        return -1;
    }

    VkPipelineShaderStageCreateInfo st[2] = {0};
    st[0].sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO;
    st[0].stage = VK_SHADER_STAGE_VERTEX_BIT;
    st[0].module = vm;
    st[0].pName = "main";
    st[1].sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO;
    st[1].stage = VK_SHADER_STAGE_FRAGMENT_BIT;
    st[1].module = fm;
    st[1].pName = "main";

    VkVertexInputBindingDescription b = {0};
    b.binding = 0;
    b.stride = sizeof(float) * HW_VK_MESH_FLOATS;
    b.inputRate = VK_VERTEX_INPUT_RATE_VERTEX;

    VkVertexInputAttributeDescription at[4] = {0};
    at[0].location = 0; at[0].binding = 0;               /* posição */
    at[0].format = VK_FORMAT_R32G32B32_SFLOAT;
    at[0].offset = 0;
    at[1].location = 1; at[1].binding = 0;               /* normal */
    at[1].format = VK_FORMAT_R32G32B32_SFLOAT;
    at[1].offset = sizeof(float) * 3;
    at[2].location = 2; at[2].binding = 0;               /* uv0 */
    at[2].format = VK_FORMAT_R32G32_SFLOAT;
    at[2].offset = sizeof(float) * 6;
    at[3].location = 3; at[3].binding = 0;               /* cor */
    at[3].format = VK_FORMAT_R32G32B32A32_SFLOAT;
    at[3].offset = sizeof(float) * 8;

    VkPipelineVertexInputStateCreateInfo vin = {0};
    vin.sType = VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO;
    vin.vertexBindingDescriptionCount = 1;
    vin.pVertexBindingDescriptions = &b;
    vin.vertexAttributeDescriptionCount = 4;
    vin.pVertexAttributeDescriptions = at;

    VkPipelineInputAssemblyStateCreateInfo ia = {0};
    ia.sType = VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO;
    ia.topology = VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST;

    VkPipelineViewportStateCreateInfo vp = {0};
    vp.sType = VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO;
    vp.viewportCount = 1;
    vp.scissorCount = 1;

    VkPipelineRasterizationStateCreateInfo rs = {0};
    rs.sType = VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO;
    rs.polygonMode = VK_POLYGON_MODE_FILL;
    rs.cullMode = VK_CULL_MODE_NONE;
    rs.frontFace = VK_FRONT_FACE_CLOCKWISE;
    rs.lineWidth = 1.0f;

    VkPipelineMultisampleStateCreateInfo ms = {0};
    ms.sType = VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO;
    ms.rasterizationSamples = VK_SAMPLE_COUNT_1_BIT;

    VkPipelineDepthStencilStateCreateInfo dss = {0};
    dss.sType = VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO;
    dss.depthTestEnable = VK_TRUE;
    dss.depthWriteEnable = VK_TRUE;
    dss.depthCompareOp = VK_COMPARE_OP_LESS;   /* clear de profundidade = 1.0 */

    VkPipelineColorBlendAttachmentState cba = {0};
    cba.colorWriteMask = 0xF;
    cba.blendEnable = VK_FALSE;                /* 3D opaco */

    VkPipelineColorBlendStateCreateInfo cb = {0};
    cb.sType = VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO;
    cb.attachmentCount = 1;
    cb.pAttachments = &cba;

    VkDynamicState dyn[2] = { VK_DYNAMIC_STATE_VIEWPORT, VK_DYNAMIC_STATE_SCISSOR };
    VkPipelineDynamicStateCreateInfo ds = {0};
    ds.sType = VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO;
    ds.dynamicStateCount = 2;
    ds.pDynamicStates = dyn;

    VkPushConstantRange pcr = {0};
    pcr.stageFlags = VK_SHADER_STAGE_VERTEX_BIT;
    pcr.offset = 0;
    pcr.size = sizeof(float) * 16;

    VkPipelineLayoutCreateInfo plc = {0};
    plc.sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO;
    plc.pushConstantRangeCount = 1;
    plc.pPushConstantRanges = &pcr;
    if (vkCreatePipelineLayout(vk->device, &plc, NULL, &vk->pipeline_layout_3d) != VK_SUCCESS) {
        vkDestroyShaderModule(vk->device, vm, NULL);
        vkDestroyShaderModule(vk->device, fm, NULL);
        vk->pipeline_layout_3d = VK_NULL_HANDLE;
        return -1;
    }

    VkGraphicsPipelineCreateInfo g = {0};
    g.sType = VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO;
    g.stageCount = 2;
    g.pStages = st;
    g.pVertexInputState = &vin;
    g.pInputAssemblyState = &ia;
    g.pViewportState = &vp;
    g.pRasterizationState = &rs;
    g.pMultisampleState = &ms;
    g.pDepthStencilState = &dss;
    g.pColorBlendState = &cb;
    g.pDynamicState = &ds;
    g.layout = vk->pipeline_layout_3d;
    g.renderPass = vk->render_pass;

    VkResult res = vkCreateGraphicsPipelines(vk->device, VK_NULL_HANDLE, 1, &g, NULL, &vk->pipeline_3d);
    vkDestroyShaderModule(vk->device, vm, NULL);
    vkDestroyShaderModule(vk->device, fm, NULL);
    if (res != VK_SUCCESS) {
        vkDestroyPipelineLayout(vk->device, vk->pipeline_layout_3d, NULL);
        vk->pipeline_layout_3d = VK_NULL_HANDLE;
        vk->pipeline_3d = VK_NULL_HANDLE;
        return -1;
    }
    return 0;
}

/* Lê um .spv do disco (tamanho múltiplo de 4). Retorna NULL se ausente. */
static uint32_t *hw_vk_read_spv_(const char *path, size_t *out_size) {
    if (!path || !out_size) return NULL;
    FILE *f = fopen(path, "rb");
    if (!f) return NULL;
    if (fseek(f, 0, SEEK_END) != 0) { fclose(f); return NULL; }
    long n = ftell(f);
    if (n <= 0 || (n % 4) != 0 || fseek(f, 0, SEEK_SET) != 0) { fclose(f); return NULL; }
    uint32_t *buf = malloc((size_t)n);
    if (!buf) { fclose(f); return NULL; }
    if (fread(buf, 1, (size_t)n, f) != (size_t)n) { free(buf); fclose(f); return NULL; }
    fclose(f);
    *out_size = (size_t)n;
    return buf;
}

/* Tenta ligar o 3D. Falha é recuperável: avisa e segue só com a UI 2D.
   Modos sem camadas 3D (2D, 1D, 9L) não carregam shaders nem criam pipeline 3D. */
static void hw_vk_try_enable_3d_(HwContext *ctx, HwVulkanState *vk) {
    extern HwPaths *hw_context_get_paths(HwContext *ctx);
    extern bool hw_is_3d_active(const HwContext *ctx);
    if (!hw_is_3d_active(ctx)) {
        fprintf(stderr, "[vulkan] modo sem 3D — pipeline 3D não criado (UI leve)\n");
        return;
    }
    HwPaths *p = hw_context_get_paths(ctx);
    if (!p || !p->mesh3d_vert_spv || !p->unlit_frag_spv) return;

    if (!vk->vert3d_spv)
        vk->vert3d_spv = hw_vk_read_spv_(p->mesh3d_vert_spv, &vk->vert3d_size);
    if (!vk->frag3d_spv)
        vk->frag3d_spv = hw_vk_read_spv_(p->unlit_frag_spv, &vk->frag3d_size);
    if (!vk->vert3d_spv || !vk->frag3d_spv) {
        fprintf(stderr, "[vulkan] aviso: shaders 3D ausentes (%s / %s) — 3D desligado\n",
                p->mesh3d_vert_spv, p->unlit_frag_spv);
        return;
    }
    if (hw_vk_create_pipeline_3d_(vk) != 0) {
        fprintf(stderr, "[vulkan] aviso: falha ao criar pipeline 3D — 3D desligado\n");
        return;
    }
    fprintf(stderr, "[vulkan] pipeline 3D criado (profundidade %d)\n", (int)vk->depth_format);
}

/* ===================================================================
API Pública — Inicialização
=================================================================== */
int hw_vulkan_init(HwContext *ctx) {
    if (!ctx) return -1;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return -1;

    const char *exts[] = {
        VK_KHR_SURFACE_EXTENSION_NAME,
        VK_KHR_WAYLAND_SURFACE_EXTENSION_NAME
    };

    VkApplicationInfo app = {0};
    app.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO;
    app.pApplicationName = "VulkanFox";
    app.apiVersion = VK_API_VERSION_1_1;

    VkInstanceCreateInfo ici = {0};
    ici.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO;
    ici.pApplicationInfo = &app;
    ici.enabledExtensionCount = 2;
    ici.ppEnabledExtensionNames = exts;

    if (vkCreateInstance(&ici, NULL, &vk->instance) != VK_SUCCESS) {
        fprintf(stderr, "[vulkan] erro ao criar instance\n");
        return -1;
    }

    extern struct wl_display *hw_context_get_wl_display(HwContext *ctx);
    extern struct wl_surface *hw_context_get_wl_surface(HwContext *ctx);
    struct wl_display *display = hw_context_get_wl_display(ctx);
    struct wl_surface *surface = hw_context_get_wl_surface(ctx);

    if (!display || !surface) {
        fprintf(stderr, "[vulkan] erro: display/surface Wayland ausentes\n");
        return -1;
    }

    VkWaylandSurfaceCreateInfoKHR sci = {0};
    sci.sType = VK_STRUCTURE_TYPE_WAYLAND_SURFACE_CREATE_INFO_KHR;
    sci.display = display;
    sci.surface = surface;

    if (vkCreateWaylandSurfaceKHR(vk->instance, &sci, NULL, &vk->surface) != VK_SUCCESS) {
        fprintf(stderr, "[vulkan] erro ao criar surface\n");
        return -1;
    }

    if (hw_vk_pick_physical_(vk) != 0) {
        fprintf(stderr, "[vulkan] erro ao selecionar physical device\n");
        return -1;
    }

    float prio = 1.0f;
    VkDeviceQueueCreateInfo qci = {0};
    qci.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO;
    qci.queueFamilyIndex = vk->queue_family;
    qci.queueCount = 1;
    qci.pQueuePriorities = &prio;

    const char *dev_exts[] = { VK_KHR_SWAPCHAIN_EXTENSION_NAME };
    VkDeviceCreateInfo dci = {0};
    dci.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO;
    dci.queueCreateInfoCount = 1;
    dci.pQueueCreateInfos = &qci;
    dci.enabledExtensionCount = 1;
    dci.ppEnabledExtensionNames = dev_exts;

    if (vkCreateDevice(vk->phys, &dci, NULL, &vk->device) != VK_SUCCESS) {
        fprintf(stderr, "[vulkan] erro ao criar device\n");
        return -1;
    }

    vkGetDeviceQueue(vk->device, vk->queue_family, 0, &vk->queue);

    extern uint32_t hw_context_get_width(HwContext *ctx);
    extern uint32_t hw_context_get_height(HwContext *ctx);
    if (hw_vk_create_swapchain_(vk, hw_context_get_width(ctx), hw_context_get_height(ctx)) != 0) {
        fprintf(stderr, "[vulkan] erro ao criar swapchain\n");
        return -1;
    }

    if (hw_vk_create_render_pass_(vk) != 0) {
        fprintf(stderr, "[vulkan] erro ao criar render pass\n");
        return -1;
    }

    vk->initialized = true;
    fprintf(stderr, "[vulkan] inicializado (%ux%u, %u imagens)\n",
            vk->extent.width, vk->extent.height, vk->image_count);
    return 0;
}

/* ===================================================================
API Pública — Destruição
✅ CORRIGIDO: font destruída ANTES do desc_pool
=================================================================== */
void hw_vulkan_destroy(HwContext *ctx) {
    if (!ctx) return;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return;

    if (vk->device) vkDeviceWaitIdle(vk->device);

    for (int i = 0; i < HW_VK_MAX_FRAMES; i++) {
        if (vk->image_available[i]) vkDestroySemaphore(vk->device, vk->image_available[i], NULL);
        if (vk->render_finished[i]) vkDestroySemaphore(vk->device, vk->render_finished[i], NULL);
        if (vk->in_flight[i])       vkDestroyFence(vk->device, vk->in_flight[i], NULL);
        vk->image_available[i] = VK_NULL_HANDLE;
        vk->render_finished[i] = VK_NULL_HANDLE;
        vk->in_flight[i] = VK_NULL_HANDLE;
    }

    if (vk->vertex_buffer) vkDestroyBuffer(vk->device, vk->vertex_buffer, NULL);
    if (vk->vertex_memory) vkFreeMemory(vk->device, vk->vertex_memory, NULL);
    if (vk->text_buffer)   vkDestroyBuffer(vk->device, vk->text_buffer, NULL);
    if (vk->text_memory)   vkFreeMemory(vk->device, vk->text_memory, NULL);
    vk->vertex_buffer = VK_NULL_HANDLE;
    vk->text_buffer = VK_NULL_HANDLE;

    if (vk->mesh_mapped && vk->mesh_memory) vkUnmapMemory(vk->device, vk->mesh_memory);
    if (vk->mesh_index_mapped && vk->mesh_index_memory) vkUnmapMemory(vk->device, vk->mesh_index_memory);
    if (vk->mesh_buffer)       vkDestroyBuffer(vk->device, vk->mesh_buffer, NULL);
    if (vk->mesh_memory)       vkFreeMemory(vk->device, vk->mesh_memory, NULL);
    if (vk->mesh_index_buffer) vkDestroyBuffer(vk->device, vk->mesh_index_buffer, NULL);
    if (vk->mesh_index_memory) vkFreeMemory(vk->device, vk->mesh_index_memory, NULL);
    vk->mesh_mapped = NULL;
    vk->mesh_index_mapped = NULL;
    vk->mesh_buffer = VK_NULL_HANDLE;
    vk->mesh_memory = VK_NULL_HANDLE;
    vk->mesh_index_buffer = VK_NULL_HANDLE;
    vk->mesh_index_memory = VK_NULL_HANDLE;

    if (vk->cmd_pool) vkDestroyCommandPool(vk->device, vk->cmd_pool, NULL);
    vk->cmd_pool = VK_NULL_HANDLE;
    free(vk->cmd_buffers);
    vk->cmd_buffers = NULL;

    if (vk->framebuffers) {
        for (uint32_t i = 0; i < vk->image_count; i++) {
            if (vk->framebuffers[i]) vkDestroyFramebuffer(vk->device, vk->framebuffers[i], NULL);
        }
        free(vk->framebuffers);
        vk->framebuffers = NULL;
    }

    hw_vk_destroy_depth_(vk);

    if (vk->pipeline_3d)          vkDestroyPipeline(vk->device, vk->pipeline_3d, NULL);
    if (vk->pipeline_layout_3d)   vkDestroyPipelineLayout(vk->device, vk->pipeline_layout_3d, NULL);
    vk->pipeline_3d = VK_NULL_HANDLE;
    vk->pipeline_layout_3d = VK_NULL_HANDLE;
    free(vk->vert3d_spv); vk->vert3d_spv = NULL; vk->vert3d_size = 0;
    free(vk->frag3d_spv); vk->frag3d_spv = NULL; vk->frag3d_size = 0;

    if (vk->pipeline_text)        vkDestroyPipeline(vk->device, vk->pipeline_text, NULL);
    if (vk->pipeline_layout_text) vkDestroyPipelineLayout(vk->device, vk->pipeline_layout_text, NULL);
    if (vk->pipeline_rect)        vkDestroyPipeline(vk->device, vk->pipeline_rect, NULL);
    if (vk->pipeline_layout_rect) vkDestroyPipelineLayout(vk->device, vk->pipeline_layout_rect, NULL);
    vk->pipeline_text = VK_NULL_HANDLE;
    vk->pipeline_rect = VK_NULL_HANDLE;

    if (vk->render_pass) vkDestroyRenderPass(vk->device, vk->render_pass, NULL);
    vk->render_pass = VK_NULL_HANDLE;

    if (vk->image_views) {
        for (uint32_t i = 0; i < vk->image_count; i++) {
            if (vk->image_views[i]) vkDestroyImageView(vk->device, vk->image_views[i], NULL);
        }
        free(vk->image_views);
        vk->image_views = NULL;
    }
    free(vk->images);
    vk->images = NULL;

    if (vk->swapchain) vkDestroySwapchainKHR(vk->device, vk->swapchain, NULL);
    vk->swapchain = VK_NULL_HANDLE;

    /* ✅ font ANTES do pool (o desc_set pertence ao pool) */
    if (vk->font) {
        hw_font_destroy(vk->font);
        vk->font = NULL;
    }

    if (vk->desc_pool) vkDestroyDescriptorPool(vk->device, vk->desc_pool, NULL);
    vk->desc_pool = VK_NULL_HANDLE;

    if (vk->device)  vkDestroyDevice(vk->device, NULL);
    vk->device = VK_NULL_HANDLE;

    if (vk->surface) vkDestroySurfaceKHR(vk->instance, vk->surface, NULL);
    vk->surface = VK_NULL_HANDLE;

    if (vk->instance) vkDestroyInstance(vk->instance, NULL);
    vk->instance = VK_NULL_HANDLE;

    vk->initialized = false;
}

/* ===================================================================
API Pública — Setup de pipelines
✅ BUG CRÍTICO CORRIGIDO: busca shaders do Parse se vk->vert_spv for NULL
(antes: vk->vert_spv era sempre NULL → janela preta!)
=================================================================== */
int hw_vulkan_create_pipelines(HwContext *ctx) {
    if (!ctx) return -1;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return -1;

    /* ✅ Busca shaders do módulo Parse automaticamente */
    if (!vk->vert_spv || !vk->frag_spv) {
        uint32_t *vert = NULL, *frag = NULL, *textfrag = NULL;
        size_t vert_sz = 0, frag_sz = 0, textfrag_sz = 0;
        hw_parse_get_shaders(ctx, &vert, &vert_sz, &frag, &frag_sz, &textfrag, &textfrag_sz);
        vk->vert_spv = vert;
        vk->vert_size = vert_sz;
        vk->frag_spv = frag;
        vk->frag_size = frag_sz;
        vk->textfrag_spv = textfrag;
        vk->textfrag_size = textfrag_sz;
        fprintf(stderr, "[vulkan] shaders obtidos do Parse (vert=%zu, frag=%zu, text=%zu bytes)\n",
                vert_sz, frag_sz, textfrag_sz);
    }

    if (!vk->vert_spv || !vk->frag_spv) {
        fprintf(stderr, "[vulkan] erro: shaders SPIR-V ausentes (vert=%p frag=%p)\n",
                (void *)vk->vert_spv, (void *)vk->frag_spv);
        return -1;
    }

    if (hw_vk_create_one_pipeline_(vk, vk->vert_spv, vk->vert_size,
                                    vk->frag_spv, vk->frag_size,
                                    VK_NULL_HANDLE,
                                    &vk->pipeline_layout_rect,
                                    &vk->pipeline_rect) != 0) {
        fprintf(stderr, "[vulkan] erro: falha ao criar pipeline de retangulos\n");
        return -1;
    }
    fprintf(stderr, "[vulkan] pipeline de retangulos criado\n");

    if (vk->textfrag_spv && vk->font && vk->font->desc_layout != VK_NULL_HANDLE) {
        if (hw_vk_create_one_pipeline_(vk, vk->vert_spv, vk->vert_size,
                                        vk->textfrag_spv, vk->textfrag_size,
                                        vk->font->desc_layout,
                                        &vk->pipeline_layout_text,
                                        &vk->pipeline_text) != 0) {
            fprintf(stderr, "[vulkan] aviso: falha ao criar pipeline de texto\n");
            vk->pipeline_text = VK_NULL_HANDLE;
        } else {
            fprintf(stderr, "[vulkan] pipeline de texto criado\n");
        }
    } else {
        fprintf(stderr, "[vulkan] aviso: pipeline de texto pulado (textfrag=%p font=%p)\n",
                (void *)vk->textfrag_spv, (void *)vk->font);
    }

    hw_vk_try_enable_3d_(ctx, vk);   /* opcional: nunca derruba a UI 2D */
    return 0;
}

int hw_vulkan_create_framebuffers(HwContext *ctx) {
    if (!ctx) return -1;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return -1;

    if (hw_vk_create_depth_(vk) != 0) return -1;

    vk->framebuffers = calloc(vk->image_count, sizeof(VkFramebuffer));
    if (!vk->framebuffers) return -1;

    for (uint32_t i = 0; i < vk->image_count; i++) {
        VkImageView att[] = { vk->image_views[i], vk->depth_view };
        VkFramebufferCreateInfo f = {0};
        f.sType = VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO;
        f.renderPass = vk->render_pass;
        f.attachmentCount = 2;
        f.pAttachments = att;
        f.width = vk->extent.width;
        f.height = vk->extent.height;
        f.layers = 1;
        if (vkCreateFramebuffer(vk->device, &f, NULL, &vk->framebuffers[i]) != VK_SUCCESS) {
            return -1;
        }
    }
    return 0;
}

int hw_vulkan_create_commands(HwContext *ctx) {
    if (!ctx) return -1;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return -1;

    VkCommandPoolCreateInfo p = {0};
    p.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO;
    p.queueFamilyIndex = vk->queue_family;
    p.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;

    if (vkCreateCommandPool(vk->device, &p, NULL, &vk->cmd_pool) != VK_SUCCESS) {
        return -1;
    }

    vk->cmd_buffers = calloc(vk->image_count, sizeof(VkCommandBuffer));
    if (!vk->cmd_buffers) return -1;

    VkCommandBufferAllocateInfo a = {0};
    a.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO;
    a.commandPool = vk->cmd_pool;
    a.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
    a.commandBufferCount = vk->image_count;

    return vkAllocateCommandBuffers(vk->device, &a, vk->cmd_buffers) == VK_SUCCESS ? 0 : -1;
}

int hw_vulkan_create_sync(HwContext *ctx) {
    if (!ctx) return -1;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return -1;

    VkSemaphoreCreateInfo s = {0};
    s.sType = VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO;

    VkFenceCreateInfo f = {0};
    f.sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO;
    f.flags = VK_FENCE_CREATE_SIGNALED_BIT;

    for (int i = 0; i < HW_VK_MAX_FRAMES; i++) {
        if (vkCreateSemaphore(vk->device, &s, NULL, &vk->image_available[i]) != VK_SUCCESS) return -1;
        if (vkCreateSemaphore(vk->device, &s, NULL, &vk->render_finished[i]) != VK_SUCCESS) return -1;
        if (vkCreateFence(vk->device, &f, NULL, &vk->in_flight[i]) != VK_SUCCESS) return -1;
    }
    return 0;
}

int hw_vulkan_create_vertex_buffers(HwContext *ctx) {
    if (!ctx) return -1;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return -1;

    /* Até 108 vértices por elemento para cantos arredondados suaves. */
    vk->max_vertices = HW_MAX_ELEMENTS * 108;
    if (hw_vk_create_buffer_(vk, sizeof(float) * 8 * vk->max_vertices,
                              &vk->vertex_buffer, &vk->vertex_memory) != 0) {
        return -1;
    }

    vk->text_max_vertices = 4096 * 8;
    if (hw_vk_create_buffer_(vk, sizeof(float) * 8 * vk->text_max_vertices,
                              &vk->text_buffer, &vk->text_memory) != 0) {
        return -1;
    }

    /* Malhas 3D: uma região por quadro em voo (vértices + índices).
       Só nos modos com 3D: nos outros isso poupa ~64 MB de memória visível ao host.
       Falha é recuperável: avisa e deixa só a UI 2D. */
    {
        extern bool hw_is_3d_active(const HwContext *ctx);
        if (!hw_is_3d_active(ctx)) return 0;
    }
    VkDeviceSize vbytes = (VkDeviceSize)sizeof(float) * HW_VK_MESH_FLOATS *
                          HW_VK_MESH_MAX_VERTICES * HW_VK_MAX_FRAMES;
    VkDeviceSize ibytes = (VkDeviceSize)sizeof(uint32_t) *
                          HW_VK_MESH_MAX_INDICES * HW_VK_MAX_FRAMES;
    void *vmap = NULL, *imap = NULL;
    bool mesh_ok =
        hw_vk_create_buffer_ex_(vk, vbytes, VK_BUFFER_USAGE_VERTEX_BUFFER_BIT,
                                &vk->mesh_buffer, &vk->mesh_memory) == 0 &&
        vkMapMemory(vk->device, vk->mesh_memory, 0, VK_WHOLE_SIZE, 0, &vmap) == VK_SUCCESS &&
        hw_vk_create_buffer_ex_(vk, ibytes, VK_BUFFER_USAGE_INDEX_BUFFER_BIT,
                                &vk->mesh_index_buffer, &vk->mesh_index_memory) == 0 &&
        vkMapMemory(vk->device, vk->mesh_index_memory, 0, VK_WHOLE_SIZE, 0, &imap) == VK_SUCCESS;
    if (mesh_ok) {
        vk->mesh_mapped = (float *)vmap;
        vk->mesh_index_mapped = (uint32_t *)imap;
    } else {
        fprintf(stderr, "[vulkan] aviso: buffers de malhas 3D indisponíveis — 3D desligado\n");
        if (vmap) vkUnmapMemory(vk->device, vk->mesh_memory);
        if (vk->mesh_buffer)        vkDestroyBuffer(vk->device, vk->mesh_buffer, NULL);
        if (vk->mesh_memory)        vkFreeMemory(vk->device, vk->mesh_memory, NULL);
        if (vk->mesh_index_buffer)  vkDestroyBuffer(vk->device, vk->mesh_index_buffer, NULL);
        if (vk->mesh_index_memory)  vkFreeMemory(vk->device, vk->mesh_index_memory, NULL);
        vk->mesh_buffer = VK_NULL_HANDLE;
        vk->mesh_memory = VK_NULL_HANDLE;
        vk->mesh_index_buffer = VK_NULL_HANDLE;
        vk->mesh_index_memory = VK_NULL_HANDLE;
        vk->mesh_mapped = NULL;
        vk->mesh_index_mapped = NULL;
    }
    return 0;
}

/* ===================================================================
API Pública — Descriptor pool
✅ BUG CRÍTICO: esta função nunca era chamada no hw_run()!
Agora é idempotente (pode chamar várias vezes sem problema)
=================================================================== */
int hw_vulkan_create_descriptor_pool(HwContext *ctx) {
    if (!ctx) return -1;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return -1;

    if (vk->desc_pool != VK_NULL_HANDLE) return 0;   /* já criado */

    VkDescriptorPoolSize sz = {0};
    sz.type = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER;
    sz.descriptorCount = 4;   /* folga para múltiplas fontes */

    VkDescriptorPoolCreateInfo pci = {0};
    pci.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO;
    pci.maxSets = 4;
    pci.poolSizeCount = 1;
    pci.pPoolSizes = &sz;
    pci.flags = VK_DESCRIPTOR_POOL_CREATE_FREE_DESCRIPTOR_SET_BIT;

    if (vkCreateDescriptorPool(vk->device, &pci, NULL, &vk->desc_pool) != VK_SUCCESS) {
        fprintf(stderr, "[vulkan] erro ao criar descriptor pool\n");
        return -1;
    }
    fprintf(stderr, "[vulkan] descriptor pool criado\n");
    return 0;
}

/* ===================================================================
API Pública — Renderização
✅ CORRIGIDO: current_frame sempre avança
=================================================================== */
int hw_vulkan_render_frame(HwContext *ctx) {
    if (!ctx) return -1;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk || !vk->initialized) return -1;

    vkWaitForFences(vk->device, 1, &vk->in_flight[vk->current_frame], VK_TRUE, UINT64_MAX);

    uint32_t img = 0;
    VkResult r = vkAcquireNextImageKHR(vk->device, vk->swapchain, UINT64_MAX,
                                        vk->image_available[vk->current_frame],
                                        VK_NULL_HANDLE, &img);
    if (r == VK_ERROR_OUT_OF_DATE_KHR) return 1;
    if (r != VK_SUCCESS && r != VK_SUBOPTIMAL_KHR) return -1;

    vkResetFences(vk->device, 1, &vk->in_flight[vk->current_frame]);

    extern void hw_render_upload_vertices(HwContext *ctx);
    hw_render_upload_vertices(ctx);

    VkCommandBuffer cmd = vk->cmd_buffers[img];
    vkResetCommandBuffer(cmd, 0);

    VkCommandBufferBeginInfo bi = {0};
    bi.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO;
    vkBeginCommandBuffer(cmd, &bi);

    VkClearValue clear[2];
    memset(clear, 0, sizeof(clear));
    clear[0].color = (VkClearColorValue){{0.06f, 0.06f, 0.08f, 1.0f}};
    clear[1].depthStencil.depth = 1.0f;
    clear[1].depthStencil.stencil = 0;

    VkRenderPassBeginInfo rp = {0};
    rp.sType = VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO;
    rp.renderPass = vk->render_pass;
    rp.framebuffer = vk->framebuffers[img];
    rp.renderArea.extent = vk->extent;
    rp.clearValueCount = 2;
    rp.pClearValues = clear;

    vkCmdBeginRenderPass(cmd, &rp, VK_SUBPASS_CONTENTS_INLINE);

    VkViewport vp = { 0, 0, (float)vk->extent.width, (float)vk->extent.height, 0, 1 };
    VkRect2D sc = {{0, 0}, vk->extent};
    vkCmdSetViewport(cmd, 0, 1, &vp);
    vkCmdSetScissor(cmd, 0, 1, &sc);

    /* ── 3D (antes da UI; com teste de profundidade) ── */
    if (vk->mesh_draw_count > 0 && vk->pipeline_3d != VK_NULL_HANDLE &&
        vk->mesh_buffer != VK_NULL_HANDLE && vk->mesh_index_buffer != VK_NULL_HANDLE) {
        vkCmdBindPipeline(cmd, VK_PIPELINE_BIND_POINT_GRAPHICS, vk->pipeline_3d);
        VkDeviceSize voff = (VkDeviceSize)vk->mesh_frame * HW_VK_MESH_MAX_VERTICES *
                            HW_VK_MESH_FLOATS * sizeof(float);
        VkDeviceSize ioff = (VkDeviceSize)vk->mesh_frame * HW_VK_MESH_MAX_INDICES *
                            sizeof(uint32_t);
        vkCmdBindVertexBuffers(cmd, 0, 1, &vk->mesh_buffer, &voff);
        vkCmdBindIndexBuffer(cmd, vk->mesh_index_buffer, ioff, VK_INDEX_TYPE_UINT32);
        for (uint32_t i = 0; i < vk->mesh_draw_count; i++) {
            const HwMeshDraw *d = &vk->mesh_draws[i];
            vkCmdPushConstants(cmd, vk->pipeline_layout_3d, VK_SHADER_STAGE_VERTEX_BIT,
                               0, sizeof(d->mvp), d->mvp);
            vkCmdDrawIndexed(cmd, d->index_count, 1, d->first_index, d->vertex_offset, 0);
        }
    }
    vk->mesh_draw_count = 0;   /* a lista vale por um quadro */

    /* ── Retângulos ── */
    if (vk->vertex_count > 0 && vk->pipeline_rect != VK_NULL_HANDLE) {
        vkCmdBindPipeline(cmd, VK_PIPELINE_BIND_POINT_GRAPHICS, vk->pipeline_rect);
        VkDeviceSize offs[] = {0};
        vkCmdBindVertexBuffers(cmd, 0, 1, &vk->vertex_buffer, offs);
        float push[4] = {(float)vk->extent.width, (float)vk->extent.height, 0.0f, 0.0f};
        vkCmdPushConstants(cmd, vk->pipeline_layout_rect,
                            VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT,
                            0, sizeof(push), push);
        vkCmdDraw(cmd, vk->vertex_count, 1, 0, 0);
    }

    /* ── Texto ── */
    if (vk->text_vertex_count > 0 && vk->pipeline_text != VK_NULL_HANDLE
        && vk->font != NULL && vk->font->desc_set != VK_NULL_HANDLE) {
        vkCmdBindPipeline(cmd, VK_PIPELINE_BIND_POINT_GRAPHICS, vk->pipeline_text);
        VkDescriptorSet ds = vk->font->desc_set;
        vkCmdBindDescriptorSets(cmd, VK_PIPELINE_BIND_POINT_GRAPHICS,
                                 vk->pipeline_layout_text, 0, 1, &ds, 0, NULL);
        VkDeviceSize offs[] = {0};
        vkCmdBindVertexBuffers(cmd, 0, 1, &vk->text_buffer, offs);
        float push[4] = {(float)vk->extent.width, (float)vk->extent.height, 1.0f, 0.0f};
        vkCmdPushConstants(cmd, vk->pipeline_layout_text,
                            VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT,
                            0, sizeof(push), push);
        vkCmdDraw(cmd, vk->text_vertex_count, 1, 0, 0);
    }

    vkCmdEndRenderPass(cmd);
    vkEndCommandBuffer(cmd);

    VkPipelineStageFlags ws = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;
    VkSubmitInfo si = {0};
    si.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO;
    si.waitSemaphoreCount = 1;
    si.pWaitSemaphores = &vk->image_available[vk->current_frame];
    si.pWaitDstStageMask = &ws;
    si.commandBufferCount = 1;
    si.pCommandBuffers = &cmd;
    si.signalSemaphoreCount = 1;
    si.pSignalSemaphores = &vk->render_finished[vk->current_frame];

    if (vkQueueSubmit(vk->queue, 1, &si, vk->in_flight[vk->current_frame]) != VK_SUCCESS) {
        return -1;
    }

    VkPresentInfoKHR pi = {0};
    pi.sType = VK_STRUCTURE_TYPE_PRESENT_INFO_KHR;
    pi.waitSemaphoreCount = 1;
    pi.pWaitSemaphores = &vk->render_finished[vk->current_frame];
    pi.swapchainCount = 1;
    pi.pSwapchains = &vk->swapchain;
    pi.pImageIndices = &img;

    VkResult pr = vkQueuePresentKHR(vk->queue, &pi);

    /* ✅ current_frame SEMPRE avança (antes não avançava no resize) */
    vk->current_frame = (vk->current_frame + 1) % HW_VK_MAX_FRAMES;

    if (pr == VK_ERROR_OUT_OF_DATE_KHR || pr == VK_SUBOPTIMAL_KHR || vk->framebuffer_resized) {
        vk->framebuffer_resized = false;
        return 1;
    }
    return (pr == VK_SUCCESS) ? 0 : -1;
}

/* ===================================================================
API Pública — Query
=================================================================== */
uint32_t hw_vulkan_get_width(const HwContext *ctx) {
    if (!ctx) return 0;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk ? vk->extent.width : 0;
}

uint32_t hw_vulkan_get_height(const HwContext *ctx) {
    if (!ctx) return 0;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk ? vk->extent.height : 0;
}

VkDevice hw_vulkan_get_device(const HwContext *ctx) {
    if (!ctx) return VK_NULL_HANDLE;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk ? vk->device : VK_NULL_HANDLE;
}

VkPhysicalDevice hw_vulkan_get_physical_device(const HwContext *ctx) {
    if (!ctx) return VK_NULL_HANDLE;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk ? vk->phys : VK_NULL_HANDLE;
}

VkQueue hw_vulkan_get_queue(const HwContext *ctx) {
    if (!ctx) return VK_NULL_HANDLE;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk ? vk->queue : VK_NULL_HANDLE;
}

uint32_t hw_vulkan_get_queue_family(const HwContext *ctx) {
    if (!ctx) return 0;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk ? vk->queue_family : 0;
}

VkDescriptorPool hw_vulkan_get_descriptor_pool(const HwContext *ctx) {
    if (!ctx) return VK_NULL_HANDLE;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk ? vk->desc_pool : VK_NULL_HANDLE;
}

/* ===================================================================
API Pública — Upload de vértices
=================================================================== */
void hw_vulkan_get_vertex_buffer_info(HwContext *ctx,
                                      VkBuffer *out_rect_buffer,
                                      VkDeviceMemory *out_rect_memory,
                                      uint32_t *out_rect_max_vertices,
                                      VkBuffer *out_text_buffer,
                                      VkDeviceMemory *out_text_memory,
                                      uint32_t *out_text_max_vertices) {
    if (!ctx) return;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return;

    if (out_rect_buffer) *out_rect_buffer = vk->vertex_buffer;
    if (out_rect_memory) *out_rect_memory = vk->vertex_memory;
    if (out_rect_max_vertices) *out_rect_max_vertices = vk->max_vertices;
    if (out_text_buffer) *out_text_buffer = vk->text_buffer;
    if (out_text_memory) *out_text_memory = vk->text_memory;
    if (out_text_max_vertices) *out_text_max_vertices = vk->text_max_vertices;
}

void hw_vulkan_set_rect_vertex_count(HwContext *ctx, uint32_t count) {
    if (!ctx) return;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (vk) vk->vertex_count = count;
}

void hw_vulkan_set_text_vertex_count(HwContext *ctx, uint32_t count) {
    if (!ctx) return;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (vk) vk->text_vertex_count = count;
}

uint32_t hw_vulkan_get_rect_vertex_count(const HwContext *ctx) {
    if (!ctx) return 0;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk ? vk->vertex_count : 0;
}

uint32_t hw_vulkan_get_text_vertex_count(const HwContext *ctx) {
    if (!ctx) return 0;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk ? vk->text_vertex_count : 0;
}

/* ===================================================================
API Pública — Fonte
=================================================================== */
HwFont *hw_vulkan_get_font(const HwContext *ctx) {
    if (!ctx) return NULL;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk ? vk->font : NULL;
}

void hw_vulkan_set_font(HwContext *ctx, HwFont *font) {
    if (!ctx) return;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (vk) vk->font = font;
}

/* ===================================================================
API Pública — Shaders SPIR-V
=================================================================== */
void hw_vulkan_set_shaders(HwContext *ctx,
                           uint32_t *vert, size_t vert_size,
                           uint32_t *frag, size_t frag_size,
                           uint32_t *textfrag, size_t textfrag_size) {
    if (!ctx) return;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return;

    vk->vert_spv = vert;
    vk->vert_size = vert_size;
    vk->frag_spv = frag;
    vk->frag_size = frag_size;
    vk->textfrag_spv = textfrag;
    vk->textfrag_size = textfrag_size;
}

/* ===================================================================
API Pública — 3D (malhas)
=================================================================== */
void hw_vulkan_mesh_begin_frame(HwContext *ctx) {
    if (!ctx) return;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk) return;
    vk->mesh_frame = vk->current_frame;   /* região deste quadro em voo */
    vk->mesh_cursor = 0;
    vk->mesh_index_cursor = 0;
    vk->mesh_draw_count = 0;
}

bool hw_vulkan_mesh_add(HwContext *ctx,
                        const float *vertices, uint32_t vertex_count,
                        const uint32_t *indices, uint32_t index_count,
                        const float mvp[16]) {
    if (!ctx || !vertices || !indices || !mvp) return false;
    if (vertex_count == 0 || index_count == 0 || (index_count % 3) != 0) return false;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk || !vk->mesh_mapped || !vk->mesh_index_mapped ||
        vk->pipeline_3d == VK_NULL_HANDLE) return false;

    if (vk->mesh_draw_count >= HW_VK_MESH_MAX_DRAWS ||
        vertex_count > HW_VK_MESH_MAX_VERTICES - vk->mesh_cursor ||
        index_count  > HW_VK_MESH_MAX_INDICES  - vk->mesh_index_cursor) {
        if (!vk->mesh_overflow_warned) {
            fprintf(stderr, "[vulkan] aviso: buffer de malhas 3D cheio (descartando)\n");
            vk->mesh_overflow_warned = true;
        }
        return false;
    }

    /* Índice fora do intervalo leria memória alheia na GPU: recusa a malha. */
    for (uint32_t i = 0; i < index_count; i++) {
        if (indices[i] >= vertex_count) {
            fprintf(stderr, "[vulkan] aviso: malha 3D com índice inválido (%u >= %u) — ignorada\n",
                    indices[i], vertex_count);
            return false;
        }
    }

    size_t vbase = ((size_t)vk->mesh_frame * HW_VK_MESH_MAX_VERTICES + vk->mesh_cursor)
                   * HW_VK_MESH_FLOATS;
    size_t ibase = (size_t)vk->mesh_frame * HW_VK_MESH_MAX_INDICES + vk->mesh_index_cursor;
    memcpy(vk->mesh_mapped + vbase, vertices,
           sizeof(float) * HW_VK_MESH_FLOATS * (size_t)vertex_count);
    memcpy(vk->mesh_index_mapped + ibase, indices, sizeof(uint32_t) * (size_t)index_count);

    HwMeshDraw *d = &vk->mesh_draws[vk->mesh_draw_count++];
    d->first_index = vk->mesh_index_cursor;
    d->index_count = index_count;
    d->vertex_offset = (int32_t)vk->mesh_cursor;
    memcpy(d->mvp, mvp, sizeof(d->mvp));
    vk->mesh_cursor += vertex_count;
    vk->mesh_index_cursor += index_count;
    return true;
}

bool hw_vulkan_is_3d_ready(const HwContext *ctx) {
    if (!ctx) return false;
    HwVulkanState *vk = hw_vk_state((HwContext *)ctx);
    return vk && vk->pipeline_3d != VK_NULL_HANDLE &&
           vk->mesh_mapped != NULL && vk->mesh_index_mapped != NULL;
}

/* ===================================================================
API Pública — Swapchain
✅ CORRIGIDO: recria cmd_buffers também (image_count pode mudar)
✅ CORRIGIDO: trata janela minimizada (w=0/h=0) sem crash
=================================================================== */
int hw_vulkan_recreate_swapchain(HwContext *ctx) {
    if (!ctx) return -1;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (!vk || !vk->device) return -1;

    /* Espera GPU terminar (evita crash) */
    vkDeviceWaitIdle(vk->device);

    /* ✅ Libera command buffers e pool (serão recriados) */
    if (vk->cmd_pool) {
        vkDestroyCommandPool(vk->device, vk->cmd_pool, NULL);
        vk->cmd_pool = VK_NULL_HANDLE;
    }
    free(vk->cmd_buffers);
    vk->cmd_buffers = NULL;

    if (vk->framebuffers) {
        for (uint32_t i = 0; i < vk->image_count; i++) {
            if (vk->framebuffers[i]) vkDestroyFramebuffer(vk->device, vk->framebuffers[i], NULL);
        }
        free(vk->framebuffers);
        vk->framebuffers = NULL;
    }

    hw_vk_destroy_depth_(vk);   /* recriada em create_framebuffers com o novo extent */

    if (vk->image_views) {
        for (uint32_t i = 0; i < vk->image_count; i++) {
            if (vk->image_views[i]) vkDestroyImageView(vk->device, vk->image_views[i], NULL);
        }
        free(vk->image_views);
        vk->image_views = NULL;
    }
    free(vk->images);
    vk->images = NULL;
    vk->image_count = 0;

    if (vk->swapchain) {
        vkDestroySwapchainKHR(vk->device, vk->swapchain, NULL);
        vk->swapchain = VK_NULL_HANDLE;
    }

    extern uint32_t hw_context_get_width(HwContext *ctx);
    extern uint32_t hw_context_get_height(HwContext *ctx);
    uint32_t w = hw_context_get_width(ctx);
    uint32_t h = hw_context_get_height(ctx);

    /* ✅ Janela minimizada: aguarda sem crash */
    if (w == 0 || h == 0) {
        fprintf(stderr, "[vulkan] janela minimizada, aguardando...\n");
        return 0;
    }

    if (hw_vk_create_swapchain_(vk, w, h) != 0) return -1;
    if (hw_vulkan_create_framebuffers(ctx) != 0) return -1;
    if (hw_vulkan_create_commands(ctx) != 0) return -1;   /* ✅ recria cmds */

    fprintf(stderr, "[vulkan] swapchain recriada (%ux%u)\n", vk->extent.width, vk->extent.height);
    return 0;
}

void hw_vulkan_wait_idle(HwContext *ctx) {
    if (!ctx) return;
    HwVulkanState *vk = hw_vk_state(ctx);
    if (vk && vk->device) vkDeviceWaitIdle(vk->device);
}
