//	###################################################################
/*
🐢 TurtleCLI.c — o Turtle usado direto pelo terminal

COMPILAR (na raiz do projeto):
    gcc -std=c11 -Wall -Wextra -O2 Turtle.c TurtleCLI.c -o turtle

USO:
    turtle [-r PASTA] <comando>

    screen add [N] [--from M]    cria Screen/N (N omitido = próximo livre);
                                 --from M clona a Screen/M
    screen list                  lista as Screens
    filebox add CATEGORIA [SUBJECT]
    filebox list
    run -- PROGRAMA [ARGS...]    roda no terminal SEM shell
    sh "texto do comando"        roda PELO shell (só texto confiável!)
    help | version

A pasta raiz (a que contém Screen/ e Filebox/) é, nesta ordem:
    -r PASTA   →   variável TURTLE_ROOT   →   pasta atual

CÓDIGOS DE SAÍDA:  0 feito   1 recusado ou erro   2 uso errado
*/
//	###################################################################

#include "TurtleBackend.h"

#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void usage(FILE *out) {
    fputs(
"🐢 turtle " TURTLE_VERSION " — pastas da Screen e do Filebox pelo terminal\n"
"\n"
"uso: turtle [-r PASTA] <comando>\n"
"\n"
"  screen add [N] [--from M]       cria Screen/N (sem N = próximo livre)\n"
"  screen list                     lista as Screens\n"
"  filebox add CATEGORIA [SUBJECT] cria Categoria e, se dado, o Subject\n"
"  filebox list                    mostra Categoria > Subject\n"
"  run -- PROGRAMA [ARGS...]       roda no terminal, sem shell\n"
"  sh \"comando\"                    roda pelo shell (só texto confiável)\n"
"  help | version\n"
"\n"
"raiz: -r PASTA, senão a variável TURTLE_ROOT, senão a pasta atual\n",
        out);
}

/* Número inteiro estrito 0..999999; -1 se inválido. */
static int parse_num(const char *s) {
    char *end = NULL;
    long v;
    if (s == NULL || s[0] == '\0') return -1;
    errno = 0;
    v = strtol(s, &end, 10);
    if (errno != 0 || end == s || *end != '\0' || v < 0 || v > 999999L) return -1;
    return (int)v;
}

static int to_exit(int rc) { return rc == 0 ? 0 : 1; }

int main(int argc, char **argv) {
    const char *root = NULL;
    const char *cmd, *sub;
    int i = 1;

    /* opções antes do comando */
    while (i < argc && argv[i][0] == '-') {
        if (strcmp(argv[i], "-r") == 0 || strcmp(argv[i], "--root") == 0) {
            if (i + 1 >= argc) { fprintf(stderr, "[turtle] ❌ %s pede uma pasta\n", argv[i]); return 2; }
            root = argv[i + 1];
            i += 2;
        } else if (strcmp(argv[i], "-h") == 0 || strcmp(argv[i], "--help") == 0) {
            usage(stdout); return 0;
        } else if (strcmp(argv[i], "--version") == 0) {
            puts("turtle " TURTLE_VERSION); return 0;
        } else {
            fprintf(stderr, "[turtle] ❌ opção desconhecida: %s\n\n", argv[i]);
            usage(stderr); return 2;
        }
    }
    if (i >= argc) { usage(stderr); return 2; }

    if (root == NULL) {
        const char *env = getenv("TURTLE_ROOT");
        root = (env != NULL && env[0] != '\0') ? env : ".";
    }

    cmd = argv[i++];

    if (strcmp(cmd, "help") == 0)    { usage(stdout); return 0; }
    if (strcmp(cmd, "version") == 0) { puts("turtle " TURTLE_VERSION); return 0; }

    /* ---- run -- programa args... (sem shell) ---- */
    if (strcmp(cmd, "run") == 0) {
        int rc;
        if (i < argc && strcmp(argv[i], "--") == 0) i++;
        if (i >= argc) { fprintf(stderr, "[turtle] ❌ run precisa de um programa\n"); return 2; }
        rc = turtle_term_run((const char *const *)&argv[i]);
        return rc < 0 ? 1 : rc;
    }

    /* ---- sh "texto" (pelo shell) ---- */
    if (strcmp(cmd, "sh") == 0) {
        int rc;
        if (i + 1 != argc) { fprintf(stderr, "[turtle] ❌ uso: turtle sh \"comando entre aspas\"\n"); return 2; }
        fprintf(stderr, "[turtle] ⚠️  'sh' passa o texto pelo shell: use só texto de confiança\n");
        rc = eh_send_command(argv[i], TERMINAL);
        return rc < 0 ? 1 : rc;
    }

    if (i >= argc) { fprintf(stderr, "[turtle] ❌ '%s' precisa de um subcomando\n\n", cmd); usage(stderr); return 2; }
    sub = argv[i++];

    /* ---- screen ---- */
    if (strcmp(cmd, "screen") == 0) {
        if (strcmp(sub, "list") == 0) {
            if (i != argc) { usage(stderr); return 2; }
            return to_exit(turtle_screen_list(root));
        }
        if (strcmp(sub, "add") == 0) {
            int index = -1, from = -1;
            while (i < argc) {
                if (strcmp(argv[i], "--from") == 0) {
                    if (i + 1 >= argc || (from = parse_num(argv[i + 1])) < 0) {
                        fprintf(stderr, "[turtle] ❌ --from pede um número de 0 a 999999\n"); return 2;
                    }
                    i += 2;
                } else if (index < 0 && argv[i][0] != '-') {
                    if ((index = parse_num(argv[i])) < 0) {
                        fprintf(stderr, "[turtle] ❌ número de Screen inválido: %s\n", argv[i]); return 2;
                    }
                    i++;
                } else {
                    fprintf(stderr, "[turtle] ❌ argumento inesperado: %s\n", argv[i]); return 2;
                }
            }
            return to_exit(turtle_screen_add(root, index, from));
        }
    }

    /* ---- filebox ---- */
    if (strcmp(cmd, "filebox") == 0) {
        if (strcmp(sub, "list") == 0) {
            if (i != argc) { usage(stderr); return 2; }
            return to_exit(turtle_filebox_list(root));
        }
        if (strcmp(sub, "add") == 0) {
            if (i >= argc || i + 2 < argc) {
                fprintf(stderr, "[turtle] ❌ uso: turtle filebox add CATEGORIA [SUBJECT]\n"); return 2;
            }
            return to_exit(turtle_filebox_add(root, argv[i], (i + 1 < argc) ? argv[i + 1] : NULL));
        }
    }

    fprintf(stderr, "[turtle] ❌ comando desconhecido: %s %s\n\n", cmd, sub);
    usage(stderr);
    return 2;
}
