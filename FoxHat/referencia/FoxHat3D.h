//	###################################################################
/*
🦊 FoxHat3D.h — Interface C para o motor de scripts 3D (Rust)
═══════════════════════════════════════════════════════════════════════
Este header é usado pelo Hamster (C) para chamar o FoxHat3D (Rust).
A implementação está em libfoxhat3d.so (carregada via dlopen).

Arquitetura:
• Hamster (C)    → "corpo" (Vulkan, Wayland, input, render)
• FoxHat3D (Rust)→ "cérebro" (scripts, lógica 3D, enquadramento)
• HareBackend    → "memória" (Sujeitos/Propriedades do Filebox)

Fluxo típico por frame:
  1. hw_wayland_dispatch()           (input Wayland)
  2. foxhat3d_tick(delta_ms)         (scripts Rust: ao_frame, ao_colidir)
  3. foxhat3d_get_camera_matrix()    (matriz View-Projection da câmera)
  4. foxhat3d_get_light_matrix()     (matriz Light-Space do sol)
  5. hw_vulkan_render_frame()        (desenha na tela)

Regras do Plano Tartaruga respeitadas:
• Regra #1: A UI nunca para. Erros viram log + retorno false/0/-1.
• Regra #2: O terminal é apenas para logs (eprintln! no Rust).
• Regra #3: Arquivos .txt leves (scripts FoxHat3D são texto puro).
• Regra #4: 210 camadas (3D=1..150, 2D=151..200).
• Regra #5: wfWindow é backend interno.

USO (no Hamster_Window.c):
  #include "FoxHat3D.h"
  // no hw_run():
  foxhat3d_init();
  while (running) {
      foxhat3d_tick(delta_ms);
      foxhat3d_get_camera_matrix("cam_principal", vp_matrix);
      hw_vulkan_render_frame(ctx);
  }
  foxhat3d_shutdown();
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#ifndef FOXHAT3D_H
#define FOXHAT3D_H

#include "Hamster_Camera.h"   // HwVec3, HwMat4, HwCamera, HwTransform
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ===================================================================
📐 CONSTANTES — Limites do mundo 3D
Evita que um script maluco jogue o boneco para x=999999999 e estoure
o float ou a precisão do depth buffer do Vulkan.
=================================================================== */
#define FOXHAT3D_ABI_VERSION       1U

#define FOXHAT3D_LIMITE_MUNDO_XZ   10000.0f   // ±10km no plano
#define FOXHAT3D_LIMITE_MUNDO_Y    1000.0f    // ±1km em altura
#define FOXHAT3D_ESCALA_MINIMA     0.01f
#define FOXHAT3D_ESCALA_MAXIMA     100.0f
#define FOXHAT3D_PITCH_MAXIMO      1.5533f    // ~89° (igual à câmera do Hamster)
#define FOXHAT3D_MAX_BONECOS       256
#define FOXHAT3D_MAX_CAMARAS       16
#define FOXHAT3D_MAX_SOLS          8
#define FOXHAT3D_MAX_SCRIPTS       32

/* ===================================================================
🔢 CÓDIGOS DE RETORNO (espelho do HareBackend)
=================================================================== */
typedef enum {
    FOXHAT3D_OK             =  0,
    FOXHAT3D_ERR_ARG        = -1,   // argumento nulo/inválido
    FOXHAT3D_ERR_NOT_FOUND  = -2,   // câmera/modelo/sol não existe
    FOXHAT3D_ERR_SCRIPT     = -3,   // erro de sintaxe no script
    FOXHAT3D_ERR_RANGE      = -4,   // valor fora do limite do mundo
    FOXHAT3D_ERR_STATE      = -5,   // motor não inicializado
    FOXHAT3D_ERR_IO         = -6    // erro de leitura de arquivo
} FoxHat3DStatus;

/* ===================================================================
🎯 CALLBACKS — O FoxHat3D notifica o Hamster de eventos 3D
O Hamster registra estes callbacks via foxhat3d_set_callbacks().
=================================================================== */

/* Chamado quando um boneco 3D é clicado (hit-test 3D positivo). */
typedef void (*FoxHat3D_OnBonecoClick)(const char *boneco_id, float x, float y);

/* Chamado quando um boneco colide com outro (ao_colidir no script). */
typedef void (*FoxHat3D_OnColisao)(const char *boneco_a, const char *boneco_b);

/* Chamado quando um boneco chega no destino de uma interpolação. */
typedef void (*FoxHat3D_OnChegouDestino)(const char *boneco_id);

typedef struct {
    FoxHat3D_OnBonecoClick     on_boneco_click;
    FoxHat3D_OnColisao         on_colisao;
    FoxHat3D_OnChegouDestino   on_chegou_destino;
} FoxHat3DCallbacks;

/* ===================================================================
🔄 CICLO DE VIDA
=================================================================== */

/* Inicializa o motor FoxHat3D.
   Chamado pelo Hamster no hw_create().
   Cria câmeras padrão (cam_principal, sol_padrao).
   Retorna true em sucesso. */
bool foxhat3d_init(void);

/* Libera recursos do motor FoxHat3D.
   Chamado pelo Hamster no hw_destroy(). */
void foxhat3d_shutdown(void);

/* Chamado a cada frame pelo Hamster (hw_run).
   Processa scripts ao_frame, atualiza animações,
   calcula matrizes de câmera/luz.
   delta_ms = tempo desde o último frame em milissegundos. */
void foxhat3d_tick(float delta_ms);

/* Registra os callbacks de eventos 3D.
   O Hamster chama isso após foxhat3d_init(). */
void foxhat3d_set_callbacks(const FoxHat3DCallbacks *callbacks);

/* ===================================================================
📜 SCRIPTS
=================================================================== */

/* Carrega um script FoxHat3D do disco.
   O arquivo é texto puro com comandos como:
     ao_carregar "mesa.gltf" { enquadrar_camara("cam_principal", alvo="mesa", margem=1.2) }
     ao_frame { rotacionar_camara("cam_principal", 0.01, 0.0, 0.0) }
   Retorna true se carregou com sucesso.
   Erros de sintaxe são logados no stderr (Regra #2) mas não crasham. */
bool foxhat3d_load_script(const char *path);

/* Descarrega um script previamente carregado. */
bool foxhat3d_unload_script(const char *path);

/* Recarrega todos os scripts (útil para hot-reload em dev). */
void foxhat3d_reload_scripts(void);

/* ===================================================================
🗿 MODELOS 3D
=================================================================== */

/* Registra um modelo 3D (bounding box).
   Chamado pelo Hamster após carregar um glTF via hw_gltf_load_element().
   bmin/bmax = caixa delimitadora do modelo no espaço local.
   Retorna true em sucesso. */
bool foxhat3d_register_model(
    const char *name,
    float bmin_x, float bmin_y, float bmin_z,
    float bmax_x, float bmax_y, float bmax_z
);

/* Desregistra um modelo (quando o glTF é liberado). */
void foxhat3d_unregister_model(const char *name);

/* Obtém a bounding box de um modelo registrado.
   Retorna true se o modelo existe, false caso contrário. */
bool foxhat3d_get_model_bounds(
    const char *name,
    float *out_bmin_x, float *out_bmin_y, float *out_bmin_z,
    float *out_bmax_x, float *out_bmax_y, float *out_bmax_z
);

/* ===================================================================
🎥 CÂMERAS (matrizes para o Vulkan)
=================================================================== */

/* Obtém a matriz View-Projection de uma câmera.
   Chamado pelo Hamster antes de renderizar.
   out_matrix = array de 16 floats (column-major, igual a HwMat4).
   Retorna true se a câmera existe, false caso contrário. */
bool foxhat3d_get_camera_matrix(const char *name, float out_matrix[16]);

/* Obtém a matriz View-Projection completa (já com aspect ratio aplicado). */
bool foxhat3d_get_camera_view_proj(const char *name, HwMat4 *out_vp);

/* Obtém os parâmetros da câmera (alvo, distância, yaw, pitch, etc.). */
bool foxhat3d_get_camera_params(const char *name, HwCamera *out_camera);

/* Define os parâmetros da câmera (útil para scripts moverem a câmera). */
bool foxhat3d_set_camera_params(const char *name, const HwCamera *camera);

/* ===================================================================
☀️ LUZES / SOL (matrizes para shadow mapping)
=================================================================== */

/* Obtém a matriz Light-Space (para shadow mapping).
   Chamado pelo Hamster antes de renderizar sombras.
   O "sol" é tratado como uma câmera secundária ortográfica.
   Retorna true se o sol existe, false caso contrário. */
bool foxhat3d_get_light_matrix(const char *name, float out_matrix[16]);

/* Define a direção do sol (vetor normalizado do objeto PARA o sol). */
bool foxhat3d_set_sun_direction(const char *name, float x, float y, float z);

/* Define a cor e intensidade do sol. */
bool foxhat3d_set_sun_color(const char *name, float r, float g, float b, float intensity);

/* ===================================================================
🎯 HIT-TEST 3D (raycast)
=================================================================== */

/* Hit-test 3D (raycast).
   Chamado pelo Hamster quando o clique não acertou a UI 2D
   (hw_render_hit_test retornou -1).
   mouse_x/mouse_y = coordenadas do mouse em pixels (0,0 = topo-esquerda).
   camera_name = câmera usada para o raycast (ex: "cam_principal").
   Retorna o nome do boneco 3D atingido, ou NULL se nenhum.
   O ponteiro retornado é válido até a próxima chamada. */
const char *foxhat3d_hit_test_3d(float mouse_x, float mouse_y, const char *camera_name);

/* ===================================================================
📐 ASPECT RATIO
=================================================================== */

/* Obtém o aspect ratio atual (largura / altura). */
float foxhat3d_get_aspect(void);

/* Atualiza o aspect ratio (chamado quando a janela redimensiona). */
void foxhat3d_set_aspect(float aspect);

/* ===================================================================
🦴 MOVIMENTAÇÃO DE BONECOS (integrado com HareBackend)
As propriedades de movimento são guardadas no HareBackend (Sujeitos).
O FoxHat3D apenas calcula a matriz de transformação e valida limites.
=================================================================== */

/* Move um boneco para uma posição absoluta.
   Valida limites do mundo (FOXHAT3D_LIMITE_MUNDO_XZ/Y).
   Se ultrapassar, clampa e loga no stderr (Regra #1).
   Retorna FOXHAT3D_OK em sucesso. */
FoxHat3DStatus foxhat3d_mover_para(
    const char *boneco_id,
    float x, float y, float z
);

/* Move um boneco relativamente à posição atual. */
FoxHat3DStatus foxhat3d_mover_por(
    const char *boneco_id,
    float dx, float dy, float dz
);

/* Rotaciona um boneco (ângulos em radianos: pitch, yaw, roll). */
FoxHat3DStatus foxhat3d_rotacionar_para(
    const char *boneco_id,
    float pitch, float yaw, float roll
);

/* Escala um boneco (limites: FOXHAT3D_ESCALA_MINIMA..MAXIMA). */
FoxHat3DStatus foxhat3d_escalar_para(
    const char *boneco_id,
    float sx, float sy, float sz
);

/* Move suavemente até o destino em N segundos (interpolação). */
FoxHat3DStatus foxhat3d_interpolar_para(
    const char *boneco_id,
    float x, float y, float z,
    float segundos
);

/* Obtém a matriz de transformação do boneco (T * Ry * Rx * Rz * S).
   out_matrix = array de 16 floats (column-major).
   Retorna true se o boneco existe. */
bool foxhat3d_get_boneco_matrix(const char *boneco_id, float out_matrix[16]);

/* Obtém a posição atual do boneco. */
bool foxhat3d_get_boneco_posicao(const char *boneco_id, HwVec3 *out_pos);

/* ===================================================================
🎬 ENQUADRAMENTO AUTOMÁTICO
Calcula a distância e os planos de corte para caber o modelo na tela.
Espelho de hw_p3d_frame_bounds do Hamster_Presets3D.h.
=================================================================== */

/* Enquadra a câmera no modelo especificado.
   margem >= 1.0 dá folga ao redor do modelo.
   Ajusta automaticamente znear/zfar para o Vulkan (Z em [0,1]). */
FoxHat3DStatus foxhat3d_enquadrar_modelo(
    const char *camera_name,
    const char *modelo_name,
    float margem
);

/* ===================================================================
🔍 CONSULTAS
=================================================================== */

/* Retorna true se o motor foi inicializado. */
bool foxhat3d_is_initialized(void);

/* Retorna a versão da ABI (deve bater com FOXHAT3D_ABI_VERSION). */
unsigned foxhat3d_abi_version(void);

/* Retorna uma string legível do código de erro. */
const char *foxhat3d_strerror(FoxHat3DStatus status);

/* Retorna o número de bonecos registrados. */
int foxhat3d_get_boneco_count(void);

/* Retorna o número de scripts carregados. */
int foxhat3d_get_script_count(void);

#ifdef __cplusplus
}
#endif

#endif /* FOXHAT3D_H */