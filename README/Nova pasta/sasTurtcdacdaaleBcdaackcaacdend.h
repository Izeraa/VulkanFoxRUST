/*
            TurtleBackend.h — Engine principal da VulkanFox.
            Unifica:
            - Helpers UTF-8 (turtle_utf8_*)
            - Descoberta de caminhos (biblioteca, Screen/ e Filebox/ ficam LADO A LADO)
            - Listagem de pastas (equivalente ao `ls`, sem shell)
            - Screens: páginas numeradas Screen/N (SPA) e ScreenManager
            - Filebox: pastas que funcionam como classes e objetos
            - Persistência com DataRabbit

            ESTRUTURA DE ARQUIVOS:
            VulkanFox/                      ← "root": biblioteca, Screen/ e Filebox/ no MESMO nível, lado a lado
            ├── vulkanfox                   ← executável
            ├── DataRabbit.h
            ├── Libraries/BackEnd/config.txt   (DataRabbit, arquivo exato)
            ├── Screen/
            │   └── N/
            │       ├── FrontEnd/
            │       │   ├── FrontEnd_Vulkan.txt    ← schema de elementos   (DataRabbit)
            │       │   ├── FrontEnd_Wayland.txt   ← handlers de eventos   (DataRabbit)
            │       │   ├── Style.txt              (DataRabbit)
            │       │   └── shaders/
            │       └── BackEnd/
            │           ├── BackEnD.bin
            │           ├── Extras.bin
            │           └── Basic.bin
            └── Filebox/
                └── Category/               ← "classe"   (ex.: Personagens)
                    └── Subject/            ← "objeto"   (ex.: Hero)
                        ├── Properties.txt  ← propriedades chave/valor (DataRabbit)
                        └── Models/         ← arquivos do objeto (ex.: hero.png)

ROOT: a pasta do executável (onde a biblioteca está, ao lado de Screen/ e Filebox/).
A variável de ambiente TURTLE_ROOT, se apontar para uma pasta, sobrescreve (testes/dev).

LISTAGEM: turtle_list_dir() lê a pasta com opendir/readdir, que é o que o `ls` faz,
sem passar por shell (nomes com espaço/aspas não quebram nem permitem injeção).
Ignora entradas ocultas (.xxx) e devolve a lista ordenada.

FILEBOX: Category/Subject/Model viram nomes de pasta/arquivo, então só são aceitos
nomes simples: sem '/', sem "." e "..", UTF-8 válido. Comandos (ponteiros de função)
existem só em memória; propriedades e Models ficam no disco.

NOTA: as páginas Screen/ devem incluir "TurtleBackend.h" em vez de "backend.h".
Os helpers eh_utf8_* foram renomeados para turtle_utf8_* (aliases mantidos).
*/

#ifndef TURTLE_BACKEND_H
#define TURTLE_BACKEND_H

#include "DataRabbit.h"      /* deve vir primeiro: define os feature-macros POSIX */
#include <dirent.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <sys/wait.h>        /* Linux: WIFEXITED()/WEXITSTATUS() se usar system()/popen() */
#include <ctype.h>
#include <stdlib.h>
#include <stddef.h>
#include <stdint.h>
#include <stdarg.h>
#include <limits.h>
#include <math.h>
#include <errno.h>
#include <string.h>
#include <stdio.h>
#include <unistd.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ============================================================================
UTF-8 (antes em backend.h como eh_utf8_*)
Decodifica/codepoint Unicode sem dependência de locale.
Sequências inválidas ou truncadas retornam -1; válidas retornam 1..4 bytes.
============================================================================ */

static inline int turtle_utf8_decode_one(const char *text, size_t available, uint32_t *out_codepoint) {
    const unsigned char *s = (const unsigned char *)text;
    uint32_t cp;
    size_t need, i;
    if (text == NULL || out_codepoint == NULL || available == 0U) return -1;
    if (s[0] <= 0x7FU) { *out_codepoint = s[0]; return 1; }
    if (s[0] >= 0xC2U && s[0] <= 0xDFU) { cp = s[0] & 0x1FU; need = 2U; }
    else if (s[0] >= 0xE0U && s[0] <= 0xEFU) { cp = s[0] & 0x0FU; need = 3U; }
    else if (s[0] >= 0xF0U && s[0] <= 0xF4U) { cp = s[0] & 0x07U; need = 4U; }
    else return -1;
    if (available < need) return -1;
    for (i = 1U; i < need; ++i) {
        if ((s[i] & 0xC0U) != 0x80U) return -1;
        cp = (cp << 6U) | (uint32_t)(s[i] & 0x3FU);
    }
    if ((need == 3U && cp < 0x800U) || (need == 4U && cp < 0x10000U) ||
        (cp >= 0xD800U && cp <= 0xDFFFU) || cp > 0x10FFFFU) return -1;
    *out_codepoint = cp;
    return (int)need;
}

static inline int turtle_utf8_validate(const char *text) {
    size_t length, offset = 0U;
    if (text == NULL) return 0;
    length = strlen(text);
    while (offset < length) {
        uint32_t cp;
        int bytes = turtle_utf8_decode_one(text + offset, length - offset, &cp);
        if (bytes < 0) return 0;
        offset += (size_t)bytes;
    }
    return 1;
}

static inline size_t turtle_utf8_length(const char *text) {
    size_t length, offset = 0U, count = 0U;
    if (text == NULL) return 0U;
    length = strlen(text);
    while (offset < length) {
        uint32_t cp;
        int bytes = turtle_utf8_decode_one(text + offset, length - offset, &cp);
        if (bytes < 0) return SIZE_MAX;
        offset += (size_t)bytes;
        ++count;
    }
    return count;
}

static inline int turtle_utf8_encode(uint32_t codepoint, char out[5]) {
    if (out == NULL || codepoint > 0x10FFFFU || 
        (codepoint >= 0xD800U && codepoint <= 0xDFFFU)) return -1;
    if (codepoint <= 0x7FU) {
        out[0] = (char)codepoint; out[1] = '\0'; return 1;
    }
    if (codepoint <= 0x7FFU) {
        out[0] = (char)(0xC0U | (codepoint >> 6U));
        out[1] = (char)(0x80U | (codepoint & 0x3FU));
        out[2] = '\0'; return 2;
    }
    if (codepoint <= 0xFFFFU) {
        out[0] = (char)(0xE0U | (codepoint >> 12U));
        out[1] = (char)(0x80U | ((codepoint >> 6U) & 0x3FU));
        out[2] = (char)(0x80U | (codepoint & 0x3FU));
        out[3] = '\0'; return 3;
    }
    out[0] = (char)(0xF0U | (codepoint >> 18U));
    out[1] = (char)(0x80U | ((codepoint >> 12U) & 0x3FU));
    out[2] = (char)(0x80U | ((codepoint >> 6U) & 0x3FU));
    out[3] = (char)(0x80U | (codepoint & 0x3FU));
    out[4] = '\0'; return 4;
}

/* Aliases para compatibilidade com código antigo que usava eh_utf8_* */
#define eh_utf8_decode_one  turtle_utf8_decode_one
#define eh_utf8_validate    turtle_utf8_validate
#define eh_utf8_length      turtle_utf8_length
#define eh_utf8_encode      turtle_utf8_encode

/* ============================================================================
Utilitários de caminho
============================================================================ */

static inline int turtle_is_dir(const char *path) {
    struct stat st;
    return path != NULL && stat(path, &st) == 0 && S_ISDIR(st.st_mode);
}

static inline int turtle_is_file(const char *path) {
    struct stat st;
    return path != NULL && stat(path, &st) == 0 && S_ISREG(st.st_mode);
}

/* "a" + "b" -> "a/b" (malloc) */
static inline char *turtle_join(const char *a, const char *b) {
    size_t la, lb;
    char *r;
    if (a == NULL || b == NULL) return NULL;
    la = strlen(a);
    lb = strlen(b);
    if (la > SIZE_MAX - lb - 2U) return NULL;
    r = (char *)malloc(la + lb + 2U);
    if (r == NULL) return NULL;
    memcpy(r, a, la);
    r[la] = '/';
    memcpy(r + la + 1U, b, lb + 1U);
    return r;
}

/* mkdir -p: cria o próprio caminho e os pais. 0 = existe ao final. */
static inline int turtle_mkdir_p(const char *path) {
    char *probe = turtle_join(path, "x");
    if (probe == NULL) return -1;
    rabbit_mkdir_parents(probe);
    free(probe);
    return turtle_is_dir(path) ? 0 : -1;
}

/* Nome simples e seguro para virar pasta/arquivo: sem '/', sem "." / "..", UTF-8 válido. */
static inline int turtle_name_is_safe(const char *name) {
    size_t n;
    if (name == NULL || name[0] == '\0') return 0;
    n = strlen(name);
    if (n > 255U) return 0;
    if (strchr(name, '/') != NULL) return 0;
    if (strcmp(name, ".") == 0 || strcmp(name, "..") == 0) return 0;
    return turtle_utf8_validate(name);
}

/* ============================================================================
Descoberta de caminhos
============================================================================ */

typedef struct TurtlePaths {
    char *root;              // pasta que contém Screen/ e Filebox/
    char *screens_dir;       // root/Screen
    char *libraries_dir;     // root/Libraries
    char *filebox_dir;       // root/Filebox
    char *config_path;       // root/Libraries/BackEnd/config.txt
} TurtlePaths;

/* Root = pasta do executável: a biblioteca, Screen/ e Filebox/ ficam lado a lado.
   TURTLE_ROOT (se for uma pasta existente) sobrescreve. */
static inline char *turtle_discover_root(void) {
    char buf[4096];
    const char *env = getenv("TURTLE_ROOT");
    ssize_t len;
    char *slash;
    if (env != NULL && env[0] != '\0' && turtle_is_dir(env)) return rabbit_strdup(env);
    len = readlink("/proc/self/exe", buf, sizeof(buf) - 1U);
    if (len <= 0) return NULL;
    buf[len] = '\0';
    slash = strrchr(buf, '/');
    if (slash == NULL) return NULL;
    if (slash == buf) buf[1] = '\0'; else *slash = '\0';
    return rabbit_strdup(buf);
}

static inline void turtle_paths_destroy(TurtlePaths *paths) {
    if (paths == NULL) return;
    free(paths->root);
    free(paths->screens_dir);
    free(paths->libraries_dir);
    free(paths->filebox_dir);
    free(paths->config_path);
    memset(paths, 0, sizeof(*paths));
}

/* Monta os caminhos a partir de um root explícito. */
static inline int turtle_paths_init_root(TurtlePaths *paths, const char *root) {
    if (paths == NULL || root == NULL || root[0] == '\0') return -1;
    memset(paths, 0, sizeof(*paths));
    paths->root = rabbit_strdup(root);
    paths->screens_dir = turtle_join(root, "Screen");
    paths->libraries_dir = turtle_join(root, "Libraries");
    paths->filebox_dir = turtle_join(root, "Filebox");
    paths->config_path = turtle_join(root, "Libraries/BackEnd/config.txt");
    if (!paths->root || !paths->screens_dir || !paths->libraries_dir ||
        !paths->filebox_dir || !paths->config_path) {
        turtle_paths_destroy(paths);
        return -1;
    }
    return 0;
}

static inline int turtle_paths_init(TurtlePaths *paths) {
    char *root;
    int rc;
    if (paths == NULL) return -1;
    root = turtle_discover_root();
    if (root == NULL) return -1;
    rc = turtle_paths_init_root(paths, root);
    free(root);
    return rc;
}

/* ============================================================================
Listagem de pastas (o que o `ls` faz, sem shell)
============================================================================ */

#define TURTLE_LIST_DIRS  1
#define TURTLE_LIST_FILES 2
#define TURTLE_LIST_ALL   3

static inline int turtle_compare_screen_numbers(const void *a, const void *b) {
    const char *sa = *(const char *const *)a;
    const char *sb = *(const char *const *)b;
    unsigned long x = strtoul(sa, NULL, 10), y = strtoul(sb, NULL, 10);
    if (x != y) return x < y ? -1 : 1;
    return strcmp(sa, sb);
}

static inline int turtle_compare_text(const void *a, const void *b) {
    return strcmp(*(const char *const *)a, *(const char *const *)b);
}

static inline int turtle_all_digits(const char *s) {
    if (*s == '\0') return 0;
    for (; *s != '\0'; ++s) if (!isdigit((unsigned char)*s)) return 0;
    return 1;
}

static inline void turtle_free_list(char **list) {
    size_t i;
    if (list == NULL) return;
    for (i = 0U; list[i] != NULL; ++i) free(list[i]);
    free(list);
}

static inline size_t turtle_list_count(char *const *list) {
    size_t n = 0U;
    if (list == NULL) return 0U;
    while (list[n] != NULL) ++n;
    return n;
}

/* Lista path: kinds = TURTLE_LIST_DIRS/FILES/ALL; numeric_only = só nomes 0..999999999
   (ordenados numericamente). Retorna array terminado em NULL (libere com turtle_free_list),
   ou NULL em erro (errno = ENOENT se a pasta não existe). */
static inline char **turtle_list_dir(const char *path, int kinds, int numeric_only) {
    DIR *dir;
    struct dirent *entry;
    char **list = NULL;
    size_t count = 0U, cap = 0U;
    if (path == NULL) { errno = EINVAL; return NULL; }
    dir = opendir(path);
    if (dir == NULL) return NULL;
    while ((entry = readdir(dir)) != NULL) {
        const char *n = entry->d_name;
        char *full;
        struct stat st;
        int ok;
        if (n[0] == '.') continue;
        if (numeric_only && (!turtle_all_digits(n) || strlen(n) > 9U)) continue;
        full = turtle_join(path, n);
        if (full == NULL) goto fail;
        ok = stat(full, &st) == 0 &&
             ((S_ISDIR(st.st_mode) && (kinds & TURTLE_LIST_DIRS)) ||
              (S_ISREG(st.st_mode) && (kinds & TURTLE_LIST_FILES)));
        free(full);
        if (!ok) continue;
        if (count + 2U > cap) {
            size_t ncap = cap == 0U ? 8U : cap * 2U;
            char **grown = (char **)realloc(list, ncap * sizeof(char *));
            if (grown == NULL) goto fail;
            list = grown;
            cap = ncap;
        }
        list[count] = rabbit_strdup(n);
        if (list[count] == NULL) goto fail;
        ++count;
        list[count] = NULL;
    }
    closedir(dir);
    if (list == NULL) {
        list = (char **)malloc(sizeof(char *));
        if (list == NULL) return NULL;
        list[0] = NULL;
        return list;
    }
    if (count > 1U)
        qsort(list, count, sizeof(char *), numeric_only ? turtle_compare_screen_numbers : turtle_compare_text);
    return list;
fail:
    closedir(dir);
    turtle_free_list(list);
    errno = ENOMEM;
    return NULL;
}

/* Páginas: Screen/0, Screen/1, ... (só pastas numeradas, em ordem numérica). */
static inline char **turtle_scan_screens(const TurtlePaths *paths) {
    if (paths == NULL || paths->screens_dir == NULL) return NULL;
    return turtle_list_dir(paths->screens_dir, TURTLE_LIST_DIRS, 1);
}

static inline void turtle_free_screens(char **screens) { turtle_free_list(screens); }

/* ============================================================================
Screen Manager — Screen/N/{FrontEnd,BackEnd}
============================================================================ */

typedef struct TurtleScreen {
    int index;                 // número da pasta (Screen/N)
    char *name;                // "0", "1", "2"...
    char *dir;                 // Screen/N
    char *backend_path;        // Screen/N/BackEnd
    char *frontend_path;       // Screen/N/FrontEnd
    char *frontend_vulkan;     // Screen/N/FrontEnd/FrontEnd_Vulkan.txt   (schema de elementos)
    char *frontend_wayland;    // Screen/N/FrontEnd/FrontEnd_Wayland.txt  (handlers de eventos)
    char *style_path;          // Screen/N/FrontEnd/Style.txt
    char *shaders_dir;         // Screen/N/FrontEnd/shaders
    char *backend_bin;         // Screen/N/BackEnd/BackEnD.bin
    char *extras_bin;          // Screen/N/BackEnd/Extras.bin
    char *basic_bin;           // Screen/N/BackEnd/Basic.bin
} TurtleScreen;

typedef struct TurtleScreenManager {
    TurtleScreen **screens;
    size_t count;
    size_t capacity;
    int current_screen;        // POSIÇÃO no array (use turtle_screen_manager_current)
} TurtleScreenManager;

static inline void turtle_screen_destroy(TurtleScreen *s) {
    if (s == NULL) return;
    free(s->name); free(s->dir); free(s->backend_path); free(s->frontend_path);
    free(s->frontend_vulkan); free(s->frontend_wayland); free(s->style_path);
    free(s->shaders_dir); free(s->backend_bin); free(s->extras_bin); free(s->basic_bin);
    free(s);
}

static inline TurtleScreen *turtle_screen_create(const char *screens_dir, const char *name) {
    TurtleScreen *s;
    if (screens_dir == NULL || name == NULL) return NULL;
    s = (TurtleScreen *)calloc(1U, sizeof(TurtleScreen));
    if (s == NULL) return NULL;
    s->index = atoi(name);
    s->name = rabbit_strdup(name);
    s->dir = turtle_join(screens_dir, name);
    s->backend_path = s->dir ? turtle_join(s->dir, "BackEnd") : NULL;
    s->frontend_path = s->dir ? turtle_join(s->dir, "FrontEnd") : NULL;
    s->frontend_vulkan = s->frontend_path ? turtle_join(s->frontend_path, "FrontEnd_Vulkan.txt") : NULL;
    s->frontend_wayland = s->frontend_path ? turtle_join(s->frontend_path, "FrontEnd_Wayland.txt") : NULL;
    s->style_path = s->frontend_path ? turtle_join(s->frontend_path, "Style.txt") : NULL;
    s->shaders_dir = s->frontend_path ? turtle_join(s->frontend_path, "shaders") : NULL;
    s->backend_bin = s->backend_path ? turtle_join(s->backend_path, "BackEnD.bin") : NULL;
    s->extras_bin = s->backend_path ? turtle_join(s->backend_path, "Extras.bin") : NULL;
    s->basic_bin = s->backend_path ? turtle_join(s->backend_path, "Basic.bin") : NULL;
    if (!s->name || !s->dir || !s->backend_path || !s->frontend_path || !s->frontend_vulkan ||
        !s->frontend_wayland || !s->style_path || !s->shaders_dir || !s->backend_bin ||
        !s->extras_bin || !s->basic_bin) {
        turtle_screen_destroy(s);
        return NULL;
    }
    return s;
}

/* Página completa = tem FrontEnd/ e BackEnd/. */
static inline int turtle_screen_is_valid(const TurtleScreen *s) {
    return s != NULL && turtle_is_dir(s->frontend_path) && turtle_is_dir(s->backend_path);
}

/* Abrem as tabelas DataRabbit da página (arquivo exato; criam se faltar).
   O DataRabbit permite poucos bancos abertos ao mesmo tempo: feche com rabbit_close. */
static inline rabbit_array ****turtle_screen_open_vulkan(const TurtleScreen *s) {
    return s ? rabbit_open_file(s->frontend_vulkan) : NULL;
}
static inline rabbit_array ****turtle_screen_open_wayland(const TurtleScreen *s) {
    return s ? rabbit_open_file(s->frontend_wayland) : NULL;
}
static inline rabbit_array ****turtle_screen_open_style(const TurtleScreen *s) {
    return s ? rabbit_open_file(s->style_path) : NULL;
}

/* Arquivos de shaders da página (libere com turtle_free_list). */
static inline char **turtle_screen_list_shaders(const TurtleScreen *s) {
    return s ? turtle_list_dir(s->shaders_dir, TURTLE_LIST_FILES, 0) : NULL;
}

static inline void turtle_screen_manager_destroy(TurtleScreenManager *manager) {
    size_t i;
    if (manager == NULL) return;
    for (i = 0U; i < manager->count; ++i) turtle_screen_destroy(manager->screens[i]);
    free(manager->screens);
    manager->screens = NULL;
    manager->count = 0U;
    manager->capacity = 0U;
    manager->current_screen = 0;
}

static inline int turtle_screen_manager_init(TurtleScreenManager *manager, const TurtlePaths *paths) {
    char **names;
    size_t i;
    if (manager == NULL || paths == NULL) return -1;
    memset(manager, 0, sizeof(*manager));
    names = turtle_scan_screens(paths);
    if (names == NULL) return -1;
    for (i = 0U; names[i] != NULL; ++i) {
        TurtleScreen *screen = turtle_screen_create(paths->screens_dir, names[i]);
        if (screen == NULL) goto fail;
        if (manager->count >= manager->capacity) {
            size_t ncap = manager->capacity == 0U ? 4U : manager->capacity * 2U;
            TurtleScreen **grown = (TurtleScreen **)realloc(manager->screens, ncap * sizeof(TurtleScreen *));
            if (grown == NULL) { turtle_screen_destroy(screen); goto fail; }
            manager->screens = grown;
            manager->capacity = ncap;
        }
        manager->screens[manager->count++] = screen;
    }
    turtle_free_list(names);
    return 0;
fail:
    turtle_free_list(names);
    turtle_screen_manager_destroy(manager);
    return -1;
}

/* Posição no array da página Screen/<index>, ou -1. */
static inline int turtle_screen_manager_find(const TurtleScreenManager *manager, int index) {
    size_t i;
    if (manager == NULL) return -1;
    for (i = 0U; i < manager->count; ++i) if (manager->screens[i]->index == index) return (int)i;
    return -1;
}

/* Navega para a página Screen/<index> (número da PASTA, não a posição). */
static inline int turtle_screen_manager_navigate(TurtleScreenManager *manager, int index) {
    int pos = turtle_screen_manager_find(manager, index);
    if (pos < 0) return -1;
    manager->current_screen = pos;
    return 0;
}

static inline TurtleScreen *turtle_screen_manager_current(const TurtleScreenManager *manager) {
    if (manager == NULL || manager->current_screen < 0 ||
        (size_t)manager->current_screen >= manager->count) return NULL;
    return manager->screens[manager->current_screen];
}

/* Relê a pasta Screen/ (páginas novas/removidas) mantendo a página atual se ainda existir. */
static inline int turtle_screen_manager_reload(TurtleScreenManager *manager, const TurtlePaths *paths) {
    TurtleScreenManager fresh;
    const TurtleScreen *cur;
    int folder = -1, pos;
    if (manager == NULL || paths == NULL) return -1;
    cur = turtle_screen_manager_current(manager);
    if (cur != NULL) folder = cur->index;
    if (turtle_screen_manager_init(&fresh, paths) != 0) return -1;
    turtle_screen_manager_destroy(manager);
    *manager = fresh;
    if (folder >= 0 && (pos = turtle_screen_manager_find(manager, folder)) >= 0) manager->current_screen = pos;
    return 0;
}

/* ============================================================================
Filebox — pastas que funcionam como classes e objetos
Filebox/<Category>/<Subject>/Properties.txt   (DataRabbit: [chave][valor])
Filebox/<Category>/<Subject>/Models/<arquivos>
============================================================================ */

/* Propriedades (chave-valor) */
typedef struct FileboxProperty {
    char *key;        // ex: "vida", "mana"
    char *value;      // ex: "100", "50"
} FileboxProperty;

typedef struct FileboxPropertyList {
    FileboxProperty *items;
    size_t count;
    size_t capacity;
} FileboxPropertyList;

/* Comandos (funções executáveis) */
typedef int (*FileboxCommandFunc)(void *context, const char *args);

typedef struct FileboxCommand {
    char *name;              // ex: "atacar", "pular"
    FileboxCommandFunc func; // ponteiro para função
    char *description;       // descrição opcional
} FileboxCommand;

typedef struct FileboxCommandList {
    FileboxCommand *items;
    size_t count;
    size_t capacity;
} FileboxCommandList;

/* Subject (objeto: pasta com propriedades, Models e comandos) */
typedef struct FileboxSubject {
    char *name;                    // ex: "Hero", "Villain"
    FileboxPropertyList props;     // propriedades (chave-valor) — Properties.txt
    FileboxCommandList commands;   // comandos executáveis (só em memória)
    char **models;                 // nomes dos arquivos em Models/ (NULL-terminado) ou NULL
    void *user_data;               // dados personalizados (ex: ponteiro para struct do jogo)
} FileboxSubject;

/* Category (classe: pasta que agrupa subjects) */
typedef struct FileboxCategory {
    char *name;                    // ex: "Personagens", "Cenários"
    FileboxSubject **subjects;     // array de subjects
    size_t subject_count;
    size_t subject_capacity;
} FileboxCategory;

/* Filebox (top-level) */
typedef struct TurtleFilebox {
    char *name;                    // nome da pasta raiz
    char *root_dir;                // caminho da pasta Filebox
    FileboxCategory **categories;  // array de categorias
    size_t category_count;
    size_t category_capacity;
} TurtleFilebox;

#define TURTLE_FILEBOX_PROPERTIES_FILE "Properties.txt"
#define TURTLE_FILEBOX_MODELS_DIR      "Models"

/* ============================================================================
Funções de Property
============================================================================ */

static inline void filebox_property_list_init(FileboxPropertyList *list) {
    if (list == NULL) return;
    list->items = NULL;
    list->count = 0;
    list->capacity = 0;
}

static inline void filebox_property_list_destroy(FileboxPropertyList *list) {
    if (list == NULL) return;
    for (size_t i = 0; i < list->count; i++) {
        free(list->items[i].key);
        free(list->items[i].value);
    }
    free(list->items);
    list->items = NULL;
    list->count = 0;
    list->capacity = 0;
}

static inline int filebox_property_list_set(FileboxPropertyList *list, const char *key, const char *value) {
    if (list == NULL || key == NULL || value == NULL) return -1;
    
    // Verifica se já existe
    for (size_t i = 0; i < list->count; i++) {
        if (strcmp(list->items[i].key, key) == 0) {
            char *new_value = rabbit_strdup(value);
            if (new_value == NULL) return -1;
            free(list->items[i].value);
            list->items[i].value = new_value;
            return 0;
        }
    }
    
    // Adiciona novo
    if (list->count >= list->capacity) {
        size_t new_capacity = list->capacity == 0 ? 4 : list->capacity * 2;
        FileboxProperty *new_items = (FileboxProperty*)realloc(list->items, new_capacity * sizeof(FileboxProperty));
        if (new_items == NULL) return -1;
        list->items = new_items;
        list->capacity = new_capacity;
    }
    
    list->items[list->count].key = rabbit_strdup(key);
    list->items[list->count].value = rabbit_strdup(value);
    if (list->items[list->count].key == NULL || list->items[list->count].value == NULL) {
        free(list->items[list->count].key);
        free(list->items[list->count].value);
        return -1;
    }
    list->count++;
    return 0;
}

static inline const char* filebox_property_list_get(const FileboxPropertyList *list, const char *key) {
    if (list == NULL || key == NULL) return NULL;
    for (size_t i = 0; i < list->count; i++) {
        if (strcmp(list->items[i].key, key) == 0) {
            return list->items[i].value;
        }
    }
    return NULL;
}

/* ============================================================================
Funções de Command
============================================================================ */

static inline void filebox_command_list_init(FileboxCommandList *list) {
    if (list == NULL) return;
    list->items = NULL;
    list->count = 0;
    list->capacity = 0;
}

static inline void filebox_command_list_destroy(FileboxCommandList *list) {
    if (list == NULL) return;
    for (size_t i = 0; i < list->count; i++) {
        free(list->items[i].name);
        free(list->items[i].description);
    }
    free(list->items);
    list->items = NULL;
    list->count = 0;
    list->capacity = 0;
}

static inline int filebox_command_list_add(FileboxCommandList *list, const char *name, 
                                            FileboxCommandFunc func, const char *description) {
    if (list == NULL || name == NULL || func == NULL) return -1;
    
    if (list->count >= list->capacity) {
        size_t new_capacity = list->capacity == 0 ? 4 : list->capacity * 2;
        FileboxCommand *new_items = (FileboxCommand*)realloc(list->items, new_capacity * sizeof(FileboxCommand));
        if (new_items == NULL) return -1;
        list->items = new_items;
        list->capacity = new_capacity;
    }
    
    list->items[list->count].name = rabbit_strdup(name);
    list->items[list->count].func = func;
    list->items[list->count].description = description ? rabbit_strdup(description) : NULL;
    
    if (list->items[list->count].name == NULL) {
        free(list->items[list->count].description);
        return -1;
    }
    list->count++;
    return 0;
}

static inline FileboxCommandFunc filebox_command_list_get(const FileboxCommandList *list, const char *name) {
    if (list == NULL || name == NULL) return NULL;
    for (size_t i = 0; i < list->count; i++) {
        if (strcmp(list->items[i].name, name) == 0) {
            return list->items[i].func;
        }
    }
    return NULL;
}

static inline int filebox_command_list_execute(const FileboxCommandList *list, const char *name, 
                                                void *context, const char *args) {
    FileboxCommandFunc func = filebox_command_list_get(list, name);
    if (func == NULL) return -1;
    return func(context, args);
}

/* ============================================================================
Funções de Subject
============================================================================ */

static inline FileboxSubject* filebox_subject_create(const char *name) {
    FileboxSubject *subject;
    if (!turtle_name_is_safe(name)) return NULL;
    subject = (FileboxSubject*)calloc(1U, sizeof(FileboxSubject));
    if (subject == NULL) return NULL;
    subject->name = rabbit_strdup(name);
    if (subject->name == NULL) { free(subject); return NULL; }
    filebox_property_list_init(&subject->props);
    filebox_command_list_init(&subject->commands);
    return subject;
}

static inline void filebox_subject_destroy(FileboxSubject *subject) {
    if (subject == NULL) return;
    free(subject->name);
    filebox_property_list_destroy(&subject->props);
    filebox_command_list_destroy(&subject->commands);
    turtle_free_list(subject->models);
    free(subject);
}

static inline int filebox_subject_set_property(FileboxSubject *subject, const char *key, const char *value) {
    if (subject == NULL) return -1;
    return filebox_property_list_set(&subject->props, key, value);
}

static inline const char* filebox_subject_get_property(const FileboxSubject *subject, const char *key) {
    if (subject == NULL) return NULL;
    return filebox_property_list_get(&subject->props, key);
}

static inline int filebox_subject_add_command(FileboxSubject *subject, const char *name,
                                               FileboxCommandFunc func, const char *description) {
    if (subject == NULL) return -1;
    return filebox_command_list_add(&subject->commands, name, func, description);
}

static inline int filebox_subject_execute_command(const FileboxSubject *subject, const char *name,
                                                   const char *args) {
    if (subject == NULL) return -1;
    return filebox_command_list_execute(&subject->commands, name, subject->user_data, args);
}

static inline size_t filebox_subject_model_count(const FileboxSubject *subject) {
    return subject ? turtle_list_count(subject->models) : 0U;
}

static inline int filebox_subject_has_model(const FileboxSubject *subject, const char *model) {
    size_t i;
    if (subject == NULL || model == NULL || subject->models == NULL) return 0;
    for (i = 0U; subject->models[i] != NULL; ++i) if (strcmp(subject->models[i], model) == 0) return 1;
    return 0;
}

/* Relê Models/ do disco. Pasta inexistente = nenhum model. */
static inline int filebox_subject_refresh_models(FileboxSubject *subject, const char *models_dir) {
    char **fresh;
    if (subject == NULL || models_dir == NULL) return -1;
    errno = 0;
    fresh = turtle_list_dir(models_dir, TURTLE_LIST_FILES, 0);
    if (fresh == NULL) {
        if (errno != ENOENT && errno != ENOTDIR) return -1;
        fresh = (char **)malloc(sizeof(char *));
        if (fresh == NULL) return -1;
        fresh[0] = NULL;
    }
    turtle_free_list(subject->models);
    subject->models = fresh;
    return 0;
}

/* Properties.txt -> propriedades (cada linha: [chave][valor]). */
static inline int filebox_subject_load_properties(FileboxSubject *subject, const char *path) {
    rabbit_array ***g;
    size_t rows, i;
    if (subject == NULL || path == NULL) return -1;
    g = rabbit_load_path(path);
    if (g == NULL) return -1;
    rows = rabbit_grid_rows(g);
    for (i = 0U; i < rows; ++i) {
        const char *key = rabbit_grid_get_value(g, i, 0U);
        const char *value = rabbit_grid_get_value(g, i, 1U);
        if (key == NULL || value == NULL) continue;
        if (filebox_subject_set_property(subject, key, value) != 0) { rabbit_free_grid(g); return -1; }
    }
    rabbit_free_grid(g);
    return 0;
}

/* propriedades -> Properties.txt (gravação atômica do DataRabbit). */
static inline int filebox_subject_save_properties(const FileboxSubject *subject, const char *path) {
    rabbit_array ***g;
    size_t k;
    int rc;
    if (subject == NULL || path == NULL) return -1;
    g = rabbit_alloc_grid();
    if (g == NULL) return -1;
    for (k = 0U; k < subject->props.count; ++k) {
        const char *row[2];
        row[0] = subject->props.items[k].key;
        row[1] = subject->props.items[k].value;
        if (rabbit_grid_append_row(&g, row, 2U) != 0) { rabbit_free_grid(g); return -1; }
    }
    rc = rabbit_save_grid_to_file(g, path);
    rabbit_free_grid(g);
    return rc;
}

/* ============================================================================
Funções de Category
============================================================================ */

static inline FileboxCategory* filebox_category_create(const char *name) {
    FileboxCategory *category;
    if (!turtle_name_is_safe(name)) return NULL;
    category = (FileboxCategory*)calloc(1U, sizeof(FileboxCategory));
    if (category == NULL) return NULL;
    category->name = rabbit_strdup(name);
    if (category->name == NULL) { free(category); return NULL; }
    return category;
}

static inline void filebox_category_destroy(FileboxCategory *category) {
    size_t i;
    if (category == NULL) return;
    free(category->name);
    for (i = 0U; i < category->subject_count; i++) filebox_subject_destroy(category->subjects[i]);
    free(category->subjects);
    free(category);
}

static inline FileboxSubject* filebox_category_get_subject(const FileboxCategory *category, const char *name) {
    size_t i;
    if (category == NULL || name == NULL) return NULL;
    for (i = 0U; i < category->subject_count; i++)
        if (strcmp(category->subjects[i]->name, name) == 0) return category->subjects[i];
    return NULL;
}

/* Devolve o subject existente ou cria. NULL se o nome não for seguro ou faltar memória. */
static inline FileboxSubject* filebox_category_add_subject(FileboxCategory *category, const char *name) {
    FileboxSubject *subject;
    if (category == NULL || name == NULL) return NULL;
    subject = filebox_category_get_subject(category, name);
    if (subject != NULL) return subject;
    subject = filebox_subject_create(name);
    if (subject == NULL) return NULL;
    if (category->subject_count >= category->subject_capacity) {
        size_t ncap = category->subject_capacity == 0U ? 4U : category->subject_capacity * 2U;
        FileboxSubject **grown = (FileboxSubject**)realloc(category->subjects, ncap * sizeof(FileboxSubject*));
        if (grown == NULL) { filebox_subject_destroy(subject); return NULL; }
        category->subjects = grown;
        category->subject_capacity = ncap;
    }
    category->subjects[category->subject_count++] = subject;
    return subject;
}

/* ============================================================================
Funções de Filebox
============================================================================ */

/* root_dir = caminho da pasta Filebox (ex.: paths.filebox_dir). Não toca no disco. */
static inline TurtleFilebox* turtle_filebox_create(const char *root_dir) {
    TurtleFilebox *fb;
    const char *base;
    size_t len;
    if (root_dir == NULL || root_dir[0] == '\0') return NULL;
    fb = (TurtleFilebox*)calloc(1U, sizeof(TurtleFilebox));
    if (fb == NULL) return NULL;
    fb->root_dir = rabbit_strdup(root_dir);
    len = strlen(root_dir);
    while (len > 1U && root_dir[len - 1U] == '/') --len;
    base = root_dir + len;
    while (base > root_dir && base[-1] != '/') --base;
    fb->name = (char*)malloc(len - (size_t)(base - root_dir) + 1U);
    if (fb->root_dir == NULL || fb->name == NULL) { free(fb->root_dir); free(fb->name); free(fb); return NULL; }
    memcpy(fb->name, base, len - (size_t)(base - root_dir));
    fb->name[len - (size_t)(base - root_dir)] = '\0';
    return fb;
}

static inline void turtle_filebox_destroy(TurtleFilebox *fb) {
    size_t i;
    if (fb == NULL) return;
    free(fb->name);
    free(fb->root_dir);
    for (i = 0U; i < fb->category_count; i++) filebox_category_destroy(fb->categories[i]);
    free(fb->categories);
    free(fb);
}

static inline FileboxCategory* filebox_get_category(const TurtleFilebox *fb, const char *name) {
    size_t i;
    if (fb == NULL || name == NULL) return NULL;
    for (i = 0U; i < fb->category_count; i++)
        if (strcmp(fb->categories[i]->name, name) == 0) return fb->categories[i];
    return NULL;
}

static inline FileboxCategory* filebox_add_category(TurtleFilebox *fb, const char *name) {
    FileboxCategory *category;
    if (fb == NULL || name == NULL) return NULL;
    category = filebox_get_category(fb, name);
    if (category != NULL) return category;
    category = filebox_category_create(name);
    if (category == NULL) return NULL;
    if (fb->category_count >= fb->category_capacity) {
        size_t ncap = fb->category_capacity == 0U ? 4U : fb->category_capacity * 2U;
        FileboxCategory **grown = (FileboxCategory**)realloc(fb->categories, ncap * sizeof(FileboxCategory*));
        if (grown == NULL) { filebox_category_destroy(category); return NULL; }
        fb->categories = grown;
        fb->category_capacity = ncap;
    }
    fb->categories[fb->category_count++] = category;
    return category;
}

/* Filebox/<cat>/<subj>  (malloc; NULL se algum nome for inseguro) */
static inline char *turtle_filebox_subject_dir(const TurtleFilebox *fb, const char *category, const char *subject) {
    char *tmp, *res;
    if (fb == NULL || !turtle_name_is_safe(category) || !turtle_name_is_safe(subject)) return NULL;
    tmp = turtle_join(fb->root_dir, category);
    if (tmp == NULL) return NULL;
    res = turtle_join(tmp, subject);
    free(tmp);
    return res;
}

/* Filebox/<cat>/<subj>/Models/<model>  — só se o arquivo existir (malloc). */
static inline char *turtle_filebox_model_path(const TurtleFilebox *fb, const char *category,
                                               const char *subject, const char *model) {
    char *sd, *md, *path;
    if (!turtle_name_is_safe(model)) return NULL;
    sd = turtle_filebox_subject_dir(fb, category, subject);
    if (sd == NULL) return NULL;
    md = turtle_join(sd, TURTLE_FILEBOX_MODELS_DIR);
    free(sd);
    if (md == NULL) return NULL;
    path = turtle_join(md, model);
    free(md);
    if (path == NULL) return NULL;
    if (!turtle_is_file(path)) { free(path); return NULL; }
    return path;
}

/* Abre um Model pelo nome lógico (categoria/objeto/arquivo), sem montar caminho Linux. */
static inline FILE *turtle_filebox_model_open(const TurtleFilebox *fb, const char *category,
                                               const char *subject, const char *model, const char *mode) {
    char *path = turtle_filebox_model_path(fb, category, subject, model);
    FILE *f;
    if (path == NULL) return NULL;
    f = fopen(path, mode != NULL ? mode : "rb");
    free(path);
    return f;
}

/* Grava (ou substitui) um Model e o registra na memória. Cria pastas que faltarem. */
static inline int turtle_filebox_model_add(TurtleFilebox *fb, const char *category, const char *subject,
                                            const char *model, const void *data, size_t size) {
    FileboxCategory *cat;
    FileboxSubject *subj;
    char *sd, *md = NULL, *path = NULL, *tmp = NULL;
    FILE *f;
    int ok = 0, rc = -1;
    if (fb == NULL || !turtle_name_is_safe(model) || (data == NULL && size > 0U)) return -1;
    cat = filebox_add_category(fb, category);
    if (cat == NULL) return -1;
    subj = filebox_category_add_subject(cat, subject);
    if (subj == NULL) return -1;
    sd = turtle_filebox_subject_dir(fb, category, subject);
    if (sd == NULL) return -1;
    md = turtle_join(sd, TURTLE_FILEBOX_MODELS_DIR);
    free(sd);
    if (md == NULL || turtle_mkdir_p(md) != 0) goto done;
    path = turtle_join(md, model);
    if (path == NULL) goto done;
    tmp = (char*)malloc(strlen(path) + 6U);
    if (tmp == NULL) goto done;
    sprintf(tmp, "%s.part", path);
    f = fopen(tmp, "wb");
    if (f == NULL) goto done;
    ok = (size == 0U || fwrite(data, 1U, size, f) == size) && fflush(f) == 0 && !ferror(f);
    if (fclose(f) != 0) ok = 0;
    if (!ok || rename(tmp, path) != 0) { remove(tmp); goto done; }
    rc = filebox_subject_refresh_models(subj, md);
done:
    free(md); free(path); free(tmp);
    return rc;
}

/* ============================================================================
Persistência (disco + DataRabbit)
============================================================================ */

/* Salva: cria Filebox/<Cat>/<Subj>/Models/ e grava Properties.txt de cada subject. */
static inline int turtle_filebox_save(const TurtleFilebox *fb) {
    size_t i, j;
    if (fb == NULL) return -1;
    for (i = 0U; i < fb->category_count; i++) {
        FileboxCategory *cat = fb->categories[i];
        for (j = 0U; j < cat->subject_count; j++) {
            FileboxSubject *subj = cat->subjects[j];
            char *sd = turtle_filebox_subject_dir(fb, cat->name, subj->name);
            char *md, *pp;
            int rc = 0;
            if (sd == NULL) return -1;
            md = turtle_join(sd, TURTLE_FILEBOX_MODELS_DIR);
            pp = turtle_join(sd, TURTLE_FILEBOX_PROPERTIES_FILE);
            free(sd);
            if (md == NULL || pp == NULL || turtle_mkdir_p(md) != 0) rc = -1;
            else if (subj->props.count > 0U) rc = filebox_subject_save_properties(subj, pp);
            free(md); free(pp);
            if (rc != 0) return -1;
        }
    }
    return 0;
}

/* Carrega lendo as pastas: Category/Subject/Models + Properties.txt.
   Pasta Filebox inexistente = vazio (retorna 0). Mescla com o que já está na memória. */
static inline int turtle_filebox_load(TurtleFilebox *fb) {
    char **cats, **subs;
    size_t i, j;
    int rc = 0;
    if (fb == NULL) return -1;
    errno = 0;
    cats = turtle_list_dir(fb->root_dir, TURTLE_LIST_DIRS, 0);
    if (cats == NULL) return (errno == ENOENT || errno == ENOTDIR) ? 0 : -1;
    for (i = 0U; cats[i] != NULL && rc == 0; ++i) {
        FileboxCategory *cat;
        char *cdir;
        if (!turtle_name_is_safe(cats[i])) continue;
        cat = filebox_add_category(fb, cats[i]);
        cdir = turtle_join(fb->root_dir, cats[i]);
        if (cat == NULL || cdir == NULL) { free(cdir); rc = -1; break; }
        subs = turtle_list_dir(cdir, TURTLE_LIST_DIRS, 0);
        free(cdir);
        if (subs == NULL) { rc = -1; break; }
        for (j = 0U; subs[j] != NULL && rc == 0; ++j) {
            FileboxSubject *subj;
            char *sd, *md, *pp;
            if (!turtle_name_is_safe(subs[j])) continue;
            subj = filebox_category_add_subject(cat, subs[j]);
            sd = turtle_filebox_subject_dir(fb, cat->name, subs[j]);
            if (subj == NULL || sd == NULL) { free(sd); rc = -1; break; }
            md = turtle_join(sd, TURTLE_FILEBOX_MODELS_DIR);
            pp = turtle_join(sd, TURTLE_FILEBOX_PROPERTIES_FILE);
            free(sd);
            if (md == NULL || pp == NULL) rc = -1;
            else {
                if (filebox_subject_refresh_models(subj, md) != 0) rc = -1;
                if (rc == 0 && turtle_is_file(pp) && filebox_subject_load_properties(subj, pp) != 0) rc = -1;
            }
            free(md); free(pp);
        }
        turtle_free_list(subs);
    }
    turtle_free_list(cats);
    return rc;
}

/* ============================================================================
Inicialização completa
============================================================================ */

typedef struct TurtleBackend {
    TurtlePaths paths;
    TurtleScreenManager screen_manager;
    TurtleFilebox *filebox;
    rabbit_array ****config_db;    // Libraries/BackEnd/config.txt (DataRabbit)
} TurtleBackend;

static inline void turtle_destroy(TurtleBackend *backend) {
    if (backend == NULL) return;
    turtle_filebox_destroy(backend->filebox);
    if (backend->config_db != NULL) rabbit_close(backend->config_db);
    turtle_screen_manager_destroy(&backend->screen_manager);
    turtle_paths_destroy(&backend->paths);
    backend->filebox = NULL;
    backend->config_db = NULL;
}

/* Inicializa com um root explícito (pasta que contém Screen/ e Filebox/). */
static inline int turtle_init_root(TurtleBackend *backend, const char *root) {
    if (backend == NULL) return -1;
    memset(backend, 0, sizeof(*backend));
    if (turtle_paths_init_root(&backend->paths, root) != 0) return -1;
    if (turtle_screen_manager_init(&backend->screen_manager, &backend->paths) != 0) goto fail;
    backend->config_db = rabbit_open_file(backend->paths.config_path);
    if (backend->config_db == NULL) goto fail;
    backend->filebox = turtle_filebox_create(backend->paths.filebox_dir);
    if (backend->filebox == NULL) goto fail;
    if (turtle_filebox_load(backend->filebox) != 0) goto fail;
    return 0;
fail:
    turtle_destroy(backend);
    return -1;
}

/* Descobre o root sozinho (TURTLE_ROOT, pasta do executável ou acima). */
static inline int turtle_init(TurtleBackend *backend) {
    char *root;
    int rc;
    if (backend == NULL) return -1;
    root = turtle_discover_root();
    if (root == NULL) return -1;
    rc = turtle_init_root(backend, root);
    free(root);
    return rc;
}

/* ============================================================================
Exemplo de uso
============================================================================ */

/*
int hero_atacar(void *context, const char *args) {
    FileboxSubject *hero = (FileboxSubject*)context;
    printf("Hero atacando! Vida: %s\n", filebox_subject_get_property(hero, "vida"));
    return 0;
}

int main(void) {
    TurtleBackend backend;
    if (turtle_init(&backend) != 0) { printf("Erro ao inicializar\n"); return 1; }

    // Páginas (Screen/0, Screen/1, ...)
    for (size_t i = 0; i < backend.screen_manager.count; i++)
        printf("página %s\n", backend.screen_manager.screens[i]->name);
    turtle_screen_manager_navigate(&backend.screen_manager, 1);          // vai para Screen/1
    TurtleScreen *tela = turtle_screen_manager_current(&backend.screen_manager);
    rabbit_array ****style = turtle_screen_open_style(tela);             // Screen/1/FrontEnd/Style.txt
    rabbit_set(style, 0, 0, "cor"); rabbit_set(style, 0, 1, "#fff");
    rabbit_save_here(style); rabbit_close(style);

    // Filebox: Category (classe) / Subject (objeto) / Models (arquivos)
    TurtleFilebox *fb = backend.filebox;
    FileboxCategory *pers = filebox_add_category(fb, "Personagens");
    FileboxSubject *hero = filebox_category_add_subject(pers, "Hero");
    filebox_subject_set_property(hero, "vida", "100");
    filebox_subject_add_command(hero, "atacar", hero_atacar, "Ataca o inimigo");
    turtle_filebox_model_add(fb, "Personagens", "Hero", "hero.png", bytes, tamanho);
    turtle_filebox_save(fb);                                             // grava Properties.txt

    FILE *f = turtle_filebox_model_open(fb, "Personagens", "Hero", "hero.png", "rb");
    if (f) fclose(f);
    filebox_subject_execute_command(hero, "atacar", NULL);

    turtle_destroy(&backend);
    return 0;
}
*/

#ifdef __cplusplus
}
#endif

#endif /* TURTLE_BACKEND_H */
