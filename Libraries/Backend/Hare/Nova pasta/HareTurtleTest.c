/* HareTurtleTest.c — o Turtle LISTA e ENTREGA; o Hare trabalha. O mesmo Properties.txt
   é lido e gravado pelos dois, nas duas direções. */

#include "TurtleBackend.h"      /* Turtle (tem estado global do DataRabbit: só neste teste) */
#include "Turtle.h"             /* pastas pelo terminal */
#include "HareBackend.h"

static int n_pass, n_fail;
#define CHECK(cond, ...) do { if (cond) n_pass++; else { n_fail++; printf("  ✗ FALHOU (linha %d): ", __LINE__); printf(__VA_ARGS__); printf("\n"); } } while (0)

#define C(x) "[\xE2\x99\x9C " x " \xE2\x99\x9C]"

static const char *NASTY = "Linha1\nLinha2\t[x] \\ \xe2\x99\x9c H\xc3\xa9roi \"aspas\" 'simples'";

int main(void) {
    char tmpl[] = "/tmp/haretur_XXXXXX";
    char *root = mkdtemp(tmpl);
    char *fbdir, *p;
    FILE *f;
    HareBackend *h;
    char **cats;
    size_t i;

    setvbuf(stdout, NULL, _IONBF, 0);
    g_log_set_always_fatal((GLogLevelFlags)(G_LOG_FATAL_MASK | G_LOG_LEVEL_WARNING | G_LOG_LEVEL_CRITICAL));
    if (!root) return 99;

    printf("== 1) as pastas nascem pelo terminal (Turtle novo)\n");
    CHECK(turtle_screen_add(root, -1, -1) == 0, "screen add (o TurtleBackend exige ao menos uma Screen)");
    CHECK(turtle_filebox_add(root, "Personagens", "Hero") == 0, "filebox add Personagens/Hero");
    CHECK(turtle_filebox_add(root, "Personagens", "Vilao") == 0, "filebox add Personagens/Vilao");
    CHECK(turtle_filebox_add(root, "Cen\xc3\xa1rios", NULL) == 0, "categoria com acento, sem esquema");
    fbdir = g_build_filename(root, "Filebox", NULL);
    p = g_build_filename(fbdir, "Personagens", "Class.txt", NULL);
    f = fopen(p, "w");
    if (f) {
        fputs(C("vida") C("int") C("100") C("0") C("999") "\n" C("nome_exibicao") C("string") C("Sem nome") "\n"
              C("forca") C("double") C("1.5") C("0") C("10") "\n" C("vivo") C("bool") C("true") "\n", f);
        fclose(f);
    }
    g_free(p);

    printf("== 2) o Turtle LISTA os caminhos e ENTREGA ao Hare\n");
    h = hare_new();
    cats = turtle_list_dir(fbdir, TURTLE_LIST_DIRS, 0);
    CHECK(cats != NULL, "turtle_list_dir");
    for (i = 0; cats && cats[i]; i++) {
        char *cdir = g_build_filename(fbdir, cats[i], NULL);
        CHECK(hare_class_declare(h, cats[i], cdir) == 0, "declare %s", cats[i]);
        g_free(cdir);
    }
    CHECK(i == 2U, "duas categorias listadas (veio %zu)", i);
    turtle_free_list(cats);
    CHECK(hare_classes_build(h) == 2, "as duas classes ficam prontas (uma sem Class.txt)");

    printf("== 3) Hare GRAVA -> Turtle LÊ\n");
    {
        char *hdir = g_build_filename(fbdir, "Personagens", "Hero", NULL);
        HareObject *o = hare_object_load(h, "Personagens", "Hero", hdir);
        TurtleBackend t1;
        CHECK(o != NULL, "load Hero");
        if (o) {
            hare_object_set_text(o, "vida", "321");
            hare_object_set_text(o, "nome_exibicao", NASTY);
            hare_object_set_text(o, "forca", "7.125");
            hare_object_set_text(o, "vivo", "false");
            hare_object_set_extra(o, "so_o_turtle_conhece", "ok");
            CHECK(hare_object_save(o) == 0, "hare save");
            g_object_unref(o);
        }
        CHECK(turtle_init_root(&t1, root) == 0, "Turtle abre a raiz");
        if (t1.filebox) {
            FileboxCategory *c = filebox_get_category(t1.filebox, "Personagens");
            FileboxSubject *s = c ? filebox_category_get_subject(c, "Hero") : NULL;
            CHECK(s != NULL, "Turtle enxerga o Hero");
            if (s) {
                CHECK(g_strcmp0(filebox_subject_get_property(s, "vida"), "321") == 0, "vida: %s", filebox_subject_get_property(s, "vida"));
                CHECK(g_strcmp0(filebox_subject_get_property(s, "nome_exibicao"), NASTY) == 0, "texto difícil idêntico");
                CHECK(g_strcmp0(filebox_subject_get_property(s, "forca"), "7.125") == 0, "forca");
                CHECK(g_strcmp0(filebox_subject_get_property(s, "vivo"), "false") == 0, "vivo");
                CHECK(g_strcmp0(filebox_subject_get_property(s, "so_o_turtle_conhece"), "ok") == 0, "extra visto como propriedade comum");
            }
            turtle_destroy(&t1);
        }
        g_free(hdir);
    }

    printf("== 4) Turtle GRAVA -> Hare LÊ\n");
    {
        char *vdir = g_build_filename(fbdir, "Personagens", "Vilao", NULL);
        TurtleBackend t2;
        HareObject *o;
        char *t;
        CHECK(turtle_init_root(&t2, root) == 0, "Turtle abre a raiz");
        if (t2.filebox) {
            FileboxCategory *c = filebox_get_category(t2.filebox, "Personagens");
            FileboxSubject *s = c ? filebox_category_get_subject(c, "Vilao") : NULL;
            CHECK(s != NULL, "Turtle enxerga o Vilao");
            if (s) {
                filebox_subject_set_property(s, "vida", "42");
                filebox_subject_set_property(s, "nome_exibicao", NASTY);
                filebox_subject_set_property(s, "vivo", "true");
                filebox_subject_set_property(s, "propriedade_do_turtle", "preservada?");
            }
            CHECK(turtle_filebox_save(t2.filebox) == 0, "Turtle save");
            turtle_destroy(&t2);
        }
        o = hare_object_load(h, "Personagens", "Vilao", vdir);
        CHECK(o != NULL, "Hare lê o que o Turtle gravou");
        if (o) {
            t = hare_object_get_text(o, "vida");          CHECK(g_strcmp0(t, "42") == 0, "vida: %s", t); g_free(t);
            t = hare_object_get_text(o, "nome_exibicao"); CHECK(g_strcmp0(t, NASTY) == 0, "texto difícil idêntico"); g_free(t);
            t = hare_object_get_text(o, "forca");         CHECK(g_strcmp0(t, "1.5") == 0, "o que o Turtle não gravou fica no padrão"); g_free(t);
            CHECK(g_strcmp0(hare_object_get_extra(o, "propriedade_do_turtle"), "preservada?") == 0, "chave que o esquema não conhece vira extra");
            CHECK(hare_object_save(o) == 0, "Hare regrava");
            g_object_unref(o);
        }
        g_free(vdir);
    }

    printf("== 5) depois do Hare regravar, o Turtle ainda entende e não perde nada\n");
    {
        TurtleBackend t3;
        CHECK(turtle_init_root(&t3, root) == 0, "Turtle reabre");
        if (t3.filebox) {
            FileboxCategory *c = filebox_get_category(t3.filebox, "Personagens");
            FileboxSubject *s = c ? filebox_category_get_subject(c, "Vilao") : NULL;
            CHECK(s != NULL && g_strcmp0(filebox_subject_get_property(s, "propriedade_do_turtle"), "preservada?") == 0, "extra sobreviveu à ida e volta");
            CHECK(s != NULL && g_strcmp0(filebox_subject_get_property(s, "vida"), "42") == 0, "vida");
            CHECK(s != NULL && g_strcmp0(filebox_subject_get_property(s, "nome_exibicao"), NASTY) == 0, "texto difícil");
            turtle_destroy(&t3);
        }
    }

    hare_free(h);
    printf("\n==== %d verificações ok, %d falharam ====\n", n_pass, n_fail);
    {
        const char *rm[] = { "rm", "-rf", "--", root, NULL };
        turtle_term_run(rm);
    }
    g_free(fbdir);
    return n_fail == 0 ? 0 : 1;
}
