/* HareTest.c — testa o HareBackend de ponta a ponta.
   Qualquer g_warning/g_critical do GLib ABORTA este teste: o Hare não pode gerar nenhum. */

#include "HareBackend.h"

#include <glib/gstdio.h>
#include <stdio.h>
#include <string.h>

static int n_pass, n_fail;
#define CHECK(cond, ...) do { if (cond) n_pass++; else { n_fail++; printf("  ✗ FALHOU (linha %d): ", __LINE__); printf(__VA_ARGS__); printf("\n"); } } while (0)

#define C(x) "[\xE2\x99\x9C " x " \xE2\x99\x9C]"      /* uma célula do formato do DataRabbit */

static char *slurp(const char *path) {
    gchar *d = NULL;
    if (!g_file_get_contents(path, &d, NULL, NULL)) return g_strdup("(nao leu)");
    return d;
}
static void wfile(const char *path, const char *text) {
    char *dir = g_path_get_dirname(path);
    g_mkdir_with_parents(dir, 0755);
    g_free(dir);
    if (!g_file_set_contents(path, text, -1, NULL)) printf("  (aviso do teste: não gravei %s)\n", path);
}
static void on_notify(GObject *o, GParamSpec *ps, gpointer data) { (void)o; (void)ps; (*(int *)data)++; }

int main(void) {
    GError *err = NULL;
    char *root = g_dir_make_tmp("hare_XXXXXX", &err);
    char *fb, *p;
    HareBackend *h;

    setvbuf(stdout, NULL, _IONBF, 0);
    g_log_set_always_fatal((GLogLevelFlags)(G_LOG_FATAL_MASK | G_LOG_LEVEL_WARNING | G_LOG_LEVEL_CRITICAL));
    if (root == NULL) { printf("sem pasta temporária\n"); return 99; }
    fb = g_build_filename(root, "Filebox", NULL);

    /* ---------- o Filebox no disco (como o Turtle deixaria) ---------- */
    p = g_build_filename(fb, "Personagens", "Class.txt", NULL);
    wfile(p, C("vida") C("int") C("100") C("0") C("999") C("Pontos de vida") "\n"
             C("nome_exibicao") C("string") C("Sem nome") "\n"
             C("forca") C("double") C("1.5") C("0") C("10") "\n"
             C("vivo") C("bool") C("true") "\n");
    g_free(p);
    p = g_build_filename(fb, "Herois", "Class.txt", NULL);
    wfile(p, C("@parent") C("Personagens") "\n" C("poder") C("string") C("nenhum") "\n" C("nivel") C("int") C("1") C("1") C("99") "\n");
    g_free(p);
    p = g_build_filename(fb, "Magos", "Class.txt", NULL);
    wfile(p, C("@parent") C("Herois") "\n" C("mana") C("int") C("10") C("0") C("500") "\n");
    g_free(p);
    p = g_build_filename(fb, "Orfa", "Class.txt", NULL);        wfile(p, C("@parent") C("NaoExiste") "\n"); g_free(p);
    p = g_build_filename(fb, "CicloA", "Class.txt", NULL);      wfile(p, C("@parent") C("CicloB") "\n");   g_free(p);
    p = g_build_filename(fb, "CicloB", "Class.txt", NULL);      wfile(p, C("@parent") C("CicloA") "\n");   g_free(p);
    g_mkdir_with_parents((p = g_build_filename(fb, "Vazia", NULL)), 0755); g_free(p);     /* sem Class.txt */
    p = g_build_filename(fb, "Ruins", "Class.txt", NULL);
    wfile(p, C("ok1") C("int") C("5") C("0") C("10") "\n"
             C("tipo_torto") C("matriz") C("x") "\n"                    /* tipo desconhecido        */
             C("padrao_ruim") C("int") C("abc") "\n"                    /* padrão não é inteiro     */
             C("faixa_invertida") C("int") C("5") C("10") C("1") "\n"   /* min > max                */
             C("1nome_ruim") C("int") C("1") "\n"                       /* nome inválido no GLib    */
             C("padrao_fora") C("int") C("50") C("0") C("10") "\n"      /* padrão fora da faixa     */
             C("ok1") C("int") C("9") "\n"                              /* repetida                 */
             C("sem_tipo") "\n"                                         /* só 1 célula              */
             "isto nao e uma linha valida\n"
             C("# comentario") C("x") "\n"
             C("ok2") C("string") C("dois") "\n");
    g_free(p);

    printf("== 1) declarar classes (o Turtle entrega nome e pasta) ==\n");
    h = hare_new();
    {
        const char *names[] = { "Personagens", "Herois", "Magos", "Orfa", "CicloA", "CicloB", "Vazia", "Ruins" };
        guint i;
        for (i = 0; i < G_N_ELEMENTS(names); i++) {
            char *d = g_build_filename(fb, names[i], NULL);
            CHECK(hare_class_declare(h, names[i], d) == HARE_OK, "declare %s", names[i]);
            g_free(d);
        }
        p = g_build_filename(fb, "Personagens", NULL);
        CHECK(hare_class_declare(h, "Personagens", p) == 1, "declarar de novo (mesma pasta) deve devolver 1");
        CHECK(hare_class_declare(h, "Personagens", fb) == HARE_ERR_STATE, "mesma classe, outra pasta: STATE");
        g_free(p);
        CHECK(hare_class_declare(h, "../fora", fb) == HARE_ERR_ARG, "nome com ..");
        CHECK(hare_class_declare(h, "a/b", fb) == HARE_ERR_ARG, "nome com barra");
        CHECK(hare_class_declare(h, "NaoTemPasta", "/nao/existe/mesmo") == HARE_ERR_NOT_FOUND, "pasta inexistente");
        CHECK(hare_class_declare(NULL, "x", fb) == HARE_ERR_ARG, "contexto nulo");
    }

    printf("== 2) construir (herança, ciclo, pai inexistente, esquema defeituoso) ==\n");
    {
        int ok = hare_classes_build(h);
        CHECK(ok == 5, "esperava 5 classes prontas (Personagens, Herois, Magos, Vazia, Ruins), vieram %d", ok);
        CHECK(hare_class_type(h, "Personagens") != G_TYPE_INVALID, "Personagens pronta");
        CHECK(hare_class_type(h, "Orfa") == G_TYPE_INVALID, "Orfa (pai inexistente) deve falhar");
        CHECK(hare_class_type(h, "CicloA") == G_TYPE_INVALID && hare_class_type(h, "CicloB") == G_TYPE_INVALID, "ciclo deve falhar nas duas");
        CHECK(hare_class_type(h, "NaoDeclarada") == G_TYPE_INVALID, "classe não declarada");
        CHECK(hare_classes_build(h) == 5, "construir de novo é idempotente");
        CHECK(g_type_is_a(hare_class_type(h, "Herois"), hare_class_type(h, "Personagens")), "Herois herda de Personagens");
        CHECK(g_type_is_a(hare_class_type(h, "Magos"), hare_class_type(h, "Personagens")), "Magos herda (3 níveis)");
        CHECK(!g_type_is_a(hare_class_type(h, "Personagens"), hare_class_type(h, "Herois")), "pai não é filho");
        CHECK(g_type_is_a(hare_class_type(h, "Vazia"), HARE_TYPE_OBJECT), "toda classe é um HareObject");
        CHECK(g_strcmp0(hare_class_parent_name(h, "Magos"), "Herois") == 0, "parent_name");
        CHECK(hare_class_parent_name(h, "Personagens") == NULL, "sem pai");
    }

    printf("== 3) introspecção ==\n");
    {
        char *d = hare_class_describe(h, "Magos");
        char *r = hare_class_describe(h, "Ruins");
        guint n = 0;
        GObjectClass *oc = (GObjectClass *)g_type_class_ref(hare_class_type(h, "Magos"));
        GParamSpec **ps = g_object_class_list_properties(oc, &n);
        CHECK(d != NULL, "describe Magos");
        if (d) {
            const char *a = strstr(d, "Personagens.vida"), *b = strstr(d, "Herois.poder"), *c = strstr(d, "Magos.mana");
            CHECK(a && b && c, "describe deve listar propriedades herdadas e próprias");
            CHECK(a && b && c && a < b && b < c, "ordem: pai primeiro, depois filho, depois neto");
            CHECK(strstr(d, "faixa=0..999") != NULL, "faixa da vida");
            CHECK(strstr(d, "Pontos de vida") != NULL, "descrição");
            CHECK(strstr(d, "nome_exibicao") != NULL, "mantém o nome com '_' como escrito");
        }
        CHECK(n == 7U, "Magos deve ter 7 propriedades (4+2+1), tem %u", n);
        CHECK(r != NULL && strstr(r, "ok1") && strstr(r, "ok2"), "Ruins mantém as linhas boas");
        CHECK(r != NULL && !strstr(r, "tipo_torto") && !strstr(r, "padrao_ruim") && !strstr(r, "faixa_invertida") &&
              !strstr(r, "1nome_ruim") && !strstr(r, "padrao_fora") && !strstr(r, "sem_tipo"), "Ruins descarta as linhas ruins");
        CHECK(r != NULL && strstr(r, "padrão=5") != NULL, "ok1 repetida: vale a primeira (padrão 5)");
        CHECK(hare_class_describe(h, "Orfa") == NULL, "describe de classe que falhou = NULL");
        g_free(ps); g_type_class_unref(oc); g_free(d); g_free(r);
    }

    printf("== 4) objeto com valores padrão, GObject nativo e notificação ==\n");
    {
        char *hdir = g_build_filename(fb, "Herois", "Hero", NULL);
        HareObject *o = hare_object_load(h, "Herois", "Hero", hdir);
        int notifs = 0, v = 0;
        gboolean vivo = FALSE;
        double f = 0;
        char *s = NULL, *t;
        CHECK(o != NULL, "load Hero");
        if (o) {
            t = hare_object_get_text(o, "vida");           CHECK(g_strcmp0(t, "100") == 0, "vida padrão"); g_free(t);
            t = hare_object_get_text(o, "nome_exibicao");  CHECK(g_strcmp0(t, "Sem nome") == 0, "nome padrão"); g_free(t);
            t = hare_object_get_text(o, "forca");          CHECK(g_strcmp0(t, "1.5") == 0, "forca padrão"); g_free(t);
            t = hare_object_get_text(o, "vivo");           CHECK(g_strcmp0(t, "true") == 0, "vivo padrão"); g_free(t);
            t = hare_object_get_text(o, "poder");          CHECK(g_strcmp0(t, "nenhum") == 0, "poder padrão (classe filha)"); g_free(t);
            t = hare_object_get_text(o, "nivel");          CHECK(g_strcmp0(t, "1") == 0, "nivel padrão"); g_free(t);
            CHECK(!hare_object_is_dirty(o), "recém-carregado não está sujo");
            CHECK(g_strcmp0(hare_object_name(o), "Hero") == 0 && g_strcmp0(hare_object_class_name(o), "Herois") == 0, "nome/classe");

            g_object_get(o, "vida", &v, "vivo", &vivo, "forca", &f, "poder", &s, NULL);
            CHECK(v == 100 && vivo && f == 1.5 && g_strcmp0(s, "nenhum") == 0, "g_object_get tipado");
            g_free(s);

            g_signal_connect(o, "notify::vida", G_CALLBACK(on_notify), &notifs);
            CHECK(hare_object_set_text(o, "vida", "50") == HARE_OK, "set vida 50");
            CHECK(notifs == 1, "1 notificação ao mudar (vieram %d)", notifs);
            CHECK(hare_object_is_dirty(o), "mudou: sujo");
            CHECK(hare_object_set_text(o, "vida", "50") == HARE_OK, "set igual");
            g_object_set(o, "vida", 50, NULL);
            CHECK(notifs == 1, "mesmo valor não notifica (vieram %d)", notifs);
            g_object_set(o, "vida", 60, NULL);
            CHECK(notifs == 2, "g_object_set nativo também notifica");
            hare_object_set_text(o, "vida", "50");
            CHECK(notifs == 3, "volta para 50 notifica");

            /* tudo o que segue deve ser RECUSADO sem mudar nada e sem aviso do GLib */
            CHECK(hare_object_set_text(o, "vida", "abc") == HARE_ERR_TYPE, "texto em int");
            CHECK(hare_object_set_text(o, "vida", "") == HARE_ERR_TYPE, "vazio em int");
            CHECK(hare_object_set_text(o, "vida", "5.5") == HARE_ERR_TYPE, "decimal em int");
            CHECK(hare_object_set_text(o, "vida", "5000") == HARE_ERR_RANGE, "acima do máximo");
            CHECK(hare_object_set_text(o, "vida", "-1") == HARE_ERR_RANGE, "abaixo do mínimo");
            CHECK(hare_object_set_text(o, "vida", "99999999999") == HARE_ERR_RANGE, "maior que int de 32 bits");
            CHECK(hare_object_set_text(o, "vivo", "talvez") == HARE_ERR_TYPE, "bool inválido");
            CHECK(hare_object_set_text(o, "forca", "nan") == HARE_ERR_TYPE, "nan");
            CHECK(hare_object_set_text(o, "forca", "inf") == HARE_ERR_TYPE, "inf");
            CHECK(hare_object_set_text(o, "forca", "1e999") == HARE_ERR_TYPE, "estouro de double");
            CHECK(hare_object_set_text(o, "forca", "11") == HARE_ERR_RANGE, "forca acima de 10");
            CHECK(hare_object_set_text(o, "nivel", "100") == HARE_ERR_RANGE, "nivel acima de 99 (campo do filho)");
            CHECK(hare_object_set_text(o, "nao_existe", "1") == HARE_ERR_NOT_FOUND, "propriedade desconhecida");
            CHECK(hare_object_set_text(o, NULL, "1") == HARE_ERR_ARG && hare_object_set_text(NULL, "vida", "1") == HARE_ERR_ARG, "nulos");
            t = hare_object_get_text(o, "vida");
            CHECK(g_strcmp0(t, "50") == 0 && notifs == 3, "nada mudou nas recusas (vida=%s, notifs=%d)", t, notifs);
            g_free(t);

            CHECK(hare_object_set_text(o, "nome-exibicao", "via traço") == HARE_OK, "o GLib aceita '-' no lugar de '_'");
            t = hare_object_get_text(o, "nome_exibicao"); CHECK(g_strcmp0(t, "via traço") == 0, "mesma propriedade"); g_free(t);
            CHECK(hare_object_set_text(o, "forca", "0.1") == HARE_OK, "forca 0.1");
            t = hare_object_get_text(o, "forca"); CHECK(g_strcmp0(t, "0.1") == 0, "0.1 volta como 0.1, não 0.10000000000000001 (veio %s)", t); g_free(t);
            CHECK(hare_object_set_text(o, "nome_exibicao", "\xff\xfe") == HARE_ERR_TYPE, "string com UTF-8 inválido");
            g_object_unref(o);
        }
        g_free(hdir);
    }

    printf("== 5) salvar, formato exato no disco e releitura ==\n");
    {
        char *hdir = g_build_filename(fb, "Herois", "Heroi2", NULL);       /* a pasta nem existe ainda */
        HareObject *o = hare_object_load(h, "Herois", "Heroi2", hdir), *o2;
        char *path = g_build_filename(hdir, "Properties.txt", NULL), *raw, *t;
        const char *esperado;
        CHECK(o != NULL, "load numa pasta que não existe");
        hare_object_set_text(o, "vida", "75");
        hare_object_set_text(o, "nome_exibicao", "Linha1\nLinha2\t[x] \\ \xe2\x99\x9c H\xc3\xa9roi");
        hare_object_set_text(o, "forca", "2.25");
        hare_object_set_text(o, "vivo", "0");
        hare_object_set_text(o, "poder", "");
        hare_object_set_text(o, "nivel", "7");
        CHECK(hare_object_set_extra(o, "cor_favorita", "roxo") == HARE_OK, "extra");
        CHECK(hare_object_set_extra(o, "vida", "1") == HARE_ERR_ARG, "extra com nome do esquema é recusado");
        CHECK(g_strcmp0(hare_object_get_extra(o, "cor_favorita"), "roxo") == 0, "get_extra");
        CHECK(hare_object_save(o) == HARE_OK, "save");
        CHECK(!hare_object_is_dirty(o), "limpo depois do save");
        raw = slurp(path);
        esperado = C("vida") C("75") "\n"
                   C("nome_exibicao") C("Linha1\\nLinha2\\t\\[x\\] \\\\ \xe2\x99\x9c H\xc3\xa9roi") "\n"
                   C("forca") C("2.25") "\n"
                   C("vivo") C("false") "\n"
                   C("poder") C("") "\n"
                   C("nivel") C("7") "\n"
                   C("cor_favorita") C("roxo") "\n";
        CHECK(strcmp(raw, esperado) == 0, "conteúdo exato do Properties.txt\n--- veio:\n%s--- esperado:\n%s", raw, esperado);
        g_free(raw);

        o2 = hare_object_load(h, "Herois", "Heroi2", hdir);
        CHECK(o2 != NULL && !hare_object_is_dirty(o2), "releitura limpa");
        if (o2) {
            t = hare_object_get_text(o2, "nome_exibicao");
            CHECK(g_strcmp0(t, "Linha1\nLinha2\t[x] \\ \xe2\x99\x9c H\xc3\xa9roi") == 0, "texto com quebra, tab, colchetes, barra e ♜ sobrevive"); g_free(t);
            t = hare_object_get_text(o2, "poder");  CHECK(g_strcmp0(t, "") == 0, "string vazia sobrevive"); g_free(t);
            t = hare_object_get_text(o2, "vivo");   CHECK(g_strcmp0(t, "false") == 0, "bool"); g_free(t);
            t = hare_object_get_text(o2, "forca");  CHECK(g_strcmp0(t, "2.25") == 0, "double"); g_free(t);
            CHECK(g_strcmp0(hare_object_get_extra(o2, "cor_favorita"), "roxo") == 0, "extra sobrevive");
            g_object_unref(o2);
        }
        g_object_unref(o);
        g_free(path); g_free(hdir);
    }

    printf("== 6) arquivo escrito por outro (valores ruins, chaves desconhecidas, linhas inválidas) ==\n");
    {
        char *hdir = g_build_filename(fb, "Personagens", "Vilao", NULL);
        char *path = g_build_filename(hdir, "Properties.txt", NULL), *bak = g_strconcat(path, ".bak", NULL);
        const char *original = C("vida") C("abc") "\n"                  /* tipo errado -> padrão   */
                               C("forca") C("99") "\n"                  /* fora da faixa -> padrão */
                               C("nome_exibicao") C("Dr. Mal") "\n"     /* válido                  */
                               C("segredo") C("42") "\n"                /* chave desconhecida      */
                               "lixo que nao e linha\n"
                               C("sozinha") "\n";                       /* só 1 célula             */
        HareObject *o;
        char *t, *b2;
        wfile(path, original);
        o = hare_object_load(h, "Personagens", "Vilao", hdir);
        CHECK(o != NULL, "load com arquivo ruim não pode falhar (Regra #1)");
        if (o) {
            t = hare_object_get_text(o, "vida");          CHECK(g_strcmp0(t, "100") == 0, "vida inválida volta ao padrão"); g_free(t);
            t = hare_object_get_text(o, "forca");         CHECK(g_strcmp0(t, "1.5") == 0, "forca fora da faixa volta ao padrão"); g_free(t);
            t = hare_object_get_text(o, "nome_exibicao"); CHECK(g_strcmp0(t, "Dr. Mal") == 0, "valor bom é aplicado"); g_free(t);
            CHECK(g_strcmp0(hare_object_get_extra(o, "segredo"), "42") == 0, "chave desconhecida preservada como extra");
            CHECK(hare_object_save(o) == HARE_OK, "save com linhas inválidas");
            b2 = slurp(bak);
            CHECK(strcmp(b2, original) == 0, "o original foi guardado em Properties.txt.bak");
            g_free(b2);
            hare_object_set_text(o, "vida", "10");
            CHECK(hare_object_save(o) == HARE_OK, "segundo save");
            b2 = slurp(bak);
            CHECK(strcmp(b2, original) == 0, ".bak não é sobrescrito no segundo save");
            g_free(b2);
            g_object_unref(o);
        }
        g_free(path); g_free(bak); g_free(hdir);
    }

    printf("== 7) Properties.txt ilegível: não sobrescrever ==\n");
    {
        char *hdir = g_build_filename(fb, "Personagens", "Preso", NULL);
        char *path = g_build_filename(hdir, "Properties.txt", NULL);
        HareObject *o;
        g_mkdir_with_parents(path, 0755);                    /* um DIRETÓRIO no lugar do arquivo */
        o = hare_object_load(h, "Personagens", "Preso", hdir);
        CHECK(o != NULL, "load continua com padrões");
        if (o) {
            hare_object_set_text(o, "vida", "1");
            CHECK(hare_object_save(o) == HARE_ERR_IO, "save recusado");
            CHECK(g_file_test(path, G_FILE_TEST_IS_DIR), "o que estava lá continua intacto");
            g_object_unref(o);
        }
        g_free(path); g_free(hdir);
    }

    printf("== 8) argumentos ruins ==\n");
    {
        CHECK(hare_object_load(h, "Orfa", "x", fb) == NULL, "classe que falhou");
        CHECK(hare_object_load(h, "NaoExiste", "x", fb) == NULL, "classe inexistente");
        CHECK(hare_object_load(h, "Personagens", "../x", fb) == NULL, "nome de objeto com ..");
        CHECK(hare_object_load(h, "Personagens", "a/b", fb) == NULL, "nome de objeto com barra");
        CHECK(hare_object_load(h, NULL, "x", fb) == NULL && hare_object_load(NULL, "Personagens", "x", fb) == NULL, "nulos");
        CHECK(hare_object_save(NULL) == HARE_ERR_ARG, "save nulo");
        CHECK(hare_object_get_text(NULL, "vida") == NULL && hare_object_name(NULL) == NULL && !hare_object_is_dirty(NULL), "get em nulo");
        CHECK(hare_abi_version() == HARE_ABI_VERSION, "versão do contrato");
        CHECK(hare_strerror(HARE_ERR_RANGE) != NULL && hare_strerror(-999) != NULL, "strerror");
        hare_free(NULL);
    }

    printf("== 9) o objeto sobrevive ao contexto; dois contextos convivem ==\n");
    {
        char *hdir = g_build_filename(fb, "Personagens", "Solto", NULL);
        HareObject *o = hare_object_load(h, "Personagens", "Solto", hdir), *o2;
        HareBackend *h2 = hare_new();
        char *pd = g_build_filename(fb, "Personagens", NULL), *t;
        hare_free(h);                                         /* contexto some... */
        CHECK(o != NULL, "load");
        if (o) {
            CHECK(hare_object_set_text(o, "vida", "33") == HARE_OK, "set depois do hare_free");
            CHECK(hare_object_save(o) == HARE_OK, "save depois do hare_free");
            t = hare_object_get_text(o, "vida"); CHECK(g_strcmp0(t, "33") == 0, "valor"); g_free(t);
        }
        CHECK(hare_class_declare(h2, "Personagens", pd) == HARE_OK, "outro contexto declara o MESMO nome");
        CHECK(hare_classes_build(h2) == 1, "e constrói (tipo com nome próprio, sem colidir)");
        o2 = hare_object_load(h2, "Personagens", "Solto", hdir);
        CHECK(o2 != NULL, "load no segundo contexto");
        if (o2) { t = hare_object_get_text(o2, "vida"); CHECK(g_strcmp0(t, "33") == 0, "lê o que o primeiro gravou"); g_free(t); g_object_unref(o2); }
        if (o) g_object_unref(o);
        hare_free(h2);
        g_free(pd); g_free(hdir);
    }

    printf("\n==== %d verificações ok, %d falharam ====\n", n_pass, n_fail);
    {
        char *cmd = g_strdup_printf("rm -rf '%s'", root);
        if (system(cmd) != 0) {}
        g_free(cmd);
    }
    g_free(fb); g_free(root);
    return n_fail == 0 ? 0 : 1;
}
