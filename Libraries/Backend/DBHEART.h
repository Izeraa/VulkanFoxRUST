/*
============================================================================
  DBHEART — Baseada C and C++ programming language library for Linux
            with syntax equals JavaScript
============================================================================
  Mais próximo do estilo JS sem perder compatibilidade com C.
  📚 👩‍🏫  🗃️ 👩‍🏫 🚧 🗿       // < 🎏 />
  📚 > Funções EXTRAS
  // < 📟 >      // < 🖼️ >
  // 🖼️ SVG
  C++  🐰 datarabbit.h
  [] [ objectdynamic json ]
============================================================================
*/
#ifndef DBHEART_H
#define DBHEART_H

#ifndef _POSIX_C_SOURCE
 #define _POSIX_C_SOURCE 200809L
#endif

// < 👩‍🏫 > BLIBIOTECAS
    #include <stdio.h>
    #include <string.h>
    #include <stdlib.h>      // Linux : Para a função system()
    #include <stddef.h>
    #include <stdint.h>
    #include <stdarg.h>
    #include <limits.h>
    #include <math.h>
    #include <errno.h>
    #include <dirent.h>
    #include <sys/stat.h>
    #include <sys/types.h>
    #include <sys/wait.h>    // Linux : Para WIFEXITED() e WEXITSTATUS()
    #include <unistd.h>
    #include "DataRabbit.h"  // < 🐰 > Datarabbit library
// < 👩‍🏫/ > BLIBIOTECAS




// < 📩 — 🐧 >

// eh_send_command() : Envia Um Comando Para o Terminal
typedef enum {
    TERMINAL
} eh_destination;

static inline int eh_send_command(const char *command, eh_destination destination) {
    int status;
    if (command == NULL || destination != TERMINAL) { return -1; }
    status = system(command);
    if (status == -1) { return -1; }
    if (WIFEXITED(status)) { return WEXITSTATUS(status); }
    if (WIFSIGNALED(status)) { return 128 + WTERMSIG(status); }
    return -1;
}

// < 📩 — 🐧/ >




// < 🎏 > API WRAPPER — Integração DataRabbit <-> DBHEART
    /*
       Cria uma camada de alto nível sobre o DataRabbit usando as funções
       rabbit_* já existentes. Quando `name` é NULL ou vazio, cria uma
       tabela temporária chamada "DbHeart" (arquivo: datarabbit+DbHeart.txt).
    */
    #ifndef DBHEART_DATABASE_WRAPPER_DEFINED
    #define DBHEART_DATABASE_WRAPPER_DEFINED

    typedef struct datarabbit_database {
        rabbit_array ****handle;   // ponteiro para o grid (permite realloc)
        rabbit_array *name;        // nome do banco
        int is_temporary;          // 1 se for a tabela temporária DbHeart
    } datarabbit_database;

    /* Inicializa o database. Se name for NULL/vazio, usa "DbHeart" (temporário). */
    static inline int datarabbit_database_init(datarabbit_database *db, const char *name) {
        const char *db_name;
        if (db == NULL) return -1;
        db->handle = NULL;
        db->name = NULL;
        db->is_temporary = 0;

        if (name == NULL || name[0] == '\0') {
            db_name = "DbHeart";
            db->is_temporary = 1;
        } else {
            db_name = name;
        }

        db->name = rabbit_strdup(db_name);
        if (db->name == NULL) return -1;

        db->handle = rabbit_open(db_name);
        if (db->handle == NULL) {
            free(db->name);
            db->name = NULL;
            return -1;
        }
        return 0;
    }

    /* Carrega o database (rabbit_open já carrega, então é um placeholder). */
    static inline int datarabbit_database_load(datarabbit_database *db) {
        if (db == NULL || db->handle == NULL) return -1;
        return 0;
    }

    /* Salva o database no arquivo. */
    static inline int datarabbit_database_save(datarabbit_database *db) {
        if (db == NULL || db->handle == NULL || db->name == NULL) return -1;
        return rabbit_save(db->handle, db->name);
    }

    /* Libera o database. */
    static inline void datarabbit_database_free(datarabbit_database *db) {
        if (db == NULL) return;
        if (db->handle != NULL) {
            rabbit_close(db->handle);
            db->handle = NULL;
        }
        if (db->name != NULL) {
            free(db->name);
            db->name = NULL;
        }
        db->is_temporary = 0;
    }

    /* Define uma linha inteira no grid (usa rabbit_set internamente). */
    static inline int datarabbit_table_set_row(rabbit_array ****h, size_t row,
                                               const char *const *values, size_t count) {
        size_t c;
        if (h == NULL || *h == NULL || (values == NULL && count != 0U)) return -1;
        for (c = 0U; c < count; ++c) {
            const char *v = values[c] == NULL ? "" : values[c];
            if (rabbit_set(h, row, c, v) != 0) return -1;
        }
        return 0;
    }

    /* Obtém o valor de uma célula (usa rabbit_get internamente). */
    static inline const char *datarabbit_table_get_value(rabbit_array ****h,
                                                          size_t row, size_t col) {
        if (h == NULL || *h == NULL) return NULL;
        return rabbit_get(h, row, col);
    }

    /* Número de linhas. */
    static inline size_t datarabbit_table_row_count(rabbit_array ****h) {
        if (h == NULL || *h == NULL) return 0U;
        return rabbit_grid_rows(*h);
    }

    /* Número de colunas de uma linha. */
    static inline size_t datarabbit_table_col_count(rabbit_array ****h, size_t row) {
        if (h == NULL || *h == NULL) return 0U;
        return rabbit_grid_cols(*h, row);
    }

    /* Adiciona linha no final. */
    static inline int datarabbit_table_push_row(rabbit_array ****h,
                                                const char *const *values, size_t count) {
        if (h == NULL || *h == NULL) return -1;
        return rabbit_push(h, values, count);
    }

    /* Deleta uma linha. */
    static inline int datarabbit_table_delete_row(rabbit_array ****h, size_t row) {
        if (h == NULL || *h == NULL) return -1;
        return rabbit_delete_row(h, row);
    }

    /* Encontra primeira linha com "value" na coluna "col". */
    static inline ssize_t datarabbit_table_find(rabbit_array ****h, size_t col,
                                                const char *value) {
        if (h == NULL || *h == NULL) return -1;
        return rabbit_find(h, col, value);
    }

    /* Visualiza o database no console. */
    static inline void datarabbit_table_view(rabbit_array ****h) {
        if (h == NULL || *h == NULL) {
            printf("(empty database)\n");
            return;
        }
        rabbit_view(h);
    }

    #endif /* DBHEART_DATABASE_WRAPPER_DEFINED */


// < 🎏/ > API WRAPPER

// < 👩‍🏫 > Funções 1
    /*  < 🗿 > REMOVER O MAIN OU NÃO
        #ifndef DBHEART_HAS_MAIN
            #define DBHEART_HAS_MAIN 0
        #endif
        #if DBHEART_HAS_MAIN == 0
            int main(void) { return 0; }
        #endif
        < 🗿/ >
    */

    // < 🚧 function > funções like-JavaScript
    #ifndef DBHEART_FUNCTION_MACRO_DEFINED
    #define DBHEART_FUNCTION_MACRO_DEFINED
    #define function static inline
    #endif
    // < 🚧 function />

    // < 🖨️ UTF-8 >
        static inline int eh_utf8_decode_one(const char *text, size_t available, uint32_t *out_codepoint) {
            const unsigned char *s = (const unsigned char *)text;
            uint32_t cp;
            size_t need;
            size_t i;
            if (text == NULL || out_codepoint == NULL || available == 0U) { return -1; }
            if (s[0] <= 0x7FU) { *out_codepoint = s[0]; return 1; }
            if (s[0] >= 0xC2U && s[0] <= 0xDFU) { cp = s[0] & 0x1FU; need = 2U; }
            else if (s[0] >= 0xE0U && s[0] <= 0xEFU) { cp = s[0] & 0x0FU; need = 3U; }
            else if (s[0] >= 0xF0U && s[0] <= 0xF4U) { cp = s[0] & 0x07U; need = 4U; }
            else { return -1; }
            if (available < need) { return -1; }
            for (i = 1U; i < need; ++i) {
                if ((s[i] & 0xC0U) != 0x80U) { return -1; }
                cp = (cp << 6U) | (uint32_t)(s[i] & 0x3FU);
            }
            if ((need == 3U && cp < 0x800U) || (need == 4U && cp < 0x10000U) ||
                (cp >= 0xD800U && cp <= 0xDFFFU) || cp > 0x10FFFFU) { return -1; }
            *out_codepoint = cp;
            return (int)need;
        }
        static inline int eh_utf8_validate(const char *text) {
            size_t length, offset = 0U;
            if (text == NULL) { return 0; }
            length = strlen(text);
            while (offset < length) {
                uint32_t cp;
                int bytes = eh_utf8_decode_one(text + offset, length - offset, &cp);
                if (bytes < 0) { return 0; }
                offset += (size_t)bytes;
            }
            return 1;
        }
        static inline size_t eh_utf8_length(const char *text) {
            size_t length, offset = 0U, count = 0U;
            if (text == NULL) { return 0U; }
            length = strlen(text);
            while (offset < length) {
                uint32_t cp;
                int bytes = eh_utf8_decode_one(text + offset, length - offset, &cp);
                if (bytes < 0) { return SIZE_MAX; }
                offset += (size_t)bytes;
                ++count;
            }
            return count;
        }
        static inline int eh_utf8_encode(uint32_t codepoint, char out[5]) {
            if (out == NULL || codepoint > 0x10FFFFU || (codepoint >= 0xD800U && codepoint <= 0xDFFFU)) { return -1; }
            if (codepoint <= 0x7FU) { out[0] = (char)codepoint; out[1] = '\0'; return 1; }
            if (codepoint <= 0x7FFU) {
                out[0] = (char)(0xC0U | (codepoint >> 6U)); out[1] = (char)(0x80U | (codepoint & 0x3FU)); out[2] = '\0'; return 2;
            }
            if (codepoint <= 0xFFFFU) {
                out[0] = (char)(0xE0U | (codepoint >> 12U)); out[1] = (char)(0x80U | ((codepoint >> 6U) & 0x3FU));
                out[2] = (char)(0x80U | (codepoint & 0x3FU)); out[3] = '\0'; return 3;
            }
            out[0] = (char)(0xF0U | (codepoint >> 18U)); out[1] = (char)(0x80U | ((codepoint >> 12U) & 0x3FU));
            out[2] = (char)(0x80U | ((codepoint >> 6U) & 0x3FU)); out[3] = (char)(0x80U | (codepoint & 0x3FU)); out[4] = '\0'; return 4;
        }
    // < 🖨️ UTF-8 />

    // < 📩 — 🐧 >
        typedef enum { TERMINAL } eh_destination;
        static inline int eh_send_command(const char *command, eh_destination destination) {
            int status;
            if (command == NULL || destination != TERMINAL) { return -1; }
            status = system(command);
            if (status == -1) { return -1; }
            if (WIFEXITED(status)) { return WEXITSTATUS(status); }
            if (WIFSIGNALED(status)) { return 128 + WTERMSIG(status); }
            return -1;
        }
    // < 📩 — 🐧/ >
// < 👩‍🏫/ > Funções 1

// < 🧞‍♂️ >
    // JSON (JavaScript Object Notation)
    // ⚠️ ATENÇÃO: objectdynamic e stringdynamic NÃO estão no DataRabbit.h.
    // Eles fazem parte de outra biblioteca maior que você criou.
    // Para o DBHEART compilar, você precisa incluir essa biblioteca ANTES do DBHEART.h,
    // ou fornecer as definições de objectdynamic/stringdynamic em outro header.
    typedef objectdynamic json;
        static inline json json_create(void) { return objectdynamic_create(); }
        static inline int json_set(json *obj, const char *key, const void *value, size_t value_size) { return objectdynamic_set(obj, key, value, value_size); }
        static inline int json_set_string(json *obj, const char *key, const char *value) { return objectdynamic_set_string(obj, key, value); }
        static inline int json_set_int(json *obj, const char *key, int value) { return objectdynamic_set_int(obj, key, value); }
        static inline int json_set_bool(json *obj, const char *key, int value) { return objectdynamic_set_bool(obj, key, value); }
        static inline int json_set_double(json *obj, const char *key, double value) { return objectdynamic_set_double(obj, key, value); }
        static inline int json_set_char(json *obj, const char *key, char value) { return objectdynamic_set_char(obj, key, value); }
        static inline void *json_get(const json *obj, const char *key) { return objectdynamic_get(obj, key); }
        static inline int json_has(const json *obj, const char *key) { return objectdynamic_has(obj, key); }
        static inline int json_remove(json *obj, const char *key) { return objectdynamic_remove(obj, key); }
        static inline void json_destroy(json *obj) { objectdynamic_destroy(obj); }
        static inline char *json_escape_string(const char *input) {
            static const char hex[] = "0123456789abcdef";
            size_t length, i, output_length = 0U, offset = 0U;
            char *result;
            if (input == NULL) input = "";
            if (!eh_utf8_validate(input)) return NULL;
            length = strlen(input);
            for (i = 0U; i < length; ++i) {
                unsigned char ch = (unsigned char)input[i];
                size_t add = (ch == '"' || ch == '\\' || ch == '\b' || ch == '\f' || ch == '\n' || ch == '\r' || ch == '\t') ? 2U : (ch < 0x20U ? 6U : 1U);
                if (output_length > SIZE_MAX - add) return NULL;
                output_length += add;
            }
            if (output_length == SIZE_MAX) return NULL;
            result = (char *)malloc(output_length + 1U);
            if (result == NULL) return NULL;
            for (i = 0U; i < length; ++i) {
                unsigned char ch = (unsigned char)input[i];
                switch (ch) {
                    case '"': result[offset++] = '\\'; result[offset++] = '"'; break;
                    case '\\': result[offset++] = '\\'; result[offset++] = '\\'; break;
                    case '\b': result[offset++] = '\\'; result[offset++] = 'b'; break;
                    case '\f': result[offset++] = '\\'; result[offset++] = 'f'; break;
                    case '\n': result[offset++] = '\\'; result[offset++] = 'n'; break;
                    case '\r': result[offset++] = '\\'; result[offset++] = 'r'; break;
                    case '\t': result[offset++] = '\\'; result[offset++] = 't'; break;
                    default:
                        if (ch < 0x20U) {
                            result[offset++] = '\\'; result[offset++] = 'u'; result[offset++] = '0'; result[offset++] = '0';
                            result[offset++] = hex[ch >> 4U]; result[offset++] = hex[ch & 0x0FU];
                        } else result[offset++] = (char)ch;
                        break;
                }
            }
            result[offset] = '\0';
            return result;
        }
        static inline int json_set_null(json *obj, const char *key) { return objectdynamic_set_by_type(obj, key, NULL, 0, OBJECT_TYPE_NULL); }
        static inline char *json_to_string(const json *obj) {
            size_t i;
            stringdynamic output = stringdynamic_create();
            char number[128];
            char *result = NULL;
            if (obj == NULL || stringdynamic_append(&output, "{") != 0) goto json_string_fail;
            for (i = 0U; i < obj->length; ++i) {
                char *escaped_key = NULL;
                char *escaped_value = NULL;
                if (i > 0U && stringdynamic_append(&output, ", ") != 0) goto json_string_fail;
                escaped_key = json_escape_string(obj->entries[i].key);
                if (escaped_key == NULL || stringdynamic_append(&output, "\"") != 0 ||
                    stringdynamic_append(&output, escaped_key) != 0 || stringdynamic_append(&output, "\": ") != 0) {
                    free(escaped_key); goto json_string_fail;
                }
                free(escaped_key);
                if (obj->entries[i].value == NULL || obj->entries[i].type == OBJECT_TYPE_NULL) {
                    if (stringdynamic_append(&output, "null") != 0) goto json_string_fail;
                    continue;
                }
                switch (obj->entries[i].type) {
                    case OBJECT_TYPE_INT: {
                        int n = snprintf(number, sizeof(number), "%d", *(const int *)obj->entries[i].value);
                        if (n < 0 || (size_t)n >= sizeof(number) || stringdynamic_append(&output, number) != 0) goto json_string_fail;
                        break;
                    }
                    case OBJECT_TYPE_BOOL:
                        if (stringdynamic_append(&output, *(const int *)obj->entries[i].value ? "true" : "false") != 0) goto json_string_fail;
                        break;
                    case OBJECT_TYPE_DOUBLE: {
                        if (!isfinite(*(const double *)obj->entries[i].value)) goto json_string_fail;
                        int n = snprintf(number, sizeof(number), "%.17g", *(const double *)obj->entries[i].value);
                        if (n < 0 || (size_t)n >= sizeof(number) || stringdynamic_append(&output, number) != 0) goto json_string_fail;
                        break;
                    }
                    case OBJECT_TYPE_CHAR: {
                        char value[2] = { *(const char *)obj->entries[i].value, '\0' };
                        escaped_value = json_escape_string(value);
                        if (escaped_value == NULL || stringdynamic_append(&output, "\"") != 0 ||
                            stringdynamic_append(&output, escaped_value) != 0 || stringdynamic_append(&output, "\"") != 0) {
                            free(escaped_value); goto json_string_fail;
                        }
                        free(escaped_value);
                        break;
                    }
                    case OBJECT_TYPE_STRING:
                        escaped_value = json_escape_string((const char *)obj->entries[i].value);
                        if (escaped_value == NULL || stringdynamic_append(&output, "\"") != 0 ||
                            stringdynamic_append(&output, escaped_value) != 0 || stringdynamic_append(&output, "\"") != 0) {
                            free(escaped_value); goto json_string_fail;
                        }
                        free(escaped_value);
                        break;
                    case OBJECT_TYPE_RAW:
                        goto json_string_fail;
                    default:
                        goto json_string_fail;
                }
            }
            if (stringdynamic_append(&output, "}") != 0 || output.length == SIZE_MAX) goto json_string_fail;
            result = (char *)malloc(output.length + 1U);
            if (result == NULL) goto json_string_fail;
            memcpy(result, output.data, output.length + 1U);
            stringdynamic_destroy(&output);
            return result;
        json_string_fail:
            stringdynamic_destroy(&output);
            return NULL;
        }
        static inline void json_skip_spaces(const char **cursor) {
            while (**cursor == ' ' || **cursor == '\n' || **cursor == '\r' || **cursor == '\t') { ++(*cursor); }
        }
        static inline int eh_json_hex_digit(char ch) {
            if (ch >= '0' && ch <= '9') return ch - '0';
            if (ch >= 'a' && ch <= 'f') return ch - 'a' + 10;
            if (ch >= 'A' && ch <= 'F') return ch - 'A' + 10;
            return -1;
        }
        static inline int json_parse_string(const char **cursor, char **out_value) {
            const char *p;
            stringdynamic buffer = stringdynamic_create();
            char *result;
            if (cursor == NULL || *cursor == NULL || out_value == NULL || **cursor != '"') return -1;
            *out_value = NULL;
            p = *cursor + 1;
            while (*p != '\0' && *p != '"') {
                char piece[5] = {0, 0, 0, 0, 0};
                if ((unsigned char)*p < 0x20U) { stringdynamic_destroy(&buffer); return -1; }
                if (*p == '\\') {
                    unsigned int code_unit;
                    int a, b, c, d;
                    ++p;
                    if (*p == '\0') { stringdynamic_destroy(&buffer); return -1; }
                    switch (*p) {
                        case '"': piece[0] = '"'; ++p; break;
                        case '\\': piece[0] = '\\'; ++p; break;
                        case '/': piece[0] = '/'; ++p; break;
                        case 'b': piece[0] = '\b'; ++p; break;
                        case 'f': piece[0] = '\f'; ++p; break;
                        case 'n': piece[0] = '\n'; ++p; break;
                        case 'r': piece[0] = '\r'; ++p; break;
                        case 't': piece[0] = '\t'; ++p; break;
                        case 'u':
                            ++p;
                            if (p[0] == '\0' || p[1] == '\0' || p[2] == '\0' || p[3] == '\0') { stringdynamic_destroy(&buffer); return -1; }
                            a = eh_json_hex_digit(p[0]); b = eh_json_hex_digit(p[1]);
                            c = eh_json_hex_digit(p[2]); d = eh_json_hex_digit(p[3]);
                            if (a < 0 || b < 0 || c < 0 || d < 0) { stringdynamic_destroy(&buffer); return -1; }
                            code_unit = ((unsigned int)a << 12U) | ((unsigned int)b << 8U) | ((unsigned int)c << 4U) | (unsigned int)d;
                            p += 4;
                            if (code_unit >= 0xD800U && code_unit <= 0xDBFFU) {
                                unsigned int low;
                                if (p[0] != '\\' || p[1] != 'u' || p[2] == '\0' || p[3] == '\0' || p[4] == '\0' || p[5] == '\0') { stringdynamic_destroy(&buffer); return -1; }
                                a = eh_json_hex_digit(p[2]); b = eh_json_hex_digit(p[3]);
                                c = eh_json_hex_digit(p[4]); d = eh_json_hex_digit(p[5]);
                                if (a < 0 || b < 0 || c < 0 || d < 0) { stringdynamic_destroy(&buffer); return -1; }
                                low = ((unsigned int)a << 12U) | ((unsigned int)b << 8U) | ((unsigned int)c << 4U) | (unsigned int)d;
                                if (low < 0xDC00U || low > 0xDFFFU) { stringdynamic_destroy(&buffer); return -1; }
                                code_unit = 0x10000U + ((code_unit - 0xD800U) << 10U) + (low - 0xDC00U);
                                p += 6;
                            } else if (code_unit >= 0xDC00U && code_unit <= 0xDFFFU) {
                                stringdynamic_destroy(&buffer); return -1;
                            }
                            if (code_unit == 0U || eh_utf8_encode((uint32_t)code_unit, piece) < 0) { stringdynamic_destroy(&buffer); return -1; }
                            break;
                        default:
                            stringdynamic_destroy(&buffer); return -1;
                    }
                } else {
                    piece[0] = *p++;
                }
                if (stringdynamic_append(&buffer, piece) != 0) { stringdynamic_destroy(&buffer); return -1; }
            }
            if (*p != '"' || !eh_utf8_validate(buffer.data == NULL ? "" : buffer.data)) { stringdynamic_destroy(&buffer); return -1; }
            ++p;
            if (buffer.data == NULL) {
                result = (char *)malloc(1U);
                if (result == NULL) { stringdynamic_destroy(&buffer); return -1; }
                result[0] = '\0';
            } else {
                result = buffer.data;
                buffer.data = NULL;
            }
            stringdynamic_destroy(&buffer);
            *out_value = result;
            *cursor = p;
            return 0;
        }
        static inline int json_parse_into(json *obj, const char *text) {
            const char *cursor = text;
            char *key = NULL;
            char *value = NULL;
            if (obj == NULL || text == NULL) { return -1; }
            json_skip_spaces(&cursor);
            if (*cursor != '{') { return -1; }
            ++cursor;
            while (1) {
                json_skip_spaces(&cursor);
                if (*cursor == '}') { ++cursor; break; }
                if (json_parse_string(&cursor, &key) != 0) { return -1; }
                json_skip_spaces(&cursor);
                if (*cursor != ':') { free(key); return -1; }
                ++cursor;
                json_skip_spaces(&cursor);
                if (*cursor == '"') {
                    if (json_parse_string(&cursor, &value) != 0) { free(key); return -1; }
                    if (objectdynamic_set_string(obj, key, value) != 0) { free(key); free(value); return -1; }
                    free(value);
                } else if (*cursor == '-' || (*cursor >= '0' && *cursor <= '9')) {
                    char *end_ptr = NULL;
                    const char *number_start = cursor;
                    const char *number_end;
                    int saw_decimal_or_exponent = 0;
                    double number;
                    if (*cursor == '-') ++cursor;
                    if (*cursor == '0') {
                        ++cursor;
                        if (*cursor >= '0' && *cursor <= '9') { free(key); return -1; }
                    } else if (*cursor >= '1' && *cursor <= '9') {
                        do { ++cursor; } while (*cursor >= '0' && *cursor <= '9');
                    } else { free(key); return -1; }
                    if (*cursor == '.') {
                        saw_decimal_or_exponent = 1;
                        ++cursor;
                        if (*cursor < '0' || *cursor > '9') { free(key); return -1; }
                        while (*cursor >= '0' && *cursor <= '9') { ++cursor; }
                    }
                    if (*cursor == 'e' || *cursor == 'E') {
                        saw_decimal_or_exponent = 1;
                        ++cursor;
                        if (*cursor == '+' || *cursor == '-') { ++cursor; }
                        if (*cursor < '0' || *cursor > '9') { free(key); return -1; }
                        while (*cursor >= '0' && *cursor <= '9') { ++cursor; }
                    }
                    number_end = cursor;
                    errno = 0;
                    number = strtod(number_start, &end_ptr);
                    if (errno == ERANGE || end_ptr != number_end || !isfinite(number)) { free(key); return -1; }
                    if (!saw_decimal_or_exponent && number >= (double)INT_MIN && number <= (double)INT_MAX) {
                        int temp_number = (int)number;
                        if (objectdynamic_set_by_type(obj, key, &temp_number, sizeof(temp_number), OBJECT_TYPE_INT) != 0) { free(key); return -1; }
                    } else if (objectdynamic_set_by_type(obj, key, &number, sizeof(number), OBJECT_TYPE_DOUBLE) != 0) { free(key); return -1; }
                    cursor = number_end;
                } else if (strncmp(cursor, "true", 4) == 0) {
                    if (objectdynamic_set_bool(obj, key, 1) != 0) { free(key); return -1; }
                    cursor += 4;
                } else if (strncmp(cursor, "false", 5) == 0) {
                    if (objectdynamic_set_bool(obj, key, 0) != 0) { free(key); return -1; }
                    cursor += 5;
                } else if (strncmp(cursor, "null", 4) == 0) {
                    if (objectdynamic_set_by_type(obj, key, NULL, 0, OBJECT_TYPE_NULL) != 0) { free(key); return -1; }
                    cursor += 4;
                } else {
                    free(key);
                    return -1;
                }
                free(key);
                key = NULL;
                json_skip_spaces(&cursor);
                if (*cursor == ',') {
                    ++cursor;
                    json_skip_spaces(&cursor);
                    if (*cursor == '}' || *cursor == '\0') return -1;
                    continue;
                }
                if (*cursor == '}') { ++cursor; break; }
                if (*cursor == '\0') { return -1; }
            }
            json_skip_spaces(&cursor);
            if (*cursor != '\0') { return -1; }
            return 0;
        }
        static inline int json_parse(json *obj, const char *text) {
            json parsed;
            if (obj == NULL || text == NULL) return -1;
            parsed = json_create();
            if (json_parse_into(&parsed, text) != 0) { json_destroy(&parsed); return -1; }
            json_destroy(obj);
            *obj = parsed;
            return 0;
        }
// < 🧞‍♂️/ >

// < 🎏 >
    /* DataRabbit persistence for objects and JSON. */
    static inline int json_database_save(const json *value, const char *database_name);
    static inline int json_database_load(json *out, const char *database_name);
    static inline int objectdynamic_database_save(const objectdynamic *value, const char *database_name) {
        char *text; size_t i; int result;
        if (value == NULL || database_name == NULL) return -1;
        for (i=0U; i<value->length; ++i) if (value->entries[i].type == OBJECT_TYPE_RAW || value->entries[i].type == OBJECT_TYPE_CHAR) return -1;
        text = json_to_string((const json *)value); if (text == NULL || !eh_utf8_validate(text)) { free(text); return -1; }
        result = json_database_save((const json *)value, database_name); free(text); return result;
    }
    static inline int objectdynamic_database_load(objectdynamic *out, const char *database_name) {
        return json_database_load((json *)out, database_name);
    }
    static inline int json_database_save(const json *value, const char *database_name) {
        datarabbit_database db; const char *row[1]; char *text; int result;
        if (value == NULL || database_name == NULL) return -1;
        text = json_to_string(value); if (text == NULL || !eh_utf8_validate(text)) { free(text); return -1; }
        if (datarabbit_database_init(&db,database_name) != 0) { free(text); return -1; }
        row[0]=text; result=datarabbit_table_set_row(&db.handle,0U,row,1U); if (result==0) result=datarabbit_database_save(&db);
        datarabbit_database_free(&db); free(text); return result;
    }
    static inline int json_database_load(json *out, const char *database_name) {
        datarabbit_database db; const char *text; json temp; int result=-1;
        if (out==NULL || database_name==NULL || datarabbit_database_init(&db,database_name)!=0) return -1;
        if (datarabbit_database_load(&db)==0 && (text=datarabbit_table_get_value(&db.handle,0U,0U))!=NULL) {
            temp=json_create(); if (json_parse(&temp,text)==0) { objectdynamic_destroy(out); *out=temp; result=0; } else objectdynamic_destroy(&temp);
        }
        datarabbit_database_free(&db); return result;
    }
// < 🎏 />



// < 🎏 />



// < 📚 > Funções EXTRAS 3
    // < 🐇 > Funções EXTRAS
        // O núcleo Datarabbit é fornecido por DataRabbit.h.
    // < 🐇/ > Funções EXTRAS
    // < 📖A >
        #if defined(__has_include)
            #if __has_include("eagleheart_sqlite.h")
                #include "eagleheart_sqlite.h"
            #endif
        #else
            #include "eagleheart_sqlite.h"
        #endif
    // < 📖/ > funçoes // funçoes sqlite local
// < 📚/ > Funções EXTRAS 3



// < 💌 > send() mysql
/* MySQL integration through the Linux `mysql` CLI. Requires mysql client.
 The credential fil*e is temporary and created with mode 0600. */
#include <errno.h>
#include <unistd.h>

static inline int eh_mysql_write_all(int fd, const char *text, size_t length) {
    size_t written = 0U;
    while (written < length) {
        ssize_t count = write(fd, text + written, length - written);
        if (count < 0) { if (errno == EINTR) { continue; } return -1; }
        if (count == 0) return -1;
        written += (size_t)count;
    }
    return 0;
}

static inline int eh_mysql_write_option(int fd, const char *name, const char *value) {
    size_t i;
    if (eh_mysql_write_all(fd, name, strlen(name)) != 0 || eh_mysql_write_all(fd, "=\"", 2U) != 0) { return -1; }
    for (i = 0U; value[i] != '\0'; ++i) {
        unsigned char ch = (unsigned char)value[i];
        if (ch < 0x20U || ch == 0x7FU) { return -1; }
        if (ch == '\\' || ch == '"') {
            char escaped[2] = { '\\', (char)ch };
            if (eh_mysql_write_all(fd, escaped, sizeof(escaped)) != 0) { return -1; }
        } else if (eh_mysql_write_all(fd, (const char *)&value[i], 1U) != 0) { return -1; }
    }
    return eh_mysql_write_all(fd, "\"\n", 2U);
}

/* Sends SQL to mysql using a temporary 0600 option file for credentials.
 I nitialize the use*r's mysql account and password at runtime; do not
 put real passwords in source code. Returns mysql's exit status. */
static inline int send_mysql(const char *database, const char *username, const char *password, const char *sql) {
    char option_path[] = "/tmp/eagleheart-mysql-config-XXXXXX";
    char sql_path[] = "/tmp/eagleheart-mysql-sql-XXXXXX";
    char option_arg[sizeof(option_path) + 32U];
    int option_fd = -1;
    int sql_fd = -1;
    char *database_arg = NULL;
    pid_t child;
    pid_t waited;
    int status;
    size_t length;
    if (database == NULL || database[0] == '\0' || username == NULL || password == NULL || sql == NULL) { return -1; }
    option_fd = mkstemp(option_path);
    if (option_fd < 0) { return -1; }
    if (eh_mysql_write_all(option_fd, "[client]\n", 9U) != 0 ||
        eh_mysql_write_option(option_fd, "user", username) != 0 ||
        eh_mysql_write_option(option_fd, "password", password) != 0 ||
        eh_mysql_write_all(option_fd, "default-character-set=utf8mb4\n", sizeof("default-character-set=utf8mb4\n") - 1U) != 0) {
        close(option_fd); unlink(option_path); return -1;
        }
        if (close(option_fd) != 0) { unlink(option_path); return -1; }
        option_fd = -1;
    sql_fd = mkstemp(sql_path);
    if (sql_fd < 0) { unlink(option_path); return -1; }
    length = strlen(sql);
    if (eh_mysql_write_all(sql_fd, sql, length) != 0 ||
        ((length == 0U || sql[length - 1U] != '\n') && eh_mysql_write_all(sql_fd, "\n", 1U) != 0) ||
        lseek(sql_fd, 0, SEEK_SET) < 0) {
        close(sql_fd); unlink(sql_path); unlink(option_path); return -1;
        }
        database_arg = (char *)malloc(strlen(database) + sizeof("--database="));
    if (database_arg == NULL) { close(sql_fd); unlink(sql_path); unlink(option_path); return -1; }
    (void)snprintf(database_arg, strlen(database) + sizeof("--database="), "--database=%s", database);
    (void)snprintf(option_arg, sizeof(option_arg), "--defaults-file=%s", option_path);
    child = fork();
    if (child < 0) { free(database_arg); close(sql_fd); unlink(sql_path); unlink(option_path); return -1; }
    if (child == 0) {
        if (sql_fd != STDIN_FILENO) {
            if (dup2(sql_fd, STDIN_FILENO) < 0) { _exit(126); }
            close(sql_fd);
        }
        execlp("mysql", "mysql", option_arg, "--no-login-paths", "--default-character-set=utf8mb4", database_arg, (char *)NULL);
        _exit(127);
    }
    close(sql_fd);
    unlink(sql_path);
    do { waited = waitpid(child, &status, 0); } while (waited < 0 && errno == EINTR);
    unlink(option_path);
    free(database_arg);
    if (waited < 0) { return -1; }
    if (WIFEXITED(status)) { return WEXITSTATUS(status); }
    if (WIFSIGNALED(status)) { return 128 + WTERMSIG(status); }
    return -1;
}

/* Interactive terminal example:
 e h_send_command("m*ysql --default-character-set=utf8mb4 -u seu_usuario -p sua_base", TERMINAL);
 Programmatic SQL example:
 send_mysql("sua_base", "root", senha_mysql, "INSERT INTO pessoas(nome) VALUES ('João 🙂');"); */
// <  💌/ > BLIBIOTECAS


// < 💌 > send() mysql
    static inline int eh_mysql_write_all(int fd, const char *text, size_t length) {
        size_t written = 0U;
        while (written < length) {
            ssize_t count = write(fd, text + written, length - written);
            if (count < 0) { if (errno == EINTR) { continue; } return -1; }
            if (count == 0) return -1;
            written += (size_t)count;
        }
        return 0;
    }
    static inline int eh_mysql_write_option(int fd, const char *name, const char *value) {
        size_t i;
        if (eh_mysql_write_all(fd, name, strlen(name)) != 0 || eh_mysql_write_all(fd, "=\"", 2U) != 0) { return -1; }
        for (i = 0U; value[i] != '\0'; ++i) {
            unsigned char ch = (unsigned char)value[i];
            if (ch < 0x20U || ch == 0x7FU) { return -1; }
            if (ch == '\\' || ch == '"') {
                char escaped[2] = { '\\', (char)ch };
                if (eh_mysql_write_all(fd, escaped, sizeof(escaped)) != 0) { return -1; }
            } else if (eh_mysql_write_all(fd, (const char *)&value[i], 1U) != 0) { return -1; }
        }
        return eh_mysql_write_all(fd, "\"\n", 2U);
    }
    static inline int send_mysql(const char *database, const char *username, const char *password, const char *sql) {
        char option_path[] = "/tmp/eagleheart-mysql-config-XXXXXX";
        char sql_path[] = "/tmp/eagleheart-mysql-sql-XXXXXX";
        char option_arg[sizeof(option_path) + 32U];
        int option_fd = -1;
        int sql_fd = -1;
        char *database_arg = NULL;
        pid_t child;
        pid_t waited;
        int status;
        size_t length;
        if (database == NULL || database[0] == '\0' || username == NULL || password == NULL || sql == NULL) { return -1; }
        option_fd = mkstemp(option_path);
        if (option_fd < 0) { return -1; }
        if (eh_mysql_write_all(option_fd, "[client]\n", 9U) != 0 ||
            eh_mysql_write_option(option_fd, "user", username) != 0 ||
            eh_mysql_write_option(option_fd, "password", password) != 0 ||
            eh_mysql_write_all(option_fd, "default-character-set=utf8mb4\n", sizeof("default-character-set=utf8mb4\n") - 1U) != 0) {
            close(option_fd); unlink(option_path); return -1;
        }
        if (close(option_fd) != 0) { unlink(option_path); return -1; }
        option_fd = -1;
        sql_fd = mkstemp(sql_path);
        if (sql_fd < 0) { unlink(option_path); return -1; }
        length = strlen(sql);
        if (eh_mysql_write_all(sql_fd, sql, length) != 0 ||
            ((length == 0U || sql[length - 1U] != '\n') && eh_mysql_write_all(sql_fd, "\n", 1U) != 0) ||
            lseek(sql_fd, 0, SEEK_SET) < 0) {
            close(sql_fd); unlink(sql_path); unlink(option_path); return -1;
        }
        database_arg = (char *)malloc(strlen(database) + sizeof("--database="));
        if (database_arg == NULL) { close(sql_fd); unlink(sql_path); unlink(option_path); return -1; }
        (void)snprintf(database_arg, strlen(database) + sizeof("--database="), "--database=%s", database);
        (void)snprintf(option_arg, sizeof(option_arg), "--defaults-file=%s", option_path);
        child = fork();
        if (child < 0) { free(database_arg); close(sql_fd); unlink(sql_path); unlink(option_path); return -1; }
        if (child == 0) {
            if (sql_fd != STDIN_FILENO) {
                if (dup2(sql_fd, STDIN_FILENO) < 0) { _exit(126); }
                close(sql_fd);
            }
            execlp("mysql", "mysql", option_arg, "--no-login-paths", "--default-character-set=utf8mb4", database_arg, (char *)NULL);
            _exit(127);
        }
        close(sql_fd);
        unlink(sql_path);
        do { waited = waitpid(child, &status, 0); } while (waited < 0 && errno == EINTR);
        unlink(option_path);
        free(database_arg);
        if (waited < 0) { return -1; }
        if (WIFEXITED(status)) { return WEXITSTATUS(status); }
        if (WIFSIGNALED(status)) { return 128 + WTERMSIG(status); }
        return -1;
    }
// < 💌/ >

#endif /* DBHEART_H */
