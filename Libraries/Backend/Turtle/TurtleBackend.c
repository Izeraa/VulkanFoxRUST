//	###################################################################
/*
🐢 Turtle.c — implementação (veja Turtle.h para o contrato e os códigos)
*/
//	###################################################################

#define _POSIX_C_SOURCE 200809L   /* fork, execvp, waitpid, readdir com -std=c11 */

#include "TurtleBackend.h"
#include "DataRabbit.h"

#include <dirent.h>
#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

#define SCREEN_DIR   "Screen"
#define FILEBOX_DIR  "Filebox"
#define SCREEN_MAX   999999

#define LOG(...)  do { fprintf(stderr, "[turtle] " __VA_ARGS__); } while (0)

unsigned turtle_abi_version(void) { return TURTLE_ABI_VERSION; }

/* ===================================================================
📩 Terminal
=================================================================== */

/* Helper original, mantido: passa o texto pelo shell. */
int eh_send_command(const char *command, eh_destination destination) {
    int status;
    if (command == NULL || destination != TERMINAL) { return -1; }
    status = system(command);
    if (status == -1) { return -1; }
    if (WIFEXITED(status)) { return WEXITSTATUS(status); }
    if (WIFSIGNALED(status)) { return 128 + WTERMSIG(status); }
    return -1;
}

/* Sem shell: o texto de cada argumento nunca é interpretado. */
int turtle_term_run(const char *const argv[]) {
    pid_t pid;
    int status;

    if (argv == NULL || argv[0] == NULL || argv[0][0] == '\0') return -1;

    fflush(NULL);                         /* não duplicar saída já bufferizada */
    pid = fork();
    if (pid < 0) return -1;
    if (pid == 0) {
        execvp(argv[0], (char *const *)argv);
        _exit(127);                       /* programa não encontrado/executável */
    }
    while (waitpid(pid, &status, 0) < 0) {
        if (errno != EINTR) return -1;
    }
    if (WIFEXITED(status)) return WEXITSTATUS(status);
    if (WIFSIGNALED(status)) return 128 + WTERMSIG(status);
    return -1;
}

static int utf8_ok(const char *s) {
    const unsigned char *p = (const unsigned char *)s;
    while (*p) {
        unsigned c = *p;
        size_t n;
        uint32_t cp;
        if (c < 0x80)              { p++; continue; }
        else if ((c & 0xE0) == 0xC0) { n = 1; cp = c & 0x1F; }
        else if ((c & 0xF0) == 0xE0) { n = 2; cp = c & 0x0F; }
        else if ((c & 0xF8) == 0xF0) { n = 3; cp = c & 0x07; }
        else return 0;
        for (size_t i = 1; i <= n; i++) {
            if ((p[i] & 0xC0) != 0x80) return 0;   /* também pega o '\0' no meio */
            cp = (cp << 6) | (p[i] & 0x3F);
        }
        if ((n == 1 && cp < 0x80) || (n == 2 && cp < 0x800) || (n == 3 && cp < 0x10000)) return 0;
        if (cp > 0x10FFFF || (cp >= 0xD800 && cp <= 0xDFFF)) return 0;
        p += n + 1;
    }
    return 1;
}

int turtle_term_valid_name(const char *name) {
    size_t len;
    if (name == NULL) return 0;
    len = strlen(name);
    if (len == 0 || len > 255) return 0;
    if (name[0] == '-' || name[0] == ' ' || name[len - 1] == ' ') return 0;
    if (strcmp(name, ".") == 0 || strcmp(name, "..") == 0) return 0;
    for (size_t i = 0; i < len; i++) {
        unsigned char c = (unsigned char)name[i];
        if (c < 0x20 || c == 0x7F || c == '/' || c == '\\') return 0;
    }
    return utf8_ok(name);
}

int turtle_term_mkdir_p(const char *path) {
    const char *const argv[] = { "mkdir", "-p", "--", path, NULL };
    if (path == NULL || path[0] == '\0') return -1;
    return turtle_term_run(argv) == 0 ? 0 : -1;
}

int turtle_term_touch(const char *path) {
    const char *const argv[] = { "touch", "--", path, NULL };
    if (path == NULL || path[0] == '\0') return -1;
    return turtle_term_run(argv) == 0 ? 0 : -1;
}

int turtle_term_copy_tree(const char *src, const char *dst) {
    const char *const argv[] = { "cp", "-a", "--", src, dst, NULL };
    if (src == NULL || dst == NULL || src[0] == '\0' || dst[0] == '\0') return -1;
    return turtle_term_run(argv) == 0 ? 0 : -1;
}

/* ===================================================================
🧰 Helpers internos
=================================================================== */

static int is_dir(const char *p) {
    struct stat st;
    return p != NULL && stat(p, &st) == 0 && S_ISDIR(st.st_mode);
}

static int is_file(const char *p) {
    struct stat st;
    return p != NULL && stat(p, &st) == 0 && S_ISREG(st.st_mode);
}

/* Existe de qualquer tipo (arquivo, pasta, link — mesmo quebrado). */
static int exists_any(const char *p) {
    struct stat st;
    return p != NULL && lstat(p, &st) == 0;
}

/* "a/b/c" montado com malloc; c pode ser NULL. Devolve NULL se faltar memória. */
static char *pjoin(const char *a, const char *b, const char *c) {
    size_t n = strlen(a) + 1U + strlen(b) + 1U + (c ? strlen(c) + 1U : 0U);
    char *s = (char *)malloc(n);
    if (s == NULL) return NULL;
    if (c) snprintf(s, n, "%s/%s/%s", a, b, c);
    else   snprintf(s, n, "%s/%s", a, b);
    return s;
}

static int all_digits(const char *s) {
    size_t n = 0;
    if (s == NULL || s[0] == '\0') return 0;
    for (; s[n]; n++) if (s[n] < '0' || s[n] > '9') return 0;
    return n <= 6U;                       /* até SCREEN_MAX */
}

static int cmp_text(const void *a, const void *b) {
    return strcmp(*(char *const *)a, *(char *const *)b);
}
static int cmp_num(const void *a, const void *b) {
    long x = strtol(*(char *const *)a, NULL, 10), y = strtol(*(char *const *)b, NULL, 10);
    return (x > y) - (x < y);
}

static void free_list(char **l, size_t n) {
    if (l == NULL) return;
    for (size_t i = 0; i < n; i++) free(l[i]);
    free(l);
}

/* Nomes dentro de `path` (sem ocultos), ordenados. dirs_only: só pastas.
   digits_only: só nomes numéricos, em ordem numérica. NULL = erro. */
static char **list_names(const char *path, int dirs_only, int digits_only, size_t *count) {
    DIR *d;
    struct dirent *e;
    char **out = NULL;
    size_t n = 0, cap = 0;

    *count = 0;
    d = opendir(path);
    if (d == NULL) return NULL;
    while ((e = readdir(d)) != NULL) {
        char *full, *copy;
        if (e->d_name[0] == '.') continue;
        if (digits_only && !all_digits(e->d_name)) continue;
        if (dirs_only) {
            full = pjoin(path, e->d_name, NULL);
            if (full == NULL) goto fail;
            if (!is_dir(full)) { free(full); continue; }
            free(full);
        }
        if (n == cap) {
            size_t ncap = cap ? cap * 2U : 8U;
            char **g = (char **)realloc(out, ncap * sizeof(char *));
            if (g == NULL) goto fail;
            out = g; cap = ncap;
        }
        copy = strdup(e->d_name);
        if (copy == NULL) goto fail;
        out[n++] = copy;
    }
    closedir(d);
    if (n > 1U) qsort(out, n, sizeof(char *), digits_only ? cmp_num : cmp_text);
    *count = n;
    if (out == NULL) out = (char **)calloc(1U, sizeof(char *));  /* lista vazia ≠ erro */
    return out;
fail:
    closedir(d);
    free_list(out, n);
    return NULL;
}

/* ===================================================================
📄 Screen
=================================================================== */

int turtle_screen_next(const char *root) {
    char *dir;
    char **names;
    size_t n = 0;
    long max = -1;

    if (!is_dir(root)) return -1;
    dir = pjoin(root, SCREEN_DIR, NULL);
    if (dir == NULL) return -1;
    if (!is_dir(dir)) { free(dir); return 0; }          /* ainda não há Screens */
    names = list_names(dir, 1, 1, &n);
    free(dir);
    if (names == NULL) return -1;
    if (n > 0) max = strtol(names[n - 1], NULL, 10);    /* lista já está em ordem */
    free_list(names, n);
    return (int)(max + 1);
}

int turtle_screen_add(const char *root, int index, int from) {
    char *screens = NULL, *target = NULL, *src = NULL, *sub = NULL;
    char num[16];
    int rc = -1;

    if (!is_dir(root)) { LOG("❌ pasta raiz inválida: %s\n", root ? root : "(nula)"); return -1; }
    if (index < 0) {
        index = turtle_screen_next(root);
        if (index < 0) { LOG("❌ não consegui descobrir o próximo número de Screen\n"); return -1; }
    }
    if (index > SCREEN_MAX || from > SCREEN_MAX) { LOG("❌ número de Screen fora do limite (0..%d)\n", SCREEN_MAX); return -1; }

    snprintf(num, sizeof num, "%d", index);
    screens = pjoin(root, SCREEN_DIR, NULL);
    target  = screens ? pjoin(screens, num, NULL) : NULL;
    if (screens == NULL || target == NULL) { LOG("❌ sem memória\n"); goto done; }

    if (exists_any(target)) {
        LOG("⚠️  Screen/%d já existe — nada foi alterado\n", index);
        rc = 1;
        goto done;
    }
    if (from == index) { LOG("❌ não dá para clonar a Screen/%d nela mesma\n", index); goto done; }

    if (from >= 0) {
        char fromnum[16];
        snprintf(fromnum, sizeof fromnum, "%d", from);
        src = pjoin(screens, fromnum, NULL);
        if (src == NULL) { LOG("❌ sem memória\n"); goto done; }
        if (!is_dir(src)) { LOG("❌ a Screen/%d (origem do clone) não existe\n", from); goto done; }
    }

    if (turtle_term_mkdir_p(screens) != 0) { LOG("❌ não consegui criar %s\n", screens); goto done; }

    if (src != NULL) {
        if (turtle_term_copy_tree(src, target) != 0) {
            LOG("❌ a cópia falhou; pode ter sobrado algo parcial em %s (remova à mão)\n", target);
            goto done;
        }
    }

    /* Esqueleto garantido (idempotente): FrontEnd/shaders e BackEnd. */
    sub = pjoin(target, "FrontEnd", "shaders");
    if (sub == NULL || turtle_term_mkdir_p(sub) != 0) { LOG("❌ não consegui criar FrontEnd/shaders\n"); goto done; }
    free(sub);
    sub = pjoin(target, "BackEnd", NULL);
    if (sub == NULL || turtle_term_mkdir_p(sub) != 0) { LOG("❌ não consegui criar BackEnd\n"); goto done; }

    if (from >= 0) LOG("✅ Screen/%d criada (clone da Screen/%d)\n", index, from);
    else           LOG("✅ Screen/%d criada (só as pastas; gere os .txt com o WolfStorm ou use --from)\n", index);
    rc = 0;
done:
    free(screens); free(target); free(src); free(sub);
    return rc;
}

int turtle_screen_list(const char *root) {
    char *dir;
    char **names;
    size_t n = 0;

    if (!is_dir(root)) { LOG("❌ pasta raiz inválida: %s\n", root ? root : "(nula)"); return -1; }
    dir = pjoin(root, SCREEN_DIR, NULL);
    if (dir == NULL) { LOG("❌ sem memória\n"); return -1; }
    if (!is_dir(dir)) { printf("Nenhuma Screen (a pasta %s não existe)\n", dir); free(dir); return 0; }
    names = list_names(dir, 1, 1, &n);
    if (names == NULL) { LOG("❌ não consegui ler %s\n", dir); free(dir); return -1; }

    if (n == 0) printf("Nenhuma Screen em %s\n", dir);
    for (size_t i = 0; i < n; i++) {
        char *s = pjoin(dir, names[i], NULL);
        char *fe = s ? pjoin(s, "FrontEnd", NULL) : NULL;
        char *be = s ? pjoin(s, "BackEnd", NULL) : NULL;
        char *vk = fe ? pjoin(fe, "FrontEnd_Vulkan.txt", NULL) : NULL;
        const char *estado = (is_dir(fe) && is_dir(be)) ? "completa" : "INCOMPLETA (falta FrontEnd/ ou BackEnd/)";
        printf("  Screen/%-6s %-40s FrontEnd_Vulkan.txt: %s\n", names[i], estado, is_file(vk) ? "sim" : "não");
        free(s); free(fe); free(be); free(vk);
    }
    printf("%zu Screen(s)\n", n);
    free_list(names, n);
    free(dir);
    return 0;
}

/* ===================================================================
📦 Filebox
=================================================================== */

int turtle_filebox_add(const char *root, const char *category, const char *subject) {
    char *fb = NULL, *cat = NULL, *sub = NULL, *models = NULL, *props = NULL;
    int rc = -1, cat_new, sub_new = 0;

    if (!is_dir(root)) { LOG("❌ pasta raiz inválida: %s\n", root ? root : "(nula)"); return -1; }
    if (!turtle_term_valid_name(category)) { LOG("❌ nome de Categoria inválido (sem '/', não começa com '-', sem controle)\n"); return -1; }
    if (subject != NULL && !turtle_term_valid_name(subject)) { LOG("❌ nome de Subject inválido (sem '/', não começa com '-', sem controle)\n"); return -1; }

    fb  = pjoin(root, FILEBOX_DIR, NULL);
    cat = fb ? pjoin(fb, category, NULL) : NULL;
    if (fb == NULL || cat == NULL) { LOG("❌ sem memória\n"); goto done; }
    cat_new = !is_dir(cat);

    if (subject == NULL) {
        if (turtle_term_mkdir_p(cat) != 0) { LOG("❌ não consegui criar %s\n", cat); goto done; }
        if (cat_new) LOG("✅ Categoria '%s' criada\n", category);
        else         LOG("ℹ️  Categoria '%s' já existia\n", category);
        rc = 0;
        goto done;
    }

    sub    = pjoin(cat, subject, NULL);
    models = sub ? pjoin(sub, "Models", NULL) : NULL;
    props  = sub ? pjoin(sub, "Properties.txt", NULL) : NULL;
    if (sub == NULL || models == NULL || props == NULL) { LOG("❌ sem memória\n"); goto done; }
    sub_new = !is_dir(sub);

    if (turtle_term_mkdir_p(models) != 0) { LOG("❌ não consegui criar %s\n", models); goto done; }
    if (!exists_any(props)) {
        rabbit_array ***empty_properties = rabbit_alloc_grid();
        if (!empty_properties) { LOG("❌ sem memória ao criar Properties.txt\n"); goto done; }
        int saved = rabbit_save_grid_to_file(empty_properties, props);
        rabbit_free_grid(empty_properties);
        if (saved != 0) { LOG("❌ DataRabbit não conseguiu inicializar %s\n", props); goto done; }
    }

    if (sub_new) LOG("✅ Subject '%s/%s' criado (Models/ e Properties.txt)\n", category, subject);
    else         LOG("ℹ️  Subject '%s/%s' já existia (nada apagado)\n", category, subject);
    rc = 0;
done:
    free(fb); free(cat); free(sub); free(models); free(props);
    return rc;
}

int turtle_filebox_list(const char *root) {
    char *fb;
    char **cats;
    size_t nc = 0, total_sub = 0;

    if (!is_dir(root)) { LOG("❌ pasta raiz inválida: %s\n", root ? root : "(nula)"); return -1; }
    fb = pjoin(root, FILEBOX_DIR, NULL);
    if (fb == NULL) { LOG("❌ sem memória\n"); return -1; }
    if (!is_dir(fb)) { printf("Filebox vazio (a pasta %s não existe)\n", fb); free(fb); return 0; }
    cats = list_names(fb, 1, 0, &nc);
    if (cats == NULL) { LOG("❌ não consegui ler %s\n", fb); free(fb); return -1; }

    if (nc == 0) printf("Filebox vazio em %s\n", fb);
    for (size_t i = 0; i < nc; i++) {
        char *cp = pjoin(fb, cats[i], NULL);
        size_t ns = 0;
        char **subs = cp ? list_names(cp, 1, 0, &ns) : NULL;
        printf("%s/\n", cats[i]);
        for (size_t j = 0; subs && j < ns; j++) {
            char *sp = pjoin(cp, subs[j], NULL);
            char *mp = sp ? pjoin(sp, "Models", NULL) : NULL;
            size_t nm = 0;
            char **mods = mp ? list_names(mp, 0, 0, &nm) : NULL;
            printf("  %s  (%zu modelo%s)\n", subs[j], mods ? nm : 0U, (mods && nm == 1U) ? "" : "s");
            free_list(mods, nm);
            free(sp); free(mp);
            total_sub++;
        }
        free_list(subs, ns);
        free(cp);
    }
    printf("%zu categoria(s), %zu subject(s)\n", nc, total_sub);
    free_list(cats, nc);
    free(fb);
    return 0;
}
