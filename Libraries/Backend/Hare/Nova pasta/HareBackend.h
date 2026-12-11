//	###################################################################
/*
🐇 HareBackend.h — objetos e classes do Filebox com GObject/GLib
═══════════════════════════════════════════════════════════════════════
A Tartaruga (Turtle) é a base segura: lista os caminhos e os ENTREGA.
A Lebre (Hare) trabalha em cima: dá ao Filebox classes, objetos e
propriedades com tipo.

    Filebox/Personagens/             ← Category  = CLASSE   (um GType)
        Class.txt                    ←   esquema: propriedades + herança
        Hero/                        ← Subject   = OBJETO   (um GObject)
            Properties.txt           ←   valores (formato do Turtle)
            Models/

FLUXO
    HareBackend *h = hare_new();
    hare_class_declare(h, "Personagens", ".../Filebox/Personagens");  // Turtle entrega
    hare_class_declare(h, "Herois",      ".../Filebox/Herois");
    hare_classes_build(h);                         // lê Class.txt e registra os GTypes
    HareObject *o = hare_object_load(h, "Herois", "Hero", ".../Herois/Hero");
    g_signal_connect(o, "notify::vida", G_CALLBACK(on_vida), NULL);
    hare_object_set_text(o, "vida", "80");         // validado: tipo e faixa
    hare_object_save(o);                           // grava Properties.txt
    g_object_unref(o);
    hare_free(h);

Class.txt  (uma linha por item; células [♜ ... ♜], o formato do DataRabbit)
    @parent | Personagens                                   herda de outra classe
    vida    | int    | 100 | 0 | 999 | Pontos de vida       nome|tipo|padrão|min|max|descrição
    nome    | string | Sem nome
    forca   | double | 1.5 | 0 | 10
    vivo    | bool   | true
Tipos: string, int, double, bool.  Nomes: letra primeiro; letras, dígitos, '-' e '_'.

Properties.txt é o MESMO arquivo que o Turtle lê e grava: [♜ chave ♜][♜ valor ♜].
Chaves que o esquema não conhece são preservadas ("extras") e regravadas.

REGRAS
  • Regra #1: nada aqui chama exit()/abort() nem emite g_warning/g_critical. Erro
    vira código de retorno + linha "[hare] ..." em stderr. Uma classe com defeito
    é pulada; as outras continuam.
  • Um dono por vez: enquanto o Hare cuida de um Subject, o Turtle não deve gravar
    o Properties.txt dele.
  • Um GType não pode ser removido do GLib. Mudar o Class.txt de uma classe já
    construída só tem efeito depois de reiniciar o programa.
  • NÃO é thread-safe: use da thread principal.
  • Precisa de GLib >= 2.66.

COMPILAR   gcc -std=c11 -fPIC -shared -fvisibility=hidden HareBackend.c \
               $(pkg-config --cflags --libs glib-2.0 gobject-2.0) -o HareBackend.bin
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#ifndef HARE_BACKEND_H
#define HARE_BACKEND_H

#include <glib-object.h>

#if !GLIB_CHECK_VERSION(2, 66, 0)
#error "HareBackend precisa de GLib >= 2.66"
#endif

#ifdef __cplusplus
extern "C" {
#endif

#define HARE_API __attribute__((visibility("default")))

/* Versão do contrato binário. Quem carrega o módulo (dlopen) confere antes de usar. */
#define HARE_ABI_VERSION 1
HARE_API unsigned hare_abi_version(void);

/* ---------------------------------------------------------------------
   Códigos de retorno (0 = ok; negativo = erro)
   --------------------------------------------------------------------- */
typedef enum {
    HARE_OK            =  0,
    HARE_ERR_ARG       = -1,   /* argumento nulo/inválido                    */
    HARE_ERR_NOT_FOUND = -2,   /* classe, objeto ou propriedade não existe   */
    HARE_ERR_TYPE      = -3,   /* o texto não é do tipo da propriedade       */
    HARE_ERR_RANGE     = -4,   /* fora do mínimo/máximo da propriedade       */
    HARE_ERR_IO        = -5,   /* erro de leitura/gravação em disco          */
    HARE_ERR_STATE     = -6,   /* usado na hora errada (ex.: classe não construída) */
    HARE_ERR_MEM       = -7
} HareStatus;

HARE_API const char *hare_strerror(int status);

/* ---------------------------------------------------------------------
   HareObject — base de todo objeto do Filebox (um Subject)
   --------------------------------------------------------------------- */
typedef struct _HareObject      HareObject;
typedef struct _HareObjectClass HareObjectClass;

struct _HareObject      { GObject parent_instance; };
struct _HareObjectClass { GObjectClass parent_class; gpointer padding[4]; };

HARE_API GType hare_object_get_type(void);
#define HARE_TYPE_OBJECT     (hare_object_get_type())
#define HARE_OBJECT(o)       (G_TYPE_CHECK_INSTANCE_CAST((o), HARE_TYPE_OBJECT, HareObject))
#define HARE_IS_OBJECT(o)    (G_TYPE_CHECK_INSTANCE_TYPE((o), HARE_TYPE_OBJECT))

/* ---------------------------------------------------------------------
   Contexto e classes (Category)
   --------------------------------------------------------------------- */
typedef struct _HareBackend HareBackend;

HARE_API HareBackend *hare_new(void);
/* Libera o contexto. Os objetos já criados continuam válidos (e devem ser
   liberados por quem os tem, com g_object_unref). Os GTypes ficam no GLib. */
HARE_API void hare_free(HareBackend *h);

/* O Turtle entrega a classe: nome da Category e a pasta dela. 0 = ok;
   1 = já declarada com a mesma pasta (nada muda). */
HARE_API int hare_class_declare(HareBackend *h, const char *name, const char *dir);

/* Lê os Class.txt e registra os GTypes (pais antes dos filhos). Devolve quantas
   classes ficaram prontas (>= 0) ou um erro (< 0). Pode ser chamada de novo
   depois de declarar mais classes: só as novas são construídas. */
HARE_API int hare_classes_build(HareBackend *h);

/* GType da classe, ou G_TYPE_INVALID se não existe / não foi construída / falhou. */
HARE_API GType hare_class_type(HareBackend *h, const char *name);

/* Nome da classe-pai (NULL se não tem). Vale até o próximo hare_free. */
HARE_API const char *hare_class_parent_name(HareBackend *h, const char *name);

/* Descrição legível das propriedades da classe (inclui as herdadas).
   Devolve texto novo: libere com g_free(). NULL se a classe não está pronta. */
HARE_API char *hare_class_describe(HareBackend *h, const char *name);

/* ---------------------------------------------------------------------
   Liberação para quem NÃO liga com GLib (ex.: a engine carregando o módulo
   por dlopen): use estas em vez de g_object_unref / g_free.
   --------------------------------------------------------------------- */
HARE_API void hare_object_free(HareObject *o);   /* solta a referência do objeto */
HARE_API void hare_text_free(char *text);        /* texto devolvido por get_text/describe */

/* ---------------------------------------------------------------------
   Objetos (Subject)
   --------------------------------------------------------------------- */

/* Cria o objeto da classe e lê <dir>/Properties.txt se existir. Valores inválidos
   viram o padrão (com aviso). NULL se a classe não está pronta ou os nomes são
   inválidos. Quem recebe é dono: g_object_unref(). */
HARE_API HareObject *hare_object_load(HareBackend *h, const char *class_name,
                                      const char *object_name, const char *dir);

/* Grava <dir>/Properties.txt de forma atômica (a pasta é criada se faltar).
   Se o arquivo lido tinha linhas inválidas, guarda uma cópia em Properties.txt.bak. */
HARE_API int hare_object_save(HareObject *o);

HARE_API const char *hare_object_name(HareObject *o);
HARE_API const char *hare_object_class_name(HareObject *o);
HARE_API const char *hare_object_dir(HareObject *o);
/* TRUE se algo mudou desde o carregamento ou o último save. */
HARE_API gboolean hare_object_is_dirty(HareObject *o);

/* Valores como TEXTO (é assim que o Filebox os guarda). set valida o tipo e a
   faixa ANTES de tocar no objeto: se falhar, nada muda e nenhum aviso do GLib é
   emitido. get devolve texto novo (g_free) ou NULL. */
HARE_API int   hare_object_set_text(HareObject *o, const char *prop, const char *text);
HARE_API char *hare_object_get_text(HareObject *o, const char *prop);

/* Chaves do Properties.txt que o esquema não conhece (preservadas no save). */
HARE_API int         hare_object_set_extra(HareObject *o, const char *key, const char *value);
HARE_API const char *hare_object_get_extra(HareObject *o, const char *key);

/* Acesso tipado e sinais são o GObject de sempre:
       g_object_set(o, "vida", 50, NULL);   g_object_get(o, "vida", &v, NULL);
       g_signal_connect(o, "notify::vida", G_CALLBACK(cb), NULL);
   (g_object_set com valor fora da faixa faz o GLib avisar e ignorar o valor;
   hare_object_set_text devolve HARE_ERR_RANGE sem aviso.) */

#ifdef __cplusplus
}
#endif

#endif /* HARE_BACKEND_H */
