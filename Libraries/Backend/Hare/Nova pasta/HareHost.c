/* HareHost.c — uma "engine" SEM GLib: carrega o módulo com dlopen e usa só o contrato.
   Não inclui nenhum header do GLib e não liga com GLib. */
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct HareBackend HareBackend;
typedef struct HareObject  HareObject;

static int n_pass, n_fail;
#define CHECK(cond, ...) do { if (cond) n_pass++; else { n_fail++; printf("  ✗ FALHOU (linha %d): ", __LINE__); printf(__VA_ARGS__); printf("\n"); } } while (0)
#define SYM(var, name) do { *(void **)(&var) = dlsym(lib, name); if (!var) { printf("  ✗ símbolo ausente: %s\n", name); return 2; } } while (0)

int main(int argc, char **argv) {
    unsigned (*abi)(void);
    HareBackend *(*hnew)(void);
    void (*hfree)(HareBackend *);
    int (*declare)(HareBackend *, const char *, const char *);
    int (*build)(HareBackend *);
    HareObject *(*load)(HareBackend *, const char *, const char *, const char *);
    int (*save)(HareObject *);
    int (*set_text)(HareObject *, const char *, const char *);
    char *(*get_text)(HareObject *, const char *);
    void (*ofree)(HareObject *);
    void (*tfree)(char *);
    char *(*describe)(HareBackend *, const char *);
    const char *(*strerr)(int);
    void *lib;
    const char *mod = argc > 1 ? argv[1] : "./HareBackend.bin", *root = argc > 2 ? argv[2] : "/tmp/hare_host";
    HareBackend *h; HareObject *o; char *t, *cls, *dir, cmd[600];
    FILE *f;

    setvbuf(stdout, NULL, _IONBF, 0);
    printf("== host sem GLib: dlopen(%s)\n", mod);
    lib = dlopen(mod, RTLD_NOW | RTLD_LOCAL);
    if (!lib) { printf("  (módulo indisponível: %s — a engine seguiria sem o Hare)\n", dlerror()); return 3; }

    SYM(abi, "hare_abi_version");
    CHECK(abi() == 1U, "versão do contrato = %u", abi());
    SYM(hnew, "hare_new");               SYM(hfree, "hare_free");
    SYM(declare, "hare_class_declare");  SYM(build, "hare_classes_build");
    SYM(load, "hare_object_load");       SYM(save, "hare_object_save");
    SYM(set_text, "hare_object_set_text"); SYM(get_text, "hare_object_get_text");
    SYM(ofree, "hare_object_free");      SYM(tfree, "hare_text_free");
    SYM(describe, "hare_class_describe"); SYM(strerr, "hare_strerror");

    snprintf(cmd, sizeof cmd, "rm -rf '%s' && mkdir -p '%s/Filebox/Item/Espada'", root, root);
    if (system(cmd) != 0) return 4;
    cls = malloc(strlen(root) + 32); dir = malloc(strlen(root) + 48);
    sprintf(cls, "%s/Filebox/Item", root); sprintf(dir, "%s/Filebox/Item/Espada", root);
    snprintf(cmd, sizeof cmd, "%s/Class.txt", cls);
    f = fopen(cmd, "w");
    fputs("[\xE2\x99\x9C dano \xE2\x99\x9C][\xE2\x99\x9C int \xE2\x99\x9C][\xE2\x99\x9C 10 \xE2\x99\x9C][\xE2\x99\x9C 1 \xE2\x99\x9C][\xE2\x99\x9C 100 \xE2\x99\x9C]\n", f);
    fclose(f);

    h = hnew();
    CHECK(declare(h, "Item", cls) == 0, "declare");
    CHECK(build(h) == 1, "build");
    t = describe(h, "Item"); CHECK(t && strstr(t, "Item.dano"), "describe"); if (t) tfree(t);
    o = load(h, "Item", "Espada", dir);
    CHECK(o != NULL, "load");
    if (o) {
        CHECK(set_text(o, "dano", "55") == 0, "set dano 55");
        CHECK(set_text(o, "dano", "500") == -4, "500 fora da faixa -> RANGE (%s)", strerr(-4));
        CHECK(set_text(o, "dano", "x") == -3, "texto -> TYPE");
        CHECK(save(o) == 0, "save");
        t = get_text(o, "dano"); CHECK(t && strcmp(t, "55") == 0, "get dano"); if (t) tfree(t);
        ofree(o);
    }
    hfree(h);
    free(cls); free(dir);
    dlclose(lib);
    printf("\n==== %d verificações ok, %d falharam ====\n", n_pass, n_fail);
    return n_fail == 0 ? 0 : 1;
}
