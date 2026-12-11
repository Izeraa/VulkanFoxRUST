//	###################################################################
/*
🐢 Turtle.h — Terminal + pastas da Screen e do Filebox
═══════════════════════════════════════════════════════════════════════
O Turtle conversa com o TERMINAL para criar e listar as pastas do projeto:

    Screen/N/FrontEnd/shaders/      ← interface da página N
    Screen/N/BackEnd/               ← dados da página N
    Filebox/Categoria/Subject/Models/ + Properties.txt

DUAS FORMAS DE MANDAR UM COMANDO AO TERMINAL
    eh_send_command()   passa o texto pelo SHELL (system). Igual ao helper
                        original. Use SÓ com texto escrito por você: um nome
                        vindo de fora, como "x; rm -rf ~", seria EXECUTADO.
    turtle_term_run()   NÃO usa shell: roda o programa direto (fork+execvp)
                        com uma lista de argumentos. Cada argumento chega
                        inteiro ao comando, então não existe injeção.
                        Tudo neste módulo usa esta forma.

CÓDIGOS DE RETORNO das operações de pasta
     0  feito
     1  recusado de propósito (ex.: a Screen já existe — nada foi alterado)
    -1  erro (mensagem em stderr, no estilo "[turtle] ...")

REGRA #1 — nada aqui chama exit() ou abort(): falha vira código + aviso.

Este é um .c de verdade (compile Turtle.c junto): os símbolos são exportados
e o estado não é duplicado por arquivo. Convive com TurtleBackend.h.
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

#ifndef TURTLE_H
#define TURTLE_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

#define TURTLE_VERSION "1.0"
#define TURTLE_ABI_VERSION 1

/* Versão do contrato binário usado pelo carregador da Hamster. */
unsigned turtle_abi_version(void);

/* ---------------------------------------------------------------------
   📩 Terminal
   --------------------------------------------------------------------- */

/* Destino do comando (mantido como no helper original). */
typedef enum {
    TERMINAL
} eh_destination;

/* Envia um comando ao terminal PELO SHELL (system). Devolve o código de saída
   do comando, 128+sinal se foi morto por sinal, ou -1 em erro. */
int eh_send_command(const char *command, eh_destination destination);

/* Roda um programa SEM shell. argv[0] é o programa (procurado no PATH) e a
   lista termina em NULL. Mesmo retorno de eh_send_command; 127 = não achou. */
int turtle_term_run(const char *const argv[]);

/* 1 se o nome serve para uma pasta/arquivo simples: 1..255 bytes, sem '/',
   sem '\', não é "." nem "..", não começa com '-', sem caracteres de controle,
   sem espaço no começo/fim e UTF-8 válido. */
int turtle_term_valid_name(const char *name);

/* mkdir -p, touch e cp -a pelo terminal (sem shell). 0 = ok, -1 = erro. */
int turtle_term_mkdir_p(const char *path);
int turtle_term_touch(const char *path);
int turtle_term_copy_tree(const char *src, const char *dst);

/* ---------------------------------------------------------------------
   📄 Screen — root/Screen/N/{FrontEnd/shaders, BackEnd}
   --------------------------------------------------------------------- */

/* Próximo número livre (maior existente + 1; 0 se não há nenhuma), ou -1. */
int turtle_screen_next(const char *root);

/* Cria Screen/<index>. index < 0 = próximo livre. from >= 0 clona essa Screen
   (cp -a); from < 0 cria só o esqueleto de pastas. Recusa (1) se já existir. */
int turtle_screen_add(const char *root, int index, int from);

/* Lista as Screens e diz se cada uma está completa. */
int turtle_screen_list(const char *root);

/* ---------------------------------------------------------------------
   📦 Filebox — root/Filebox/Categoria/Subject/{Models/, Properties.txt}
   --------------------------------------------------------------------- */

/* Cria a Categoria e, se subject != NULL, o Subject com Models/ e
   Properties.txt. Pode ser repetido: o que já existe é mantido. */
int turtle_filebox_add(const char *root, const char *category, const char *subject);

/* Mostra Categoria > Subject (quantidade de modelos). */
int turtle_filebox_list(const char *root);

#ifdef __cplusplus
}
#endif

#endif /* TURTLE_H */
