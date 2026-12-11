//	###################################################################
/*
🐹 Hamster_EntryPoint.c — Ponto de entrada da engine VulkanFox
═══════════════════════════════════════════════════════════════════════
Responsabilidades:
• Criar o contexto da engine (HwContext)
• Carregar artefatos padrão (FrontEnd, BackEnd, shaders, fontes)
• Executar o loop principal (Wayland + Vulkan)
• Liberar recursos ao encerrar

Arquitetura:
WolfStorm.h (DSL) → WolfTranslate.h → FrontEnd_*.txt → Hamster_Window (engine)

Dependências:
• Hamster_Window.h (engine Vulkan/Wayland)
• Hamster_Font.h   (renderização de fontes)
• wayland-client, vulkan, xkbcommon

CORREÇÕES APLICADAS:
✅ Removidos espaços extras no final das strings de printf
✅ Strings "sim " e "não " sem espaços no final
✅ Indentação padronizada
✅ Numeração dos passos unificada ([1/5] a [5/5])
✅ Banner com bordas alinhadas
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#include "Hamster_Window.h"
#include "Hamster_Parse.h"
#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>

/* ===================================================================
Configuração padrão da janela
=================================================================== */
#define VF_DEFAULT_WIDTH   1280
#define VF_DEFAULT_HEIGHT  720

/* ===================================================================
Helpers
=================================================================== */
static void print_banner(void) {
    printf("╔═══════════════════════════════════════════════════════╗\n");
    printf("║                                                       ║\n");
    printf("║   🐺⚡  VulkanFox — Engine Vulkan/Wayland  ⚡🐹       ║\n");
    printf("║                                                       ║\n");
    printf("╠═══════════════════════════════════════════════════════╣\n");
    printf("║  Camadas: 3D=1..150 | 2D=151..200                     ║\n");
    printf("║  Artefatos: VulkanFox/Libraries/                      ║\n");
    printf("║  Pressione ESC para sair                              ║\n");
    printf("║  Tab/Shift+Tab para navegar entre elementos           ║\n");
    printf("║  Enter/Space para ativar elemento focado              ║\n");
    printf("╚═══════════════════════════════════════════════════════╝\n");
    printf("\n");
}

static void print_info(const HwContext *ctx) {
    if (!ctx) return;

    int count = hw_get_element_count(ctx);
    const HwUiState *ui = hw_get_ui_state(ctx);

    printf("[info] elementos carregados: %d\n", count);
    if (ui) {
        printf("[info] dropdown aberto: id=%d\n", ui->dropdown_open_id);
        printf("[info] sidebar  aberto: id=%d\n", ui->sidebar_open_id);
        printf("[info] elemento focado: id=%d\n", ui->focused_id);
        printf("[info] elemento hover : id=%d\n", ui->hovered_id);
        printf("[info] 3D ativo:        %s\n", hw_is_3d_active(ctx) ? "sim" : "não");
        printf("[info] animações ativas: %d\n", hw_get_animation_count(ctx));
    }
}

/* ===================================================================
main
=================================================================== */
int main(int argc, char **argv) {
    (void)argc;
    (void)argv;

    print_banner();

    /* ── 1. Criar contexto ── */
    printf("[1/5] Criando contexto (%dx%d)...\n", VF_DEFAULT_WIDTH, VF_DEFAULT_HEIGHT);
    HwContext *ctx = hw_create(VF_DEFAULT_WIDTH, VF_DEFAULT_HEIGHT);
    if (!ctx) {
        fprintf(stderr, "[erro] falha ao criar contexto da engine\n");
        return EXIT_FAILURE;
    }

    /* ── 2. Carregar artefatos padrão ── */
    printf("[2/5] Carregando artefatos de VulkanFox/Libraries/...\n");
    if (!hw_load_default_artifacts(ctx)) {
        fprintf(stderr, "[aviso] alguns artefatos não foram carregados\n");
        fprintf(stderr, "        (a engine continuará, mas pode faltar conteúdo)\n");
    }

    /* ── 3. Mostrar informações ── */
    printf("[3/5] Informações da engine:\n");
    print_info(ctx);

    /* ── 4. Executar loop principal ── */
    printf("[4/5] Iniciando loop principal (ESC para sair)...\n\n");
    int result = hw_run(ctx);
    if (result != 0) {
        fprintf(stderr, "[erro] loop principal terminou com código %d\n", result);
    } else {
        printf("\n[ok] engine encerrada normalmente\n");
    }

    /* ── 5. Limpar recursos ── */
    printf("[5/5] Liberando recursos...\n");
    hw_destroy(ctx);

    return (result == 0) ? EXIT_SUCCESS : EXIT_FAILURE;
}