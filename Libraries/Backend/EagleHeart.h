/* 
    Baseada C and C++ programming language library for Linux witch syntax equals javascript
    Mais próximo do estilo JS sem perder compatibilidade com C 
    📚 👩‍🏫  🗃️ 👩‍🏫 🚧 🗿       // < 🎏 />    
    📚 > Funções EXTRAS 
        // < 📟 >      // < 🖼️ >
            // 🖼️ SVG
    C++  🐰 datarabbit.h  
   [] [ objectdynamic json ]
    
*/

#ifndef EAGLEHEART_H
    #define EAGLEHEART_H

    #ifndef _POSIX_C_SOURCE
    #define _POSIX_C_SOURCE 200809L
    #endif

    // < 👩‍🏫 > BLIBIOTECAS  
        #include <stdio.h>
        #include <string.h>
        #include <stdlib.h> // Linux : Para a função system()
        #include <stddef.h>
        #include <stdint.h>
        #include <stdarg.h>
        #include <limits.h>
        #include <math.h>
        #include <errno.h>
        #include <dirent.h>
        #include <sys/stat.h>
        #include <sys/types.h>
        #include <sys/wait.h> // Linux : Para a função WIFEXITED() e WEXITSTATUS()
        #include "datarabbit.h" // < 🐰 > Datarabbit library
            
        /* BLIBIOTECAS  */
        /*  
        #include <stdint.h>
        #include <stddef.h>
        #include <stdio.h>
        #include <stdlib.h>
        #include <string.h>
        */
        /* BLIBIOTECAS  */


    // <  👩‍🏫/ > BLIBIOTECAS  
    
    
    
    
    // < 👩‍🏫 > Funções  1

    
        /*  < 🗿 > REMOVER O MAIN OU NÃO    
            #ifndef EAGLEHEART_HAS_MAIN
                #define EAGLEHEART_HAS_MAIN 0
            #endif

            #if EAGLEHEART_HAS_MAIN == 0
                int main(void) { return 0; }
            #endif

            // Se o projeto já tiver um main(), 
            // basta definir antes do include:
            // #define EAGLEHEART_HAS_MAIN 1
            // e o stub acima será ignorado.
            < 🗿/ >        
        */ 
       
        //  < 🚧 function > funções like-JavaScript
        /* Sintaxe da macro `function`:

           function tipo_de_retorno nome(tipo variavel1, tipo variavel2) {
               // instruções
               return valor;
           }

           Exemplo:
           function int soma(int a, int b) {
               return a + b;
           }

           Chamada com parâmetros: int resultado = soma(5, 3);
           Chamada sem parâmetros: nome(); — declare a função como nome(void).
           Em C, cada parâmetro precisa de tipo e nome. Não use `;` após o corpo.
        */
        #ifndef EAGLEHEART_FUNCTION_MACRO_DEFINED
        #define EAGLEHEART_FUNCTION_MACRO_DEFINED
        #define function static inline
        #endif
        //  < 🚧 function />



 

        //  < MAINGG >


        //  < MAINGG/ >
        
          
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





    // < 👩‍🏫/ > Funções  1

 
    // < 👩‍🏫 > VARIAVEIS tipos primitivos typedef enum
        
        // < 🐙 >  🐙🐙🐙🐙🐙 STRING 🐙🐙🐙🐙🐙
        // #region String dinâmica
            // 🛰️ 🐙 🛰️
            typedef struct stringdynamic stringdynamic;
            /* `string` indexa textos UTF-8: [0] = texto completo, [1..n] = pontos de código, [n+1] = NULL. */
            typedef char **string;

            struct stringdynamic {
                char *data;
                size_t length;   /* quantidade de bytes, não de pontos de código */
                size_t capacity;
            };

            typedef stringdynamic StringDynamic;

            static inline void stringdynamic_init(stringdynamic *value) {
                if (value == NULL) {
                    return;
                }
                value->data = NULL;
                value->length = 0U;
                value->capacity = 0U;
            }

            static inline stringdynamic stringdynamic_create(void) {
                stringdynamic value;
                stringdynamic_init(&value);
                return value;
            }

            static inline void stringdynamic_destroy(stringdynamic *value) {
                if (value == NULL) {
                    return;
                }
                free(value->data);
                value->data = NULL;
                value->length = 0U;
                value->capacity = 0U;
            }

            static inline int stringdynamic_reserve(stringdynamic *value, size_t minimum_capacity) {
                char *copy;
                if (value == NULL) {
                    return -1;
                }
                if (minimum_capacity <= value->capacity) {
                    return 0;
                }
                copy = (char *)realloc(value->data, minimum_capacity);
                if (copy == NULL) {
                    return -1;
                }
                value->data = copy;
                value->capacity = minimum_capacity;
                return 0;
            }

            static inline int stringdynamic_assign(stringdynamic *value, const char *text) {
                size_t length;
                char *alias_copy = NULL;
                if (value == NULL) {
                    return -1;
                }
                if (text == NULL) {
                    text = "";
                }
                if (value->data != NULL) {
                    uintptr_t source_address = (uintptr_t)(const void *)text;
                    uintptr_t data_address = (uintptr_t)(void *)value->data;
                    if (source_address >= data_address && source_address - data_address < value->capacity) {
                        alias_copy = datarabbit_strdup(text);
                        if (alias_copy == NULL) return -1;
                        text = alias_copy;
                    }
                }
                length = strlen(text);
                if (stringdynamic_reserve(value, length + 1U) != 0) {
                    free(alias_copy);
                    return -1;
                }
                memcpy(value->data, text, length + 1U);
                value->length = length;
                free(alias_copy);
                return 0;
            }

            static inline int stringdynamic_append(stringdynamic *value, const char *text) {
                size_t old_length;
                size_t text_length;
                size_t new_length;
                char *alias_copy = NULL;
                if (value == NULL) {
                    return -1;
                }
                if (text == NULL) {
                    return 0;
                }
                if (value->data != NULL) {
                    uintptr_t source_address = (uintptr_t)(const void *)text;
                    uintptr_t data_address = (uintptr_t)(void *)value->data;
                    if (source_address >= data_address && source_address - data_address < value->capacity) {
                        alias_copy = datarabbit_strdup(text);
                        if (alias_copy == NULL) return -1;
                        text = alias_copy;
                    }
                }
                old_length = value->length;
                text_length = strlen(text);
                if (old_length == SIZE_MAX || text_length > SIZE_MAX - old_length - 1U) {
                    free(alias_copy);
                    return -1;
                }
                new_length = old_length + text_length;
                if (stringdynamic_reserve(value, new_length + 1U) != 0) {
                    free(alias_copy);
                    return -1;
                }
                memcpy(value->data + old_length, text, text_length + 1U);
                value->length = new_length;
                free(alias_copy);
                return 0;
            }

            static inline int stringdynamic_append_char(stringdynamic *value, char ch) {
                if (value == NULL || value->length > SIZE_MAX - 2U) {
                    return -1;
                }
                if (stringdynamic_reserve(value, value->length + 2U) != 0) {
                    return -1;
                }
                value->data[value->length] = ch;
                value->length += 1U;
                value->data[value->length] = '\0';
                return 0;
            }

            static inline int stringdynamic_push(stringdynamic *value, char ch) {
                return stringdynamic_append_char(value, ch);
            }

            static inline int stringdynamic_unshift(stringdynamic *value, char ch) {
                size_t i;
                if (value == NULL || value->length > SIZE_MAX - 2U) {
                    return -1;
                }
                if (stringdynamic_reserve(value, value->length + 2U) != 0) {
                    return -1;
                }
                for (i = value->length; i > 0U; --i) {
                    value->data[i] = value->data[i - 1U];
                }
                value->data[0] = ch;
                value->length += 1U;
                value->data[value->length] = '\0';
                return 0;
            }

            static inline int stringdynamic_pop(stringdynamic *value, char *out_ch) {
                char ch;
                if (value == NULL || value->length == 0U) {
                    return -1;
                }
                ch = value->data[value->length - 1U];
                value->data[--value->length] = '\0';
                if (out_ch != NULL) {
                    *out_ch = ch;
                }
                return 0;
            }

            static inline int stringdynamic_shift(stringdynamic *value, char *out_ch) {
                size_t i;
                char ch;
                if (value == NULL || value->length == 0U) {
                    return -1;
                }
                ch = value->data[0];
                for (i = 1U; i <= value->length; ++i) {
                    value->data[i - 1U] = value->data[i];
                }
                value->length -= 1U;
                if (out_ch != NULL) {
                    *out_ch = ch;
                }
                return 0;
            }

            static inline int stringdynamic_set_at(stringdynamic *value, size_t index, char ch) {
                if (value == NULL || value->data == NULL || index >= value->length || ch == '\0') {
                    return -1;
                }
                value->data[index] = ch;
                return 0;
            }

            static inline char stringdynamic_get_at(const stringdynamic *value, size_t index) {
                if (value == NULL || value->data == NULL || index >= value->length) {
                    return '\0';
                }
                return value->data[index];
            }

            static inline int stringdynamic_includes(const stringdynamic *value, const char *text) {
                if (value == NULL || value->data == NULL || text == NULL) {
                    return 0;
                }
                return strstr(value->data, text) != NULL;
            }

            static inline size_t stringdynamic_index_of(const stringdynamic *value, const char *text) {
                char *result;
                if (value == NULL || value->data == NULL || text == NULL) {
                    return (size_t)-1;
                }
                result = strstr(value->data, text);
                if (result == NULL) {
                    return (size_t)-1;
                }
                return (size_t)(result - value->data);
            }

            static inline int stringdynamic_equals(const stringdynamic *value, const char *text) {
                if (value == NULL || value->data == NULL) {
                    return text == NULL || text[0] == '\0';
                }
                return strcmp(value->data, text == NULL ? "" : text) == 0;
            }

            static inline char *stringdynamic_cstr(const stringdynamic *value) {
                if (value == NULL) {
                    return NULL;
                }
                return value->data;
            }

            static inline stringdynamic stringdynamic_from(const char *text) {
                stringdynamic value;
                stringdynamic_init(&value);
                if (stringdynamic_assign(&value, text) != 0) {
                    stringdynamic_destroy(&value);
                    stringdynamic_init(&value);
                }
                return value;
            }

            #define stringdynamic_define(text) stringdynamic_from((text))
            #define stringdynamic_make(text) stringdynamic_from((text))

            /* `string` é uma lista dinâmica: item 0 contém o texto completo,
               itens 1..n contêm cada caractere UTF-8 como string e item n+1 é NULL. */
            static inline int string_build(const char *text, string *out) {
                size_t byte_length;
                size_t character_count;
                size_t offset = 0U;
                size_t slot = 1U;
                string items;

                if (out == NULL) { return -1; }
                *out = NULL;
                if (text == NULL) { text = ""; }
                byte_length = strlen(text);
                character_count = eh_utf8_length(text);
                if (character_count == SIZE_MAX || character_count > (SIZE_MAX / sizeof(char *)) - 2U) { return -1; }
                items = (char **)calloc(character_count + 2U, sizeof(char *));
                if (items == NULL) { return -1; }
                items[0] = (char *)malloc(byte_length + 1U);
                if (items[0] == NULL) { free(items); return -1; }
                memcpy(items[0], text, byte_length + 1U);
                while (offset < byte_length) {
                    uint32_t codepoint;
                    int bytes = eh_utf8_decode_one(text + offset, byte_length - offset, &codepoint);
                    if (bytes < 0) {
                        while (slot > 1U) { free(items[--slot]); }
                        free(items[0]); free(items); return -1;
                    }
                    items[slot] = (char *)malloc((size_t)bytes + 1U);
                    if (items[slot] == NULL) {
                        while (slot > 1U) { free(items[--slot]); }
                        free(items[0]); free(items); return -1;
                    }
                    memcpy(items[slot], text + offset, (size_t)bytes);
                    items[slot][bytes] = '\0';
                    offset += (size_t)bytes;
                    ++slot;
                }
                *out = items;
                return 0;
            }

            static inline string string_create(const char *text) {
                string value = NULL;
                (void)string_build(text, &value);
                return value;
            }

            static inline size_t string_length(const string value) {
                size_t count = 0U;
                if (value == NULL) { return 0U; }
                while (value[count + 1U] != NULL) { ++count; }
                return count;
            }

            static inline char *string_cstr(const string value) {
                return value == NULL ? NULL : value[0];
            }

            static inline const char *string_at(const string value, size_t index) {
                if (value == NULL || index >= string_length(value)) { return NULL; }
                return value[index + 1U];
            }

            static inline void string_destroy(string *value) {
                size_t i;
                if (value == NULL || *value == NULL) { return; }
                for (i = 0U; (*value)[i] != NULL; ++i) { free((*value)[i]); }
                free(*value);
                *value = NULL;
            }

            static inline int string_assign(string *value, const char *text) {
                string replacement = NULL;
                if (value == NULL || string_build(text, &replacement) != 0) { return -1; }
                string_destroy(value);
                *value = replacement;
                return 0;
            }

            static inline int string_append(string *value, const char *text) {
                size_t old_length;
                size_t add_length;
                char *combined;
                int result;
                if (value == NULL) { return -1; }
                if (text == NULL) { return 0; }
                old_length = (*value != NULL && (*value)[0] != NULL) ? strlen((*value)[0]) : 0U;
                add_length = strlen(text);
                if (add_length > SIZE_MAX - old_length - 1U) { return -1; }
                combined = (char *)malloc(old_length + add_length + 1U);
                if (combined == NULL) { return -1; }
                if (old_length != 0U) { memcpy(combined, (*value)[0], old_length); }
                memcpy(combined + old_length, text, add_length + 1U);
                result = string_assign(value, combined);
                free(combined);
                return result;
            }

            static inline int string_push(string *value, char ch) {
                char suffix[2] = { ch, '\0' };
                return string_append(value, suffix);
            }

            static inline int string_push_codepoint(string *value, uint32_t codepoint) {
                char encoded[5];
                if (eh_utf8_encode(codepoint, encoded) < 0) { return -1; }
                return string_append(value, encoded);
            }

            /* Persiste UTF-8 diretamente no arquivo DataRabbit. O formato
               escapa delimitadores e controles; bytes UTF-8 ficam legíveis. */
            static inline int string_database_save(const string value, const char *database_name) {
                const char *row[1];
                datarabbit_database db;
                int result;
                if (value == NULL || value[0] == NULL || database_name == NULL || !eh_utf8_validate(value[0])) { return -1; }
                if (datarabbit_database_init(&db, database_name) != 0) { return -1; }
                row[0] = value[0];
                result = datarabbit_table_set_row(&db.table, 0U, row, 1U);
                if (result == 0) { result = datarabbit_database_save(&db); }
                datarabbit_database_free(&db);
                return result;
            }

            static inline int string_database_load(string *out, const char *database_name) {
                const char *text;
                datarabbit_database db;
                int result = -1;
                if (out == NULL || database_name == NULL) { return -1; }
                *out = NULL;
                if (datarabbit_database_init(&db, database_name) != 0) { return -1; }
                if (datarabbit_database_load(&db) == 0) {
                    text = datarabbit_table_get_value(&db.table, 0U, 0U);
                    if (text != NULL) { result = string_build(text, out); }
                }
                datarabbit_database_free(&db);
                return result;
            }

            #define string_from(text) string_create((text))
            #define str(text) string_create((text))
        // #endregion String dinâmica
        // <  🐙 / > 🐙🐙🐙🐙🐙 STRING 🐙🐙🐙🐙🐙 
        #ifndef FUNCTION_H
        #define FUNCTION_H

        #define function

        #endif



        // <  📊 > ARRAY array typedef char array;
                typedef char array;
            /* `array` is the dynamic container alias used below. */
       // arraydynamic numeros = array_define( { {1, 2, 3},{4, 5, 6}}; ); 
        // <  📊 / > Array



        // <  📈 — 🐧  >  arraydynamic  
        // #region Array dinâmica

                // 🛰️ ARRAY DYNAMIC 🛰️
                
                typedef struct arraydynamic {
                    void *data;
                    size_t length;
                    size_t capacity;
                    size_t element_size;
                    int string_elements; /* 1 quando cada elemento é uma string alocada e própria */
                    int nested_elements; /* 1 quando cada elemento contém um arraydynamic próprio */
                } arraydynamic;

                /* arraydynamic_create() stores raw values. String and nested arrays track their ownership explicitly. */

                typedef arraydynamic ArrayDynamic;

                static inline void arraydynamic_init(arraydynamic *items, size_t element_size) {
                    if (items == NULL) {
                        return;
                    }
                    items->data = NULL;
                    items->length = 0U;
                    items->capacity = 0U;
                    items->element_size = element_size == 0U ? sizeof(char) : element_size;
                    items->string_elements = 0;
                    items->nested_elements = 0;
                }

                static inline arraydynamic arraydynamic_create(size_t element_size) {
                    arraydynamic items;
                    arraydynamic_init(&items, element_size);
                    return items;
                }

                static inline arraydynamic arraydynamic_create_string_elements(size_t element_size) {
                    arraydynamic items = arraydynamic_create(element_size);
                    if (element_size == sizeof(char *)) items.string_elements = 1;
                    return items;
                }

                static inline arraydynamic arraydynamic_create_nested(void) {
                    arraydynamic items = arraydynamic_create(sizeof(arraydynamic));
                    items.nested_elements = 1;
                    return items;
                }

                static inline arraydynamic arraydynamic_create_typed(size_t element_size, int string_elements) {
                    return string_elements ? arraydynamic_create_string_elements(element_size) : arraydynamic_create(element_size);
                }

                static inline void arraydynamic_destroy(arraydynamic *items) {
                    size_t i;
                    if (items == NULL) {
                        return;
                    }
                    if (items->string_elements && items->data != NULL) {
                        for (i = 0U; i < items->length; ++i) free(((char **)items->data)[i]);
                    }
                    if (items->nested_elements && items->data != NULL) {
                        for (i = 0U; i < items->length; ++i) arraydynamic_destroy(&((arraydynamic *)items->data)[i]);
                    }
                    free(items->data);
                    items->data = NULL;
                    items->length = 0U;
                    items->capacity = 0U;
                    items->element_size = 0U;
                    items->string_elements = 0;
                    items->nested_elements = 0;
                }

                static inline int arraydynamic_reserve(arraydynamic *items, size_t minimum_capacity) {
                    void *new_data;
                    size_t new_capacity;
                    size_t max_capacity;

                    if (items == NULL || items->element_size == 0U) {
                        return -1;
                    }
                    if (minimum_capacity <= items->capacity) {
                        return 0;
                    }
                    max_capacity = SIZE_MAX / items->element_size;
                    if (minimum_capacity > max_capacity) {
                        return -1;
                    }

                    new_capacity = items->capacity == 0U ? (max_capacity >= 4U ? 4U : minimum_capacity) : items->capacity;
                    if (new_capacity > max_capacity) new_capacity = minimum_capacity;
                    while (new_capacity < minimum_capacity) {
                        if (new_capacity > max_capacity / 2U) {
                            new_capacity = minimum_capacity;
                            break;
                        }
                        new_capacity *= 2U;
                    }

                    if (new_capacity > max_capacity) {
                        return -1;
                    }
                    new_data = realloc(items->data, new_capacity * items->element_size);
                    if (new_data == NULL) {
                        return -1;
                    }

                    items->data = new_data;
                    items->capacity = new_capacity;
                    return 0;
                }

                static inline int arraydynamic_set_at(arraydynamic *items, size_t index, const void *value) {
                    void *slot;
                    if (items == NULL || value == NULL) {
                        return -1;
                    }
                    if (index >= items->length) {
                        return -1;
                    }
                    slot = (char *)items->data + (index * items->element_size);
                    if (items->nested_elements) return -1;
                    if (items->string_elements) {
                        const char *string_value = *(const char * const *)value;
                        char *copy = string_value == NULL ? NULL : datarabbit_strdup(string_value);
                        if (string_value != NULL && copy == NULL) return -1;
                        free(*(char **)slot);
                        memcpy(slot, &copy, sizeof(copy));
                        return 0;
                    }
                    memmove(slot, value, items->element_size);
                    return 0;
                }

                static inline int arraydynamic_get_at(const arraydynamic *items, size_t index, void *out_value) {
                    const char *slot;
                    if (items == NULL || out_value == NULL) {
                        return -1;
                    }
                    if (index >= items->length) {
                        return -1;
                    }
                    if (items->nested_elements) return -1; /* Use arraydynamic_at() for a borrowed nested array. */
                    slot = (const char *)items->data + (index * items->element_size);
                    if (items->string_elements) {
                        const char *string_value = *(const char * const *)slot;
                        memcpy(out_value, &string_value, sizeof(string_value));
                        return 0;
                    }
                    memcpy(out_value, slot, items->element_size);
                    return 0;
                }

                static inline int arraydynamic_push(arraydynamic *items, const void *value) {
                    /* value points to an element; managed strings are copied. Nested arrays use push_nested(). */
                    void *slot;
                    void *value_copy = NULL;
                    char *string_copy = NULL;
                    if (items == NULL || items->element_size == 0U || items->length == SIZE_MAX || value == NULL) return -1;
                    if (items->nested_elements) return -1;
                    if (items->string_elements) {
                        const char *text = *(const char * const *)value;
                        string_copy = text == NULL ? NULL : datarabbit_strdup(text);
                        if (text != NULL && string_copy == NULL) return -1;
                    } else {
                        value_copy = malloc(items->element_size);
                        if (value_copy == NULL) return -1;
                        memcpy(value_copy, value, items->element_size);
                    }
                    if (arraydynamic_reserve(items, items->length + 1U) != 0) {
                        free(string_copy); free(value_copy); return -1;
                    }
                    slot = (char *)items->data + (items->length * items->element_size);
                    if (items->string_elements) memcpy(slot, &string_copy, sizeof(string_copy));
                    else memcpy(slot, value_copy, items->element_size);
                    free(value_copy);
                    items->length += 1U;
                    return 0;
                }

                static inline int arraydynamic_push_nested(arraydynamic *items, arraydynamic *child) {
                    uintptr_t child_address, data_address;
                    if (items == NULL || child == NULL || items == child || !items->nested_elements || items->element_size != sizeof(arraydynamic) || child->element_size == 0U || items->length == SIZE_MAX) return -1;
                    child_address = (uintptr_t)(void *)child;
                    data_address = (uintptr_t)items->data;
                    if (items->data != NULL && child_address >= data_address && child_address - data_address < items->capacity * items->element_size) return -1;
                    if (arraydynamic_reserve(items, items->length + 1U) != 0) return -1;
                    memcpy((char *)items->data + (items->length * sizeof(arraydynamic)), child, sizeof(arraydynamic));
                    memset(child, 0, sizeof(*child));
                    items->length += 1U;
                    return 0;
                }

                static inline int arraydynamic_set_nested_at(arraydynamic *items, size_t index, arraydynamic *child) {
                    arraydynamic *target;
                    if (items == NULL || child == NULL || items == child || !items->nested_elements || items->element_size != sizeof(arraydynamic) || index >= items->length || child->element_size == 0U) return -1;
                    target = &((arraydynamic *)items->data)[index];
                    if (target == child) return 0;
                    arraydynamic_destroy(target);
                    memcpy(target, child, sizeof(*target));
                    memset(child, 0, sizeof(*child));
                    return 0;
                }

                static inline int arraydynamic_pop(arraydynamic *items, void *out_value) {
                    void *slot;
                    if (items == NULL || items->length == 0U) {
                        return -1;
                    }
                    slot = (char *)items->data + ((items->length - 1U) * items->element_size);
                    if (items->string_elements) {
                        char *string_value = *(char **)slot;
                        if (out_value != NULL) {
                            memcpy(out_value, &string_value, sizeof(string_value));
                        } else {
                            free(string_value);
                        }
                    } else if (items->nested_elements) {
                        arraydynamic *child = (arraydynamic *)slot;
                        if (out_value != NULL) {
                            memcpy(out_value, child, sizeof(*child));
                            memset(child, 0, sizeof(*child));
                        } else arraydynamic_destroy(child);
                    } else if (out_value != NULL) {
                        {
                            memcpy(out_value, slot, items->element_size);
                        }
                    }
                    items->length -= 1U;
                    if (items->length == 0U && items->capacity > 0U) {
                        free(items->data);
                        items->data = NULL;
                        items->capacity = 0U;
                    }
                    return 0;
                }

                static inline int arraydynamic_unshift(arraydynamic *items, const void *value) {
                    size_t i;
                    void *slot;
                    void *value_copy = NULL;
                    char *string_copy = NULL;
                    if (items == NULL || items->element_size == 0U || items->length == SIZE_MAX || value == NULL || items->nested_elements) return -1;
                    if (items->string_elements) {
                        const char *text = *(const char * const *)value;
                        string_copy = text == NULL ? NULL : datarabbit_strdup(text);
                        if (text != NULL && string_copy == NULL) return -1;
                    } else {
                        value_copy = malloc(items->element_size);
                        if (value_copy == NULL) return -1;
                        memcpy(value_copy, value, items->element_size);
                    }
                    if (arraydynamic_reserve(items, items->length + 1U) != 0) {
                        free(string_copy); free(value_copy); return -1;
                    }
                    for (i = items->length; i > 0U; --i) {
                        slot = (char *)items->data + (i * items->element_size);
                        memmove(slot, (const char *)items->data + ((i - 1U) * items->element_size), items->element_size);
                    }
                    slot = items->data;
                    if (items->string_elements) memcpy(slot, &string_copy, sizeof(string_copy));
                    else memcpy(slot, value_copy, items->element_size);
                    free(value_copy);
                    items->length += 1U;
                    return 0;
                }

                static inline int arraydynamic_shift(arraydynamic *items, void *out_value) {
                    size_t i;
                    if (items == NULL || items->length == 0U) {
                        return -1;
                    }
                    if (out_value != NULL) {
                        if (items->string_elements) {
                            const char *string_value = *(const char * const *)items->data;
                            memcpy(out_value, &string_value, sizeof(string_value));
                        } else {
                            memcpy(out_value, items->data, items->element_size);
                        }
                    } else if (items->string_elements) {
                        free(*(char **)items->data);
                    } else if (items->nested_elements) {
                        arraydynamic_destroy((arraydynamic *)items->data);
                    }
                    for (i = 1U; i < items->length; ++i) {
                        memcpy((char *)items->data + ((i - 1U) * items->element_size),
                            (const char *)items->data + (i * items->element_size),
                            items->element_size);
                    }
                    items->length -= 1U;
                    if (items->length == 0U && items->capacity > 0U) {
                        free(items->data);
                        items->data = NULL;
                        items->capacity = 0U;
                    }
                    return 0;
                }

                static inline int arraydynamic_includes(const arraydynamic *items, const void *value) {
                    size_t i;
                    if (items == NULL || items->nested_elements || (!items->string_elements && value == NULL)) {
                        return 0;
                    }
                    for (i = 0U; i < items->length; ++i) {
                        if (items->string_elements) {
                            const char *item_value = *(const char * const *)((const char *)items->data + (i * items->element_size));
                            const char *needle = (const char *)value;
                            if ((item_value == NULL && needle == NULL) || (item_value != NULL && needle != NULL && strcmp(item_value, needle) == 0)) {
                                return 1;
                            }
                        } else if (items->element_size == sizeof(char)) {
                            if (*(const char *)((const char *)items->data + (i * items->element_size)) == *(const char *)value) {
                                return 1;
                            }
                        } else if (memcmp((const char *)items->data + (i * items->element_size), value, items->element_size) == 0) {
                            return 1;
                        }
                    }
                    return 0;
                }

                static inline size_t arraydynamic_index_of(const arraydynamic *items, const void *value) {
                    size_t i;
                    if (items == NULL || items->nested_elements || (!items->string_elements && value == NULL)) {
                        return (size_t)-1;
                    }
                    for (i = 0U; i < items->length; ++i) {
                        if (items->string_elements) {
                            const char *item_value = *(const char * const *)((const char *)items->data + (i * items->element_size));
                            const char *needle = (const char *)value;
                            if ((item_value == NULL && needle == NULL) || (item_value != NULL && needle != NULL && strcmp(item_value, needle) == 0)) {
                                return i;
                            }
                        } else if (items->element_size == sizeof(char)) {
                            if (*(const char *)((const char *)items->data + (i * items->element_size)) == *(const char *)value) {
                                return i;
                            }
                        } else if (memcmp((const char *)items->data + (i * items->element_size), value, items->element_size) == 0) {
                            return i;
                        }
                    }
                    return (size_t)-1;
                }

                static inline int arraydynamic_string_compare(const void *left, const void *right);
                static inline void arraydynamic_destroy_strings(arraydynamic *items);

                static inline int arraydynamic_splice(arraydynamic *items, size_t index, size_t delete_count, const void *insert_values, size_t insert_count) {
                    size_t i;
                    size_t final_length;
                    size_t old_length;
                    char *target;
                    char *source;
                    void *insert_copy = NULL;

                    if (items == NULL || items->element_size == 0U || items->nested_elements) {
                        return -1;
                    }
                    old_length = items->length;
                    if (index > old_length) {
                        index = old_length;
                    }
                    if (delete_count > (old_length - index)) {
                        delete_count = old_length - index;
                    }

                    if (insert_count > 0U && insert_values == NULL) {
                        return -1;
                    }

                    if (insert_count > SIZE_MAX / items->element_size) {
                        return -1;
                    }
                    if (insert_count > SIZE_MAX - (old_length - delete_count)) {
                        return -1;
                    }
                    final_length = old_length - delete_count + insert_count;
                    if (insert_count > 0U) {
                        size_t insert_bytes = insert_count * items->element_size;
                        insert_copy = malloc(insert_bytes);
                        if (insert_copy == NULL) {
                            return -1;
                        }
                        if (items->string_elements) {
                            size_t copied = 0U;
                            for (; copied < insert_count; ++copied) {
                                const char *source = ((const char * const *)insert_values)[copied];
                                ((char **)insert_copy)[copied] = source == NULL ? NULL : datarabbit_strdup(source);
                                if (source != NULL && ((char **)insert_copy)[copied] == NULL) {
                                    while (copied > 0U) free(((char **)insert_copy)[--copied]);
                                    free(insert_copy); return -1;
                                }
                            }
                        } else memcpy(insert_copy, insert_values, insert_bytes);
                    }
                    if (arraydynamic_reserve(items, final_length) != 0) {
                        if (items->string_elements && insert_copy != NULL) {
                            for (i = 0U; i < insert_count; ++i) free(((char **)insert_copy)[i]);
                        }
                        free(insert_copy);
                        return -1;
                    }

                    if (items->string_elements) {
                        for (i = 0U; i < delete_count; ++i) free(((char **)items->data)[index + i]);
                    }
                    if (old_length > (index + delete_count)) {
                        source = (char *)items->data + ((index + delete_count) * items->element_size);
                        target = (char *)items->data + ((index + insert_count) * items->element_size);
                        memmove(target, source, (old_length - (index + delete_count)) * items->element_size);
                    }

                    if (insert_count > 0U) {
                        for (i = 0U; i < insert_count; ++i) {
                            char *slot = (char *)items->data + ((index + i) * items->element_size);
                            const char *value_ptr = (const char *)insert_copy + (i * items->element_size);
                            if (items->string_elements) {
                                char *string_value = ((char **)insert_copy)[i];
                                memcpy(slot, &string_value, sizeof(string_value));
                                ((char **)insert_copy)[i] = NULL;
                            } else {
                                memcpy(slot, value_ptr, items->element_size);
                            }
                        }
                    }

                    items->length = final_length;
                    if (items->length == 0U && items->capacity > 0U) {
                        free(items->data);
                        items->data = NULL;
                        items->capacity = 0U;
                    }
                    free(insert_copy);
                    return 0;
                }

                /* `out` must be initialized and empty. String elements are copied deeply. */
                static inline int arraydynamic_slice(const arraydynamic *items, size_t begin, size_t end, arraydynamic *out) {
                    size_t count, i;
                    arraydynamic temp;
                    if (items == NULL || out == NULL || items->element_size == 0U || items->nested_elements || out == items) return -1;
                    if (out->data != NULL || out->length != 0U || out->capacity != 0U) return -1;
                    if (begin > items->length) begin = items->length;
                    if (end > items->length) end = items->length;
                    if (begin > end) begin = end;
                    count = end - begin;
                    temp = arraydynamic_create_typed(items->element_size, items->string_elements);
                    if (count != 0U && arraydynamic_reserve(&temp, count) != 0) return -1;
                    for (i = 0U; i < count; ++i) {
                        const void *src = (const char *)items->data + ((begin + i) * items->element_size);
                        if (items->string_elements) {
                            const char *value = *(const char * const *)src;
                            if (arraydynamic_push(&temp, &value) != 0) {
                                arraydynamic_destroy_strings(&temp);
                                return -1;
                            }
                        } else if (arraydynamic_push(&temp, src) != 0) {
                            arraydynamic_destroy(&temp);
                            return -1;
                        }
                    }
                    *out = temp;
                    return 0;
                }

                static inline int arraydynamic_sort(arraydynamic *items, int (*compare)(const void *, const void *)) {
                    if (items == NULL || items->data == NULL || items->length < 2U) {
                        return 0;
                    }
                    if (compare == NULL) {
                        if (items->string_elements) {
                            compare = arraydynamic_string_compare;
                        } else {
                            return -1;
                        }
                    }
                    qsort(items->data, items->length, items->element_size, compare);
                    return 0;
                }

                static inline int arraydynamic_reverse(arraydynamic *items) {
                    size_t i;
                    size_t last;
                    unsigned char *temp = NULL;

                    if (items == NULL || items->length < 2U) {
                        return 0;
                    }

                    temp = (unsigned char *)malloc(items->element_size);
                    if (temp == NULL) {
                        return -1;
                    }

                    for (i = 0U; i < items->length / 2U; ++i) {
                        void *left = (char *)items->data + (i * items->element_size);
                        last = items->length - 1U - i;
                        void *right = (char *)items->data + (last * items->element_size);
                        if (items->string_elements) {
                            char **left_ptr = (char **)left;
                            char **right_ptr = (char **)right;
                            char *tmp = *left_ptr;
                            *left_ptr = *right_ptr;
                            *right_ptr = tmp;
                        } else {
                            memcpy(temp, left, items->element_size);
                            memcpy(left, right, items->element_size);
                            memcpy(right, temp, items->element_size);
                        }
                    }

                    free(temp);
                    return 0;
                }

                static inline int arraydynamic_string_compare(const void *left, const void *right) {
                    const char *left_value = *(const char * const *)left;
                    const char *right_value = *(const char * const *)right;
                    if (left_value == NULL && right_value == NULL) {
                        return 0;
                    }
                    if (left_value == NULL) {
                        return -1;
                    }
                    if (right_value == NULL) {
                        return 1;
                    }
                    return strcmp(left_value, right_value);
                }

                static inline void *arraydynamic_at(const arraydynamic *items, size_t index) {
                    if (items == NULL || index >= items->length) {
                        return NULL;
                    }
                    return (char *)items->data + (index * items->element_size);
                }

                static inline void arraydynamic_destroy_strings(arraydynamic *items) {
                    size_t i;
                    if (items == NULL) {
                        return;
                    }
                    if (!items->string_elements) {
                        arraydynamic_destroy(items);
                        return;
                    }
                    if (items->data == NULL) {
                        items->length = 0U;
                        items->capacity = 0U;
                        items->element_size = 0U;
                        items->string_elements = 0;
                        items->nested_elements = 0;
                        return;
                    }
                    for (i = 0U; i < items->length; ++i) {
                        char **strings = (char **)items->data;
                        free(strings[i]);
                    }
                    free(items->data);
                    items->data = NULL;
                    items->length = 0U;
                    items->capacity = 0U;
                    items->element_size = 0U;
                    items->string_elements = 0;
                    items->nested_elements = 0;
                }

                #include "datarabbit_arraydynamic.h"

                static inline arraydynamic stringdynamic_letters(const char *text) {
                    arraydynamic items = arraydynamic_create_string_elements(sizeof(char *));
                    const char *full_value;
                    size_t byte_length;
                    size_t offset = 0U;
                    if (text == NULL) { text = ""; }
                    if (!eh_utf8_validate(text)) { return items; }
                    byte_length = strlen(text);
                    full_value = text;
                    if (arraydynamic_push(&items, &full_value) != 0) {
                        return items;
                    }
                    while (offset < byte_length) {
                        uint32_t codepoint;
                        int bytes = eh_utf8_decode_one(text + offset, byte_length - offset, &codepoint);
                        char *character;
                        if (bytes < 0) { arraydynamic_destroy(&items); return arraydynamic_create_string_elements(sizeof(char *)); }
                        character = (char *)malloc((size_t)bytes + 1U);
                        if (character == NULL) { arraydynamic_destroy(&items); return arraydynamic_create_string_elements(sizeof(char *)); }
                        memcpy(character, text + offset, (size_t)bytes);
                        character[bytes] = '\0';
                        {
                            const char *character_value = character;
                            int push_result = arraydynamic_push(&items, &character_value);
                            free(character);
                            if (push_result != 0) { arraydynamic_destroy(&items); return arraydynamic_create_string_elements(sizeof(char *)); }
                        }
                        offset += (size_t)bytes;
                    }
                    return items;
                }

                static inline arraydynamic stringdynamic_word_and_letters(const char *text) {
                    return stringdynamic_letters(text);
                }

                static inline arraydynamic stringdynamic_chars(const char *text) {
                    return stringdynamic_letters(text);
                }

                static inline arraydynamic stringdynamic_split(const char *text) {
                    return stringdynamic_letters(text);
                }

                static inline arraydynamic stringdynamic_word_array(const char *text) {
                    return stringdynamic_letters(text);
                }

                #define string_define(text) string_create((text))
                #define string_make(text) string_create((text))
                #define string_word(text) stringdynamic_letters((text))
                #define string_letters(text) stringdynamic_letters((text))
                #define string_split(text) stringdynamic_letters((text))
                #define string_array_of(text) stringdynamic_letters((text))
                #define string_name(text) stringdynamic_letters((text))

                #define arraydynamic_define_1d(type, ...) \
                    ({ \
                        type __array_values[] = { __VA_ARGS__ }; \
                        arraydynamic __array = arraydynamic_create_typed(sizeof(type), _Generic(((type[]){0})[0], char *: 1, const char *: 1, default: 0)); \
                        size_t __array_index; \
                        for (__array_index = 0U; __array_index < (sizeof(__array_values) / sizeof(__array_values[0])); ++__array_index) { \
                            arraydynamic_push(&__array, &__array_values[__array_index]); \
                        } \
                        __array; \
                    })

                #define arraydynamic_define_2d(type, rows, cols, ...) \
                    ({ \
                        type * __matrix_rows[] = { __VA_ARGS__ }; \
                        size_t __matrix_row_count = (size_t)(rows); \
                        size_t __matrix_col_count = (size_t)(cols); \
                        arraydynamic __matrix = arraydynamic_create_nested(); \
                        size_t __matrix_row_index; \
                        for (__matrix_row_index = 0U; __matrix_row_index < __matrix_row_count; ++__matrix_row_index) { \
                            arraydynamic __row = arraydynamic_create_typed(sizeof(type), _Generic(((type[]){0})[0], char *: 1, const char *: 1, default: 0)); \
                            size_t __matrix_col_index; \
                            for (__matrix_col_index = 0U; __matrix_col_index < __matrix_col_count; ++__matrix_col_index) { \
                                arraydynamic_push(&__row, &__matrix_rows[__matrix_row_index][__matrix_col_index]); \
                            } \
                            arraydynamic_push_nested(&__matrix, &__row); \
                        } \
                        __matrix; \
                    })

                #define arraydynamic_define_3d(type, depth, rows, cols, literal) \
                    ({ \
                        type (*__matrix_cube_ptr)[depth][rows][cols] = &(literal); \
                        arraydynamic __matrix = arraydynamic_create_nested(); \
                        size_t __depth_index; \
                        for (__depth_index = 0U; __depth_index < (size_t)(depth); ++__depth_index) { \
                            arraydynamic __slice = arraydynamic_create_nested(); \
                            size_t __row_index; \
                            for (__row_index = 0U; __row_index < (size_t)(rows); ++__row_index) { \
                                arraydynamic __row = arraydynamic_create_typed(sizeof(type), _Generic(((type[]){0})[0], char *: 1, const char *: 1, default: 0)); \
                                size_t __col_index; \
                                for (__col_index = 0U; __col_index < (size_t)(cols); ++__col_index) { \
                                    arraydynamic_push(&__row, &(*__matrix_cube_ptr)[__depth_index][__row_index][__col_index]); \
                                } \
                                arraydynamic_push_nested(&__slice, &__row); \
                            } \
                            arraydynamic_push_nested(&__matrix, &__slice); \
                        } \
                        __matrix; \
                    })

                #define arraydynamic_define_4d(type, d1, d2, d3, d4, literal) \
                    ({ \
                        arraydynamic __root = arraydynamic_create_nested(); \
                        size_t __i; \
                        for (__i = 0U; __i < (size_t)(d1); ++__i) { \
                            arraydynamic __a = arraydynamic_create_nested(); \
                            size_t __j; \
                            for (__j = 0U; __j < (size_t)(d2); ++__j) { \
                                arraydynamic __b = arraydynamic_create_nested(); \
                                size_t __k; \
                                for (__k = 0U; __k < (size_t)(d3); ++__k) { \
                                    arraydynamic __c = arraydynamic_create_typed(sizeof(type), _Generic(((type[]){0})[0], char *: 1, const char *: 1, default: 0)); \
                                    size_t __l; \
                                    for (__l = 0U; __l < (size_t)(d4); ++__l) { \
                                        type __value = (*((type (*)[d1][d2][d3][d4])&(literal)))[__i][__j][__k][__l]; \
                                        arraydynamic_push(&__c, &__value); \
                                    } \
                                    arraydynamic_push_nested(&__b, &__c); \
                                } \
                                arraydynamic_push_nested(&__a, &__b); \
                            } \
                            arraydynamic_push_nested(&__root, &__a); \
                        } \
                        __root; \
                    })

                #define arraydynamic_define_5d(type, d1, d2, d3, d4, d5, literal) \
                    ({ \
                        arraydynamic __matrix = arraydynamic_create_nested(); \
                        size_t __i; \
                        for (__i = 0U; __i < (size_t)(d1); ++__i) { \
                            arraydynamic __a = arraydynamic_create_nested(); \
                            size_t __j; \
                            for (__j = 0U; __j < (size_t)(d2); ++__j) { \
                                arraydynamic __b = arraydynamic_create_nested(); \
                                size_t __k; \
                                for (__k = 0U; __k < (size_t)(d3); ++__k) { \
                                    arraydynamic __c = arraydynamic_create_nested(); \
                                    size_t __l; \
                                    for (__l = 0U; __l < (size_t)(d4); ++__l) { \
                                        arraydynamic __d = arraydynamic_create_typed(sizeof(type), _Generic(((type[]){0})[0], char *: 1, const char *: 1, default: 0)); \
                                        size_t __m; \
                                        for (__m = 0U; __m < (size_t)(d5); ++__m) { \
                                            type __value = (*((type (*)[d1][d2][d3][d4][d5])&(literal)))[__i][__j][__k][__l][__m]; \
                                            arraydynamic_push(&__d, &__value); \
                                        } \
                                        arraydynamic_push_nested(&__c, &__d); \
                                    } \
                                    arraydynamic_push_nested(&__b, &__c); \
                                } \
                                arraydynamic_push_nested(&__a, &__b); \
                            } \
                            arraydynamic_push_nested(&__matrix, &__a); \
                        } \
                        __matrix; \
                    })

                #define arraydynamic_define_6d(type, d1, d2, d3, d4, d5, d6, literal) \
                    ({ \
                        arraydynamic __matrix = arraydynamic_create_nested(); \
                        size_t __i; \
                        for (__i = 0U; __i < (size_t)(d1); ++__i) { \
                            arraydynamic __a = arraydynamic_create_nested(); \
                            size_t __j; \
                            for (__j = 0U; __j < (size_t)(d2); ++__j) { \
                                arraydynamic __b = arraydynamic_create_nested(); \
                                size_t __k; \
                                for (__k = 0U; __k < (size_t)(d3); ++__k) { \
                                    arraydynamic __c = arraydynamic_create_nested(); \
                                    size_t __l; \
                                    for (__l = 0U; __l < (size_t)(d4); ++__l) { \
                                        arraydynamic __d = arraydynamic_create_nested(); \
                                        size_t __m; \
                                        for (__m = 0U; __m < (size_t)(d5); ++__m) { \
                                            arraydynamic __e = arraydynamic_create_typed(sizeof(type), _Generic(((type[]){0})[0], char *: 1, const char *: 1, default: 0)); \
                                            size_t __n; \
                                            for (__n = 0U; __n < (size_t)(d6); ++__n) { \
                                                type __value = (*((type (*)[d1][d2][d3][d4][d5][d6])&(literal)))[__i][__j][__k][__l][__m][__n]; \
                                                arraydynamic_push(&__e, &__value); \
                                            } \
                                            arraydynamic_push_nested(&__d, &__e); \
                                        } \
                                        arraydynamic_push_nested(&__c, &__d); \
                                    } \
                                    arraydynamic_push_nested(&__b, &__c); \
                                } \
                                arraydynamic_push_nested(&__a, &__b); \
                            } \
                            arraydynamic_push_nested(&__matrix, &__a); \
                        } \
                        __matrix; \
                    })

                #define arraydynamic_define_7d(type, d1, d2, d3, d4, d5, d6, d7, literal) \
                    ({ \
                        arraydynamic __root = arraydynamic_create_nested(); \
                        size_t __i; \
                        for (__i = 0U; __i < (size_t)(d1); ++__i) { \
                            arraydynamic __a = arraydynamic_create_nested(); \
                            size_t __j; \
                            for (__j = 0U; __j < (size_t)(d2); ++__j) { \
                                arraydynamic __b = arraydynamic_create_nested(); \
                                size_t __k; \
                                for (__k = 0U; __k < (size_t)(d3); ++__k) { \
                                    arraydynamic __c = arraydynamic_create_nested(); \
                                    size_t __l; \
                                    for (__l = 0U; __l < (size_t)(d4); ++__l) { \
                                        arraydynamic __d = arraydynamic_create_nested(); \
                                        size_t __m; \
                                        for (__m = 0U; __m < (size_t)(d5); ++__m) { \
                                            arraydynamic __e = arraydynamic_create_nested(); \
                                            size_t __n; \
                                            for (__n = 0U; __n < (size_t)(d6); ++__n) { \
                                                arraydynamic __f = arraydynamic_create_typed(sizeof(type), _Generic(((type[]){0})[0], char *: 1, const char *: 1, default: 0)); \
                                                size_t __o; \
                                                for (__o = 0U; __o < (size_t)(d7); ++__o) { \
                                                    type __value = (*((type (*)[d1][d2][d3][d4][d5][d6][d7])&(literal)))[__i][__j][__k][__l][__m][__n][__o]; \
                                                    arraydynamic_push(&__f, &__value); \
                                                } \
                                                arraydynamic_push_nested(&__e, &__f); \
                                            } \
                                            arraydynamic_push_nested(&__d, &__e); \
                                        } \
                                        arraydynamic_push_nested(&__c, &__d); \
                                    } \
                                    arraydynamic_push_nested(&__b, &__c); \
                                } \
                                arraydynamic_push_nested(&__a, &__b); \
                            } \
                            arraydynamic_push_nested(&__root, &__a); \
                        } \
                        __root; \
                    })

                #define arraydynamic_define_8d(type, d1, d2, d3, d4, d5, d6, d7, d8, literal) \
                    ({ \
                        arraydynamic __root = arraydynamic_create_nested(); \
                        size_t __i; \
                        for (__i = 0U; __i < (size_t)(d1); ++__i) { \
                            arraydynamic __a = arraydynamic_create_nested(); \
                            size_t __j; \
                            for (__j = 0U; __j < (size_t)(d2); ++__j) { \
                                arraydynamic __b = arraydynamic_create_nested(); \
                                size_t __k; \
                                for (__k = 0U; __k < (size_t)(d3); ++__k) { \
                                    arraydynamic __c = arraydynamic_create_nested(); \
                                    size_t __l; \
                                    for (__l = 0U; __l < (size_t)(d4); ++__l) { \
                                        arraydynamic __d = arraydynamic_create_nested(); \
                                        size_t __m; \
                                        for (__m = 0U; __m < (size_t)(d5); ++__m) { \
                                            arraydynamic __e = arraydynamic_create_nested(); \
                                            size_t __n; \
                                            for (__n = 0U; __n < (size_t)(d6); ++__n) { \
                                                arraydynamic __f = arraydynamic_create_nested(); \
                                                size_t __o; \
                                                for (__o = 0U; __o < (size_t)(d7); ++__o) { \
                                                    arraydynamic __g = arraydynamic_create_typed(sizeof(type), _Generic(((type[]){0})[0], char *: 1, const char *: 1, default: 0)); \
                                                    size_t __p; \
                                                    for (__p = 0U; __p < (size_t)(d8); ++__p) { \
                                                        type __value = (*((type (*)[d1][d2][d3][d4][d5][d6][d7][d8])&(literal)))[__i][__j][__k][__l][__m][__n][__o][__p]; \
                                                        arraydynamic_push(&__g, &__value); \
                                                    } \
                                                    arraydynamic_push_nested(&__f, &__g); \
                                                } \
                                                arraydynamic_push_nested(&__e, &__f); \
                                            } \
                                            arraydynamic_push_nested(&__d, &__e); \
                                        } \
                                        arraydynamic_push_nested(&__c, &__d); \
                                    } \
                                    arraydynamic_push_nested(&__b, &__c); \
                                } \
                                arraydynamic_push_nested(&__a, &__b); \
                            } \
                            arraydynamic_push_nested(&__root, &__a); \
                        } \
                        __root; \
                    })

                #define arraydynamic_define_9d(type, d1, d2, d3, d4, d5, d6, d7, d8, d9, literal) \
                    ({ \
                        arraydynamic __root = arraydynamic_create_nested(); \
                        size_t __i; \
                        for (__i = 0U; __i < (size_t)(d1); ++__i) { \
                            arraydynamic __a = arraydynamic_create_nested(); \
                            size_t __j; \
                            for (__j = 0U; __j < (size_t)(d2); ++__j) { \
                                arraydynamic __b = arraydynamic_create_nested(); \
                                size_t __k; \
                                for (__k = 0U; __k < (size_t)(d3); ++__k) { \
                                    arraydynamic __c = arraydynamic_create_nested(); \
                                    size_t __l; \
                                    for (__l = 0U; __l < (size_t)(d4); ++__l) { \
                                        arraydynamic __d = arraydynamic_create_nested(); \
                                        size_t __m; \
                                        for (__m = 0U; __m < (size_t)(d5); ++__m) { \
                                            arraydynamic __e = arraydynamic_create_nested(); \
                                            size_t __n; \
                                            for (__n = 0U; __n < (size_t)(d6); ++__n) { \
                                                arraydynamic __f = arraydynamic_create_nested(); \
                                                size_t __o; \
                                                for (__o = 0U; __o < (size_t)(d7); ++__o) { \
                                                    arraydynamic __g = arraydynamic_create_nested(); \
                                                    size_t __p; \
                                                    for (__p = 0U; __p < (size_t)(d8); ++__p) { \
                                                        arraydynamic __h = arraydynamic_create_typed(sizeof(type), _Generic(((type[]){0})[0], char *: 1, const char *: 1, default: 0)); \
                                                        size_t __q; \
                                                        for (__q = 0U; __q < (size_t)(d9); ++__q) { \
                                                            type __value = (*((type (*)[d1][d2][d3][d4][d5][d6][d7][d8][d9])&(literal)))[__i][__j][__k][__l][__m][__n][__o][__p][__q]; \
                                                            arraydynamic_push(&__h, &__value); \
                                                        } \
                                                        arraydynamic_push_nested(&__g, &__h); \
                                                    } \
                                                    arraydynamic_push_nested(&__f, &__g); \
                                                } \
                                                arraydynamic_push_nested(&__e, &__f); \
                                            } \
                                            arraydynamic_push_nested(&__d, &__e); \
                                        } \
                                        arraydynamic_push_nested(&__c, &__d); \
                                    } \
                                    arraydynamic_push_nested(&__b, &__c); \
                                } \
                                arraydynamic_push_nested(&__a, &__b); \
                            } \
                            arraydynamic_push_nested(&__root, &__a); \
                        } \
                        __root; \
                    })

                #define arraydynamic_define_10d(type, d1, d2, d3, d4, d5, d6, d7, d8, d9, d10, literal) \
                    ({ \
                        arraydynamic __root = arraydynamic_create_nested(); \
                        size_t __i; \
                        for (__i = 0U; __i < (size_t)(d1); ++__i) { \
                            arraydynamic __a = arraydynamic_create_nested(); \
                            size_t __j; \
                            for (__j = 0U; __j < (size_t)(d2); ++__j) { \
                                arraydynamic __b = arraydynamic_create_nested(); \
                                size_t __k; \
                                for (__k = 0U; __k < (size_t)(d3); ++__k) { \
                                    arraydynamic __c = arraydynamic_create_nested(); \
                                    size_t __l; \
                                    for (__l = 0U; __l < (size_t)(d4); ++__l) { \
                                        arraydynamic __d = arraydynamic_create_nested(); \
                                        size_t __m; \
                                        for (__m = 0U; __m < (size_t)(d5); ++__m) { \
                                            arraydynamic __e = arraydynamic_create_nested(); \
                                            size_t __n; \
                                            for (__n = 0U; __n < (size_t)(d6); ++__n) { \
                                                arraydynamic __f = arraydynamic_create_nested(); \
                                                size_t __o; \
                                                for (__o = 0U; __o < (size_t)(d7); ++__o) { \
                                                    arraydynamic __g = arraydynamic_create_nested(); \
                                                    size_t __p; \
                                                    for (__p = 0U; __p < (size_t)(d8); ++__p) { \
                                                        arraydynamic __h = arraydynamic_create_nested(); \
                                                        size_t __q; \
                                                        for (__q = 0U; __q < (size_t)(d9); ++__q) { \
                                                            arraydynamic __r = arraydynamic_create_typed(sizeof(type), _Generic(((type[]){0})[0], char *: 1, const char *: 1, default: 0)); \
                                                            size_t __s; \
                                                            for (__s = 0U; __s < (size_t)(d10); ++__s) { \
                                                                type __value = (*((type (*)[d1][d2][d3][d4][d5][d6][d7][d8][d9][d10])&(literal)))[__i][__j][__k][__l][__m][__n][__o][__p][__q][__s]; \
                                                                arraydynamic_push(&__r, &__value); \
                                                            } \
                                                            arraydynamic_push_nested(&__h, &__r); \
                                                        } \
                                                        arraydynamic_push_nested(&__g, &__h); \
                                                    } \
                                                    arraydynamic_push_nested(&__f, &__g); \
                                                } \
                                                arraydynamic_push_nested(&__e, &__f); \
                                            } \
                                            arraydynamic_push_nested(&__d, &__e); \
                                        } \
                                        arraydynamic_push_nested(&__c, &__d); \
                                    } \
                                    arraydynamic_push_nested(&__b, &__c); \
                                } \
                                arraydynamic_push_nested(&__a, &__b); \
                            } \
                            arraydynamic_push_nested(&__root, &__a); \
                        } \
                        __root; \
                    })

                #define arraydynamic_make(type, ...) arraydynamic_define_1d(type, __VA_ARGS__)
                #define array_make(type, ...) arraydynamic_make(type, __VA_ARGS__)
                #define array(type, ...) arraydynamic_make(type, __VA_ARGS__)

                #define int_array(...) arraydynamic_define_1d(int, __VA_ARGS__)
                #define double_array(...) arraydynamic_define_1d(double, __VA_ARGS__)
                #define char_array(...) arraydynamic_define_1d(char, __VA_ARGS__)
                #define string_array(...) arraydynamic_define_1d(const char *, __VA_ARGS__)

                #define matrix2d_make(type, rows, cols, ...) arraydynamic_define_2d(type, rows, cols, __VA_ARGS__)
                #define matrix3d_make(type, depth, rows, cols, literal) arraydynamic_define_3d(type, depth, rows, cols, literal)
                #define m2(type, rows, cols, ...) matrix2d_make(type, rows, cols, __VA_ARGS__)
                #define m3(type, depth, rows, cols, literal) matrix3d_make(type, depth, rows, cols, literal)

        // #endregion Array dinâmica
        // <  📈 — 🐧 / > ARRAY DYNAMIC : arraydynamic 
        
            // < 🏷️ > objeto fixo
            /*
             * `object` é um registro fixo com campos conhecidos em tempo de compilação.
             * A sintaxe usa inicializadores designados de C (C99):
             * object pessoa = { .nome = "João", .idade = 20, .cidade = "Natal" };
             * Para propriedades dinâmicas, use objectdynamic.
             */
            typedef struct object {
                const char *nome;
                int idade;
                const char *cidade;
            } object;
        // < 🏷️ / > objeto fixo
        
        // < 🏷️ > objeto
                // Objeto fixo em C (campos conhecidos):
                // object pessoa = { .nome = "João", .idade = 20, .cidade = "Natal" };
                // Objeto com chaves dinâmicas: objectdynamic dados = objectdynamic_create();
                typedef enum {
                    OBJECT_TYPE_RAW = 0,
                    OBJECT_TYPE_INT,
                    OBJECT_TYPE_BOOL,
                    OBJECT_TYPE_DOUBLE,
                    OBJECT_TYPE_CHAR,
                    OBJECT_TYPE_STRING,
                    OBJECT_TYPE_NULL
                } objectdynamic_value_type;

                typedef struct objectdynamic objectdynamic;

                typedef struct {
                    char *key;
                    void *value;
                    size_t value_size;
                    objectdynamic_value_type type;
                } objectdynamic_entry;

                struct objectdynamic {
                    objectdynamic_entry *entries;
                    size_t length;
                    size_t capacity;
                    int (*set)(objectdynamic *, const char *, const void *, size_t);
                    void *(*get)(const objectdynamic *, const char *);
                    int (*has)(const objectdynamic *, const char *);
                    int (*remove)(objectdynamic *, const char *);
                    void (*destroy)(objectdynamic *);
                };

                static inline int objectdynamic_set_by_type(objectdynamic *obj, const char *key, const void *value, size_t value_size, objectdynamic_value_type type);
                static inline int objectdynamic_set(objectdynamic *obj, const char *key, const void *value, size_t value_size);
                static inline int objectdynamic_set_string(objectdynamic *obj, const char *key, const char *value);
                static inline int objectdynamic_set_int(objectdynamic *obj, const char *key, int value);
                static inline int objectdynamic_set_bool(objectdynamic *obj, const char *key, int value);
                static inline int objectdynamic_set_double(objectdynamic *obj, const char *key, double value);
                static inline int objectdynamic_set_char(objectdynamic *obj, const char *key, char value);
                static inline void *objectdynamic_get(const objectdynamic *obj, const char *key);
                static inline int objectdynamic_has(const objectdynamic *obj, const char *key);
                static inline int objectdynamic_remove(objectdynamic *obj, const char *key);
                static inline void objectdynamic_destroy(objectdynamic *obj);

                static inline objectdynamic objectdynamic_create(void) {
                    objectdynamic result;
                    result.entries = NULL;
                    result.length = 0;
                    result.capacity = 0;
                    result.set = objectdynamic_set;
                    result.get = objectdynamic_get;
                    result.has = objectdynamic_has;
                    result.remove = objectdynamic_remove;
                    result.destroy = objectdynamic_destroy;
                    return result;
                }

                #define objectdynamic_set_auto(obj_ptr, key, value) \
                    _Generic((value), \
                        int: objectdynamic_set_int, \
                        _Bool: objectdynamic_set_bool, \
                        double: objectdynamic_set_double, \
                        char: objectdynamic_set_char, \
                        char *: objectdynamic_set_string, \
                        const char *: objectdynamic_set_string)((obj_ptr), (key), (value))

                #define objectdynamic_define(k1, v1, k2, v2, k3, v3) \
                    ({ \
                        objectdynamic __obj = objectdynamic_create(); \
                        objectdynamic_set_auto(&__obj, (k1), (v1)); \
                        objectdynamic_set_auto(&__obj, (k2), (v2)); \
                        objectdynamic_set_auto(&__obj, (k3), (v3)); \
                        __obj; \
                    })

                #define obj(k1, v1, k2, v2, k3, v3) objectdynamic_define((k1), (v1), (k2), (v2), (k3), (v3))

                static inline int objectdynamic_set_by_type(objectdynamic *obj, const char *key, const void *value, size_t value_size, objectdynamic_value_type type) {
                    size_t i;
                    void *copy;
                    char *key_copy;

                    if (obj == NULL || key == NULL) { return -1; }
                    if (type != OBJECT_TYPE_NULL && (value == NULL || value_size == 0)) { return -1; }
                    if (type == OBJECT_TYPE_NULL && value_size != 0) { return -1; }

                    for (i = 0; i < obj->length; ++i) {
                        if (strcmp(obj->entries[i].key, key) == 0) {
                            if (type == OBJECT_TYPE_NULL) {
                                free(obj->entries[i].value);
                                obj->entries[i].value = NULL;
                                obj->entries[i].value_size = 0;
                                obj->entries[i].type = OBJECT_TYPE_NULL;
                                return 0;
                            }
                            copy = malloc(value_size);
                            if (copy == NULL) { return -1; }
                            memcpy(copy, value, value_size);
                            free(obj->entries[i].value);
                            obj->entries[i].value = copy;
                            obj->entries[i].value_size = value_size;
                            obj->entries[i].type = type;
                            return 0;
                        }
                    }

                    if (obj->length == obj->capacity) {
                        size_t new_capacity;
                        if (obj->capacity == 0U) new_capacity = 4U;
                        else {
                            if (obj->capacity > SIZE_MAX / 2U) { return -1; }
                            new_capacity = obj->capacity * 2U;
                        }
                        if (new_capacity > SIZE_MAX / sizeof(objectdynamic_entry)) { return -1; }
                        objectdynamic_entry *new_entries = (objectdynamic_entry *)realloc(obj->entries, new_capacity * sizeof(objectdynamic_entry));
                        if (new_entries == NULL) { return -1; }
                        obj->entries = new_entries;
                        obj->capacity = new_capacity;
                    }

                    if (strlen(key) == SIZE_MAX) { return -1; }
                    key_copy = (char *)malloc(strlen(key) + 1U);
                    if (key_copy == NULL) { return -1; }
                    strcpy(key_copy, key);

                    if (type == OBJECT_TYPE_NULL) {
                        obj->entries[obj->length].key = key_copy;
                        obj->entries[obj->length].value = NULL;
                        obj->entries[obj->length].value_size = 0;
                        obj->entries[obj->length].type = OBJECT_TYPE_NULL;
                        obj->length++;
                        return 0;
                    }

                    copy = malloc(value_size);
                    if (copy == NULL) {
                        free(key_copy);
                        return -1;
                    }
                    memcpy(copy, value, value_size);

                    obj->entries[obj->length].key = key_copy;
                    obj->entries[obj->length].value = copy;
                    obj->entries[obj->length].value_size = value_size;
                    obj->entries[obj->length].type = type;
                    obj->length++;
                    return 0;
                }

                static inline int objectdynamic_set(objectdynamic *obj, const char *key, const void *value, size_t value_size) {
                    return objectdynamic_set_by_type(obj, key, value, value_size, OBJECT_TYPE_RAW);
                }

                static inline int objectdynamic_set_string(objectdynamic *obj, const char *key, const char *value) {
                    size_t length;
                    if (obj == NULL || key == NULL || value == NULL) { return -1; }
                    length = strlen(value);
                    if (length == SIZE_MAX) { return -1; }
                    ++length;
                    return objectdynamic_set_by_type(obj, key, value, length, OBJECT_TYPE_STRING);
                }

                static inline int objectdynamic_set_int(objectdynamic *obj, const char *key, int value) {
                    return objectdynamic_set_by_type(obj, key, &value, sizeof(value), OBJECT_TYPE_INT);
                }

                static inline int objectdynamic_set_bool(objectdynamic *obj, const char *key, int value) {
                    int boolean_value = value != 0;
                    return objectdynamic_set_by_type(obj, key, &boolean_value, sizeof(boolean_value), OBJECT_TYPE_BOOL);
                }

                static inline int objectdynamic_set_double(objectdynamic *obj, const char *key, double value) {
                    return objectdynamic_set_by_type(obj, key, &value, sizeof(value), OBJECT_TYPE_DOUBLE);
                }

                static inline int objectdynamic_set_char(objectdynamic *obj, const char *key, char value) {
                    return objectdynamic_set_by_type(obj, key, &value, sizeof(value), OBJECT_TYPE_CHAR);
                }

                static inline void *objectdynamic_get(const objectdynamic *obj, const char *key) {
                    size_t i;
                    if (obj == NULL || key == NULL) { return NULL; }
                    for (i = 0; i < obj->length; ++i) {
                        if (strcmp(obj->entries[i].key, key) == 0) {
                            return obj->entries[i].value;
                        }
                    }
                    return NULL;
                }

                static inline int objectdynamic_has(const objectdynamic *obj, const char *key) {
                    size_t i;
                    if (obj == NULL || key == NULL) { return 0; }
                    for (i = 0; i < obj->length; ++i) {
                        if (strcmp(obj->entries[i].key, key) == 0) {
                            return 1;
                        }
                    }
                    return 0;
                }

                static inline int objectdynamic_remove(objectdynamic *obj, const char *key) {
                    size_t i;
                    if (obj == NULL || key == NULL) { return -1; }
                    for (i = 0; i < obj->length; ++i) {
                        if (strcmp(obj->entries[i].key, key) == 0) {
                            free(obj->entries[i].key);
                            free(obj->entries[i].value);
                            if (i + 1 < obj->length) {
                                memmove(&obj->entries[i], &obj->entries[i + 1],
                                    (obj->length - i - 1) * sizeof(objectdynamic_entry));
                            }
                            obj->length--;
                            if (obj->length > i) {
                                memset(&obj->entries[obj->length], 0, sizeof(objectdynamic_entry));
                            }
                            return 0;
                        }
                    }
                    return -1;
                }

                static inline void objectdynamic_destroy(objectdynamic *obj) {
                    size_t i;
                    if (obj == NULL) { return; }
                    for (i = 0; i < obj->length; ++i) {
                        free(obj->entries[i].key);
                        free(obj->entries[i].value);
                    }
                    free(obj->entries);
                    obj->entries = NULL;
                    obj->length = 0;
                    obj->capacity = 0;
                }

                static inline objectdynamic objectdynamic_with_string(const char *key, const char *value) {
                    objectdynamic result = objectdynamic_create();
                    if (key == NULL || value == NULL) { return result; }
                    if (objectdynamic_set_by_type(&result, key, value, strlen(value) + 1, OBJECT_TYPE_STRING) != 0) {
                        objectdynamic_destroy(&result);
                        return objectdynamic_create();
                    }
                    return result;
                }
        // < 🏷️ / > objeto



        // <  🔖  > objeto declarado com objetct my = {};

            #define OBJECTDYNAMIC_DEFAULT { NULL, 0, 0, objectdynamic_set, objectdynamic_get, objectdynamic_has, objectdynamic_remove, objectdynamic_destroy }

            static inline objectdynamic objectdynamic_init(void) {
                objectdynamic result = OBJECTDYNAMIC_DEFAULT;
                return result;
            }

        // <  🔖/ >

                // <  🗃️ >

            // 🗃️ FileBox. O identificador C é `fileBox`; o emoji não é um identificador portátil.
            // A raiz padrão é ./filebox, relativa ao diretório em que o programa é executado.
            // Defina FILEBOX_ROOT_PATH antes de incluir este header para escolher outro local.
            // Exemplo: filebox fileBox; filebox_init(&fileBox, "personage", "Alice");
            //          filebox_add_property(&fileBox, "movements");
            //          filebox_get_property(&fileBox, "movements");
            //          filebox_select_file(&fileBox, "movements/walk.txt"); filebox_close(&fileBox);
            typedef struct filebox {
                char *root_path;
                char *category_name;
                char *category_path;
                char *name_of_var;
                char *entity_path;
                char *selected_file_path;
                objectdynamic properties; /* filebox/category/name e subpastas -> caminhos completos */
            } filebox;
            typedef filebox FileBox;

            #ifndef FILEBOX_ROOT_PATH
                #define FILEBOX_ROOT_PATH "./filebox"
            #endif

            static inline int filebox_component_valid(const char *name) {
                size_t i;
                if (name == NULL || name[0] == '\0' || strcmp(name, ".") == 0 || strcmp(name, "..") == 0 || !eh_utf8_validate(name)) return 0;
                for (i = 0U; name[i] != '\0'; ++i) {
                    unsigned char ch = (unsigned char)name[i];
                    if (ch == '/' || ch < 0x20U || ch == 0x7FU) return 0;
                }
                return 1;
            }

            static inline char *filebox_join_path(const char *parent, const char *child) {
                size_t parent_length, child_length;
                char *path;
                if (parent == NULL || child == NULL) return NULL;
                parent_length = strlen(parent); child_length = strlen(child);
                if (parent_length > SIZE_MAX - 2U) return NULL;
                if (child_length > SIZE_MAX - parent_length - 2U) return NULL;
                path = (char *)malloc(parent_length + child_length + 2U);
                if (path == NULL) return NULL;
                memcpy(path, parent, parent_length);
                path[parent_length] = '/';
                memcpy(path + parent_length + 1U, child, child_length + 1U);
                return path;
            }

            static inline int filebox_ensure_directory(const char *path) {
                struct stat info;
                if (path == NULL) return -1;
                if (lstat(path, &info) == 0) return S_ISDIR(info.st_mode) ? 0 : -1;
                if (errno != ENOENT) return -1;
                if (mkdir(path, 0755) == 0) return 0;
                if (errno == EEXIST && lstat(path, &info) == 0 && S_ISDIR(info.st_mode)) return 0;
                return -1;
            }

            static inline void filebox_close(filebox *box) {
                if (box == NULL) return;
                objectdynamic_destroy(&box->properties);
                free(box->root_path); free(box->category_name); free(box->category_path);
                free(box->name_of_var); free(box->entity_path); free(box->selected_file_path);
                memset(box, 0, sizeof(*box));
            }

            static inline int filebox_add_property(filebox *box, const char *folder_name) {
                const char *existing;
                char *path;
                int result;
                if (box == NULL || box->entity_path == NULL || !filebox_component_valid(folder_name)) return -1;
                if (strcmp(folder_name, "filebox") == 0 || strcmp(folder_name, "category_name") == 0 || strcmp(folder_name, "name_of_var") == 0) return -1;
                existing = (const char *)objectdynamic_get(&box->properties, folder_name);
                if (existing != NULL) return filebox_ensure_directory(existing);
                path = filebox_join_path(box->entity_path, folder_name);
                if (path == NULL) return -1;
                result = filebox_ensure_directory(path);
                if (result == 0) result = objectdynamic_set_string(&box->properties, folder_name, path);
                free(path);
                return result;
            }

            /* Registra como propriedades as subpastas que já existem dentro da pasta da entidade. */
            static inline int filebox_refresh(filebox *box) {
                DIR *directory;
                struct dirent *entry;
                int result = 0;
                if (box == NULL || box->entity_path == NULL) return -1;
                objectdynamic_destroy(&box->properties);
                box->properties = objectdynamic_create();
                if (box->root_path == NULL || box->category_path == NULL || box->entity_path == NULL ||
                    objectdynamic_set_string(&box->properties, "filebox", box->root_path) != 0 ||
                    objectdynamic_set_string(&box->properties, "category_name", box->category_path) != 0 ||
                    objectdynamic_set_string(&box->properties, "name_of_var", box->entity_path) != 0) return -1;
                directory = opendir(box->entity_path);
                if (directory == NULL) return -1;
                for (;;) {
                    struct stat info;
                    char *path;
                    errno = 0;
                    entry = readdir(directory);
                    if (entry == NULL) { if (errno != 0) result = -1; break; }
                    if (!filebox_component_valid(entry->d_name)) continue;
                    path = filebox_join_path(box->entity_path, entry->d_name);
                    if (path == NULL) { result = -1; break; }
                    if (lstat(path, &info) == 0 && S_ISDIR(info.st_mode) &&
                        strcmp(entry->d_name, "filebox") != 0 && strcmp(entry->d_name, "category_name") != 0 && strcmp(entry->d_name, "name_of_var") != 0 &&
                        objectdynamic_set_string(&box->properties, entry->d_name, path) != 0) result = -1;
                    free(path);
                    if (result != 0) break;
                }
                closedir(directory);
                return result;
            }

            /* Cria ou seleciona ./filebox/<category_name>/<name_of_var> e carrega as propriedades existentes. */
            static inline int filebox_init(filebox *box, const char *category_name, const char *name_of_var) {
                if (box == NULL || !filebox_component_valid(category_name) || !filebox_component_valid(name_of_var)) return -1;
                memset(box, 0, sizeof(*box));
                box->properties = objectdynamic_create();
                box->root_path = datarabbit_strdup(FILEBOX_ROOT_PATH);
                box->category_name = datarabbit_strdup(category_name);
                box->name_of_var = datarabbit_strdup(name_of_var);
                if (box->root_path == NULL || box->category_name == NULL || box->name_of_var == NULL ||
                    filebox_ensure_directory(box->root_path) != 0) goto filebox_init_fail;
                box->category_path = filebox_join_path(box->root_path, box->category_name);
                if (box->category_path == NULL || filebox_ensure_directory(box->category_path) != 0) goto filebox_init_fail;
                box->entity_path = filebox_join_path(box->category_path, box->name_of_var);
                if (box->entity_path == NULL || filebox_ensure_directory(box->entity_path) != 0 || filebox_refresh(box) != 0) goto filebox_init_fail;
                return 0;
            filebox_init_fail:
                filebox_close(box);
                return -1;
            }

            static inline const char *filebox_get_property(const filebox *box, const char *folder_name) {
                if (box == NULL || folder_name == NULL) return NULL;
                return (const char *)objectdynamic_get(&box->properties, folder_name);
            }

            static inline int filebox_relative_path_valid(const char *relative_path) {
                const char *part, *cursor;
                if (relative_path == NULL || relative_path[0] == '\0' || relative_path[0] == '/' || !eh_utf8_validate(relative_path)) return 0;
                part = relative_path;
                for (cursor = relative_path; ; ++cursor) {
                    unsigned char ch = (unsigned char)*cursor;
                    if (ch == '\\' || (ch != '\0' && ch < 0x20U) || ch == 0x7FU) return 0;
                    if (ch == '/' || ch == '\0') {
                        size_t length = (size_t)(cursor - part);
                        if (length == 0U || (length == 1U && part[0] == '.') || (length == 2U && part[0] == '.' && part[1] == '.')) return 0;
                        if (ch == '\0') break;
                        part = cursor + 1;
                    }
                }
                return 1;
            }

            /* Seleciona um arquivo existente usando caminho relativo a name_of_var; o retorno pertence ao FileBox. */
            static inline const char *filebox_select_file(filebox *box, const char *relative_path) {
                const char *part, *cursor;
                char *current;
                if (box == NULL) return NULL;
                free(box->selected_file_path);
                box->selected_file_path = NULL;
                if (box->entity_path == NULL || !filebox_relative_path_valid(relative_path)) return NULL;
                current = datarabbit_strdup(box->entity_path);
                if (current == NULL) return NULL;
                part = relative_path;
                for (cursor = relative_path; ; ++cursor) {
                    if (*cursor == '/' || *cursor == '\0') {
                        size_t length = (size_t)(cursor - part);
                        char *component = (char *)malloc(length + 1U);
                        char *next;
                        struct stat info;
                        int last = (*cursor == '\0');
                        if (component == NULL) { free(current); return NULL; }
                        memcpy(component, part, length); component[length] = '\0';
                        next = filebox_join_path(current, component);
                        free(component); free(current);
                        if (next == NULL || lstat(next, &info) != 0 || (last ? !S_ISREG(info.st_mode) : !S_ISDIR(info.st_mode))) {
                            free(next); return NULL;
                        }
                        current = next;
                        if (last) break;
                        part = cursor + 1;
                    }
                }
                box->selected_file_path = current;
                return box->selected_file_path;
            }

        // <  🗃️ />


        // <  🧞‍♂️  >
            // JSON (JavaScript Object Notation)

            typedef objectdynamic json;

                static inline json json_create(void) {
                    return objectdynamic_create();
                }

                static inline int json_set(json *obj, const char *key, const void *value, size_t value_size) {
                    return objectdynamic_set(obj, key, value, value_size);
                }

                static inline int json_set_string(json *obj, const char *key, const char *value) {
                    return objectdynamic_set_string(obj, key, value);
                }

                static inline int json_set_int(json *obj, const char *key, int value) {
                    return objectdynamic_set_int(obj, key, value);
                }

                static inline int json_set_bool(json *obj, const char *key, int value) {
                    return objectdynamic_set_bool(obj, key, value);
                }

                static inline int json_set_double(json *obj, const char *key, double value) {
                    return objectdynamic_set_double(obj, key, value);
                }

                static inline int json_set_char(json *obj, const char *key, char value) {
                    return objectdynamic_set_char(obj, key, value);
                }

                static inline void *json_get(const json *obj, const char *key) {
                    return objectdynamic_get(obj, key);
                }

                static inline int json_has(const json *obj, const char *key) {
                    return objectdynamic_has(obj, key);
                }

                static inline int json_remove(json *obj, const char *key) {
                    return objectdynamic_remove(obj, key);
                }

                static inline void json_destroy(json *obj) {
                    objectdynamic_destroy(obj);
                }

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

                static inline int json_set_null(json *obj, const char *key) {
                    return objectdynamic_set_by_type(obj, key, NULL, 0, OBJECT_TYPE_NULL);
                }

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
                    while (**cursor == ' ' || **cursor == '\n' || **cursor == '\r' || **cursor == '\t') {
                        ++(*cursor);
                    }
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
                                    if (p[0] == '\0' || p[1] == '\0' || p[2] == '\0' || p[3] == '\0') {
                                        stringdynamic_destroy(&buffer); return -1;
                                    }
                                    a = eh_json_hex_digit(p[0]); b = eh_json_hex_digit(p[1]);
                                    c = eh_json_hex_digit(p[2]); d = eh_json_hex_digit(p[3]);
                                    if (a < 0 || b < 0 || c < 0 || d < 0) {
                                        stringdynamic_destroy(&buffer); return -1;
                                    }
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
                        if (*cursor == '}') {
                            ++cursor;
                            break;
                        }

                        if (json_parse_string(&cursor, &key) != 0) { return -1; }
                        json_skip_spaces(&cursor);
                        if (*cursor != ':') { free(key); return -1; }
                        ++cursor;
                        json_skip_spaces(&cursor);

                        if (*cursor == '"') {
                            if (json_parse_string(&cursor, &value) != 0) {
                                free(key);
                                return -1;
                            }
                            if (objectdynamic_set_string(obj, key, value) != 0) {
                                free(key);
                                free(value);
                                return -1;
                            }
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
                                while (*cursor >= '0' && *cursor <= '9') {
                                    ++cursor;
                                }
                            }
                            if (*cursor == 'e' || *cursor == 'E') {
                                saw_decimal_or_exponent = 1;
                                ++cursor;
                                if (*cursor == '+' || *cursor == '-') {
                                    ++cursor;
                                }
                                if (*cursor < '0' || *cursor > '9') { free(key); return -1; }
                                while (*cursor >= '0' && *cursor <= '9') {
                                    ++cursor;
                                }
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
                            if (objectdynamic_set_bool(obj, key, 1) != 0) {
                                free(key);
                                return -1;
                            }
                            cursor += 4;
                        } else if (strncmp(cursor, "false", 5) == 0) {
                            if (objectdynamic_set_bool(obj, key, 0) != 0) {
                                free(key);
                                return -1;
                            }
                            cursor += 5;
                        } else if (strncmp(cursor, "null", 4) == 0) {
                            if (objectdynamic_set_by_type(obj, key, NULL, 0, OBJECT_TYPE_NULL) != 0) {
                                free(key);
                                return -1;
                            }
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
                        if (*cursor == '}') {
                            ++cursor;
                            break;
                        }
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
                    if (json_parse_into(&parsed, text) != 0) {
                        json_destroy(&parsed);
                        return -1;
                    }
                    json_destroy(obj);
                    *obj = parsed;
                    return 0;
                }
        // <  🧞‍♂️/ >
        
        // < 🎏 >

                /* DataRabbit persistence for objects and JSON. */
                static inline int json_database_save(const json *value, const char *database_name);
                static inline int json_database_load(json *out, const char *database_name);

                /* Initialize `out` with objectdynamic_create() before loading. Objects support
                   their JSON-compatible string, int, double, and null values. RAW and CHAR values are rejected to avoid
                   changing their types during JSON conversion. */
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
                    row[0]=text; result=datarabbit_table_set_row(&db.table,0U,row,1U); if (result==0) result=datarabbit_database_save(&db);
                    datarabbit_database_free(&db); free(text); return result;
                }
                /* Initialize `out` with json_create() before loading. */
                static inline int json_database_load(json *out, const char *database_name) {
                    datarabbit_database db; const char *text; json temp; int result=-1;
                    if (out==NULL || database_name==NULL || datarabbit_database_init(&db,database_name)!=0) return -1;
                    if (datarabbit_database_load(&db)==0 && (text=datarabbit_table_get_value(&db.table,0U,0U))!=NULL) {
                        temp=json_create(); if (json_parse(&temp,text)==0) { objectdynamic_destroy(out); *out=temp; result=0; } else objectdynamic_destroy(&temp);
                    }
                    datarabbit_database_free(&db); return result;
                }

        // < 🎏 />        

        // < 🖼️ >
            // 🖼️ SVG
            // Carrega IDs de grupos <g> usados como layers (inclui SVGs do Inkscape).
            // svg_load("arte.svg") retorna 0 em sucesso; svg_layer_exists("nome") consulta um ID.
            // Chame svg_close() para liberar o documento atual. Uma nova chamada de svg_load()
            // também fecha automaticamente o documento carregado anteriormente.

            typedef struct svg_layer_entry {
                char *id;
            } svg_layer_entry;

            static char *svg_document_data = NULL;
            static svg_layer_entry *svg_layer_entries = NULL;
            static size_t svg_layer_count = 0U;

            static inline void svg_close(void) {
                size_t i;
                for (i = 0U; i < svg_layer_count; ++i) free(svg_layer_entries[i].id);
                free(svg_layer_entries);
                free(svg_document_data);
                svg_layer_entries = NULL;
                svg_document_data = NULL;
                svg_layer_count = 0U;
            }

            static inline int svg_add_layer_id(const char *begin, size_t length) {
                svg_layer_entry *grown;
                char *id;
                size_t i;
                if (length == 0U) return 0;
                if (length == SIZE_MAX || svg_layer_count == SIZE_MAX || svg_layer_count + 1U > SIZE_MAX / sizeof(*grown)) return -1;
                id = (char *)malloc(length + 1U);
                if (id == NULL) return -1;
                memcpy(id, begin, length); id[length] = '\0';
                for (i = 0U; i < svg_layer_count; ++i) {
                    if (strcmp(svg_layer_entries[i].id, id) == 0) { free(id); return 0; }
                }
                grown = (svg_layer_entry *)realloc(svg_layer_entries, (svg_layer_count + 1U) * sizeof(*grown));
                if (grown == NULL) { free(id); return -1; }
                svg_layer_entries = grown;
                svg_layer_entries[svg_layer_count++].id = id;
                return 0;
            }

            static inline int svg_load(const char *path) {
                FILE *file;
                long file_size;
                size_t bytes_read;
                const char *cursor;
                svg_close();
                if (path == NULL || (file = fopen(path, "rb")) == NULL) return -1;
                if (fseek(file, 0L, SEEK_END) != 0 || (file_size = ftell(file)) < 0L || fseek(file, 0L, SEEK_SET) != 0) { fclose(file); return -1; }
                if ((unsigned long)file_size > (unsigned long)(SIZE_MAX - 1U)) { fclose(file); return -1; }
                svg_document_data = (char *)malloc((size_t)file_size + 1U);
                if (svg_document_data == NULL) { fclose(file); return -1; }
                bytes_read = fread(svg_document_data, 1U, (size_t)file_size, file);
                fclose(file);
                if (bytes_read != (size_t)file_size) { svg_close(); return -1; }
                if (memchr(svg_document_data, '\0', bytes_read) != NULL) { svg_close(); return -1; }
                svg_document_data[bytes_read] = '\0';
                cursor = svg_document_data;
                while ((cursor = strstr(cursor, "<g")) != NULL) {
                    const char *tag_end = strchr(cursor + 2, '>');
                    const char *p;
                    if (tag_end == NULL) break;
                    if (cursor[2] != ' ' && cursor[2] != '\t' && cursor[2] != '\r' && cursor[2] != '\n' && cursor[2] != '/' && cursor[2] != '>') { cursor += 2; continue; }
                    p = cursor + 2;
                    while (p < tag_end) {
                        const char *name, *value;
                        size_t name_length;
                        char quote;
                        while (p < tag_end && (*p == ' ' || *p == '\t' || *p == '\r' || *p == '\n' || *p == '/')) ++p;
                        name = p;
                        while (p < tag_end && *p != '=' && *p != ' ' && *p != '\t' && *p != '\r' && *p != '\n' && *p != '/') ++p;
                        name_length = (size_t)(p - name);
                        while (p < tag_end && (*p == ' ' || *p == '\t' || *p == '\r' || *p == '\n')) ++p;
                        if (p >= tag_end || *p != '=') { if (p < tag_end) ++p; continue; }
                        ++p; while (p < tag_end && (*p == ' ' || *p == '\t' || *p == '\r' || *p == '\n')) ++p;
                        if (p >= tag_end) break;
                        if (*p != '\'' && *p != '"') {
                            while (p < tag_end && *p != ' ' && *p != '\t' && *p != '\r' && *p != '\n') ++p;
                            continue;
                        }
                        quote = *p++; value = p;
                        while (p < tag_end && *p != quote) ++p;
                        if (p < tag_end && name_length == 2U && name[0] == 'i' && name[1] == 'd') {
                            if (svg_add_layer_id(value, (size_t)(p - value)) != 0) { svg_close(); return -1; }
                            break;
                        }
                        if (p < tag_end) ++p;
                    }
                    cursor = tag_end + 1;
                }
                return 0;
            }

            static inline int svg_layer_exists(const char *id) {
                size_t i;
                if (id == NULL) return 0;
                for (i = 0U; i < svg_layer_count; ++i) if (strcmp(svg_layer_entries[i].id, id) == 0) return 1;
                return 0;
            }

        // < 🖼️ />

        // < 🙈 >
            //  🙈 3D MODEL
            // Integração com o Blender via linha de comando. O Blender precisa estar instalado.
            // Use eh_3d_format_from_path() para identificar .blend, .fbx, .obj, .gltf/.glb,
            // .stl, .dae e .ply. Para importar/exportar formatos, passe um script Python
            // do Blender a eh_3d_blender_run_script(); o script recebe os argumentos após "--".
            // Exemplo: eh_3d_blender_run_script("blender", "convert.py", "entrada.obj", NULL);
            // No script: import bpy, sys; args = sys.argv[sys.argv.index("--") + 1:]

            typedef enum eh_3d_format {
                EH_3D_FORMAT_UNKNOWN = 0,
                EH_3D_FORMAT_BLEND,
                EH_3D_FORMAT_FBX,
                EH_3D_FORMAT_OBJ,
                EH_3D_FORMAT_GLTF,
                EH_3D_FORMAT_GLB,
                EH_3D_FORMAT_STL,
                EH_3D_FORMAT_DAE,
                EH_3D_FORMAT_PLY
            } eh_3d_format;

            static inline int eh_3d_extension_equal(const char *a, const char *b) {
                while (*a && *b) {
                    char ca = *a++, cb = *b++;
                    if (ca >= 'A' && ca <= 'Z') ca = (char)(ca - 'A' + 'a');
                    if (cb >= 'A' && cb <= 'Z') cb = (char)(cb - 'A' + 'a');
                    if (ca != cb) return 0;
                }
                return *a == '\0' && *b == '\0';
            }

            static inline eh_3d_format eh_3d_format_from_path(const char *path) {
                const char *dot, *slash, *backslash;
                if (path == NULL) return EH_3D_FORMAT_UNKNOWN;
                dot = strrchr(path, '.');
                slash = strrchr(path, '/'); backslash = strrchr(path, '\\');
                if (dot == NULL || (slash != NULL && dot < slash) || (backslash != NULL && dot < backslash)) return EH_3D_FORMAT_UNKNOWN;
                if (eh_3d_extension_equal(dot, ".blend")) return EH_3D_FORMAT_BLEND;
                if (eh_3d_extension_equal(dot, ".fbx")) return EH_3D_FORMAT_FBX;
                if (eh_3d_extension_equal(dot, ".obj")) return EH_3D_FORMAT_OBJ;
                if (eh_3d_extension_equal(dot, ".gltf")) return EH_3D_FORMAT_GLTF;
                if (eh_3d_extension_equal(dot, ".glb")) return EH_3D_FORMAT_GLB;
                if (eh_3d_extension_equal(dot, ".stl")) return EH_3D_FORMAT_STL;
                if (eh_3d_extension_equal(dot, ".dae")) return EH_3D_FORMAT_DAE;
                if (eh_3d_extension_equal(dot, ".ply")) return EH_3D_FORMAT_PLY;
                return EH_3D_FORMAT_UNKNOWN;
            }

            /* Quote one argument for the POSIX shell; caller owns the returned string. */
            static inline char *eh_3d_shell_quote(const char *arg) {
                size_t i, n = 3U;
                char *out, *p;
                if (arg == NULL) return NULL;
                for (i = 0U; arg[i] != '\0'; ++i) {
                    size_t add = arg[i] == '\'' ? 4U : 1U;
                    if (n > SIZE_MAX - add) return NULL;
                    n += add;
                }
                out = (char *)malloc(n);
                if (out == NULL) return NULL;
                p = out; *p++ = '\'';
                for (i = 0U; arg[i] != '\0'; ++i) {
                    if (arg[i] == '\'') { *p++ = '\''; *p++ = '\\'; *p++ = '\''; *p++ = '\''; }
                    else *p++ = arg[i];
                }
                *p++ = '\''; *p = '\0';
                return out;
            }

            /* Opens a .blend project in the Blender UI. Returns the process exit status (0 on success). */
            static inline int eh_3d_blender_open(const char *blender, const char *project_path) {
                char *q_blender, *q_project;
                size_t n;
                char *command;
                int status;
                if (blender == NULL || project_path == NULL || eh_3d_format_from_path(project_path) != EH_3D_FORMAT_BLEND) return -1;
                q_blender = eh_3d_shell_quote(blender); q_project = eh_3d_shell_quote(project_path);
                if (q_blender == NULL || q_project == NULL) { free(q_blender); free(q_project); return -1; }
                n = strlen(q_blender) + strlen(q_project) + 2U;
                command = (char *)malloc(n);
                if (command == NULL) { free(q_blender); free(q_project); return -1; }
                snprintf(command, n, "%s %s", q_blender, q_project);
                status = system(command);
                free(command); free(q_blender); free(q_project);
                if (status == -1 || !WIFEXITED(status)) return -1;
                return WEXITSTATUS(status);
            }

            /* Runs a Blender Python script in background; optional input_path follows "--" in sys.argv. */
            static inline int eh_3d_blender_run_script(const char *blender, const char *script_path, const char *input_path, const char *output_path) {
                char *q_blender, *q_script, *q_input = NULL, *q_output = NULL;
                size_t n = 1U, used, length; char *command; int status, written;
                if (blender == NULL || script_path == NULL) return -1;
                q_blender = eh_3d_shell_quote(blender); q_script = eh_3d_shell_quote(script_path);
                if (input_path != NULL) q_input = eh_3d_shell_quote(input_path);
                if (output_path != NULL) q_output = eh_3d_shell_quote(output_path);
                if (q_blender == NULL || q_script == NULL || (input_path != NULL && q_input == NULL) || (output_path != NULL && q_output == NULL)) {
                    free(q_blender); free(q_script); free(q_input); free(q_output); return -1;
                }
                length = strlen(q_blender);
                if (length > SIZE_MAX - n) goto eh_3d_script_fail;
                n += length;
                length = sizeof(" --background --python ") - 1U;
                if (length > SIZE_MAX - n) goto eh_3d_script_fail;
                n += length;
                length = strlen(q_script);
                if (length > SIZE_MAX - n) goto eh_3d_script_fail;
                n += length;
                length = sizeof(" --") - 1U;
                if (length > SIZE_MAX - n) goto eh_3d_script_fail;
                n += length;
                if (q_input != NULL) { length = strlen(q_input) + 1U; if (length > SIZE_MAX - n) goto eh_3d_script_fail; n += length; }
                if (q_output != NULL) { length = strlen(q_output) + 1U; if (length > SIZE_MAX - n) goto eh_3d_script_fail; n += length; }
                command = (char *)malloc(n);
                if (command == NULL) goto eh_3d_script_fail;
                written = snprintf(command, n, "%s --background --python %s --", q_blender, q_script);
                if (written < 0 || (size_t)written >= n) { free(command); goto eh_3d_script_fail; }
                used = (size_t)written;
                if (q_input != NULL) { length = strlen(q_input); command[used++] = ' '; memcpy(command + used, q_input, length); used += length; }
                if (q_output != NULL) { length = strlen(q_output); command[used++] = ' '; memcpy(command + used, q_output, length); used += length; }
                command[used] = '\0';
                status = system(command);
                free(command); free(q_blender); free(q_script); free(q_input); free(q_output);
                if (status == -1 || !WIFEXITED(status)) return -1;
                return WEXITSTATUS(status);
            eh_3d_script_fail:
                free(q_blender); free(q_script); free(q_input); free(q_output);
                return -1;
            }

        // < 🙈 />

        





    // <  👩‍🏫/ > VARIAVEIS  


    // <  📚 > Funções EXTRAS 

        

        // < 📟 > 
            // view()
            // Em C puro não existe `obj.view()` para tipos nativos.
            // A forma segura e compatível é usar funções explícitas:
            //
            // char my_char = 'A';
            // view_char(my_char);          // mostra um char
            //
            // int values[] = {10, 20, 30};
            // arraydynamic my_array = arraydynamic_from(values, 3, sizeof(int));
            // view_array(&my_array);       // mostra os elementos do array
            //
            // objectdynamic my_objet = objectdynamic_create();
            // objectdynamic_set_string(&my_objet, "name", "Eagleheart");
            // view_objectdynamic(&my_objet); // mostra as propriedades dinâmicas
            //
            static inline void eh_view_string(const char *value) {
                if (value == NULL) {
                    printf("(null)");
                    return;
                }
                printf("\"%s\"", value);
            }

            static inline void eh_view_pointer(const void *value) {
                printf("%p", value);
            }

            static inline void eh_view_char(char value) {
                printf("'%c'", value);
            }

            static inline void eh_view_int(int value) {
                printf("%d", value);
            }

            static inline void eh_view_uint(unsigned int value) {
                printf("%u", value);
            }

            static inline void eh_view_long(long value) {
                printf("%ld", value);
            }

            static inline void eh_view_ulong(unsigned long value) {
                printf("%lu", value);
            }

            static inline void eh_view_longlong(long long value) {
                printf("%lld", value);
            }

            static inline void eh_view_ulonglong(unsigned long long value) {
                printf("%llu", value);
            }

            static inline void eh_view_double(double value) {
                printf("%g", value);
            }

            static inline void eh_view_longdouble(long double value) {
                printf("%Lg", value);
            }

            static inline void eh_view_arraydynamic(const arraydynamic *items) {
                size_t i;
                if (items == NULL) {
                    printf("(null)");
                    return;
                }

                printf("[");
                for (i = 0U; i < items->length; ++i) {
                    if (i > 0U) {
                        printf(", ");
                    }

                    if (items->string_elements) {
                        const char * const *strings = (const char * const *)items->data;
                        printf("\"%s\"", strings[i] != NULL ? strings[i] : "(null)");
                    } else if (items->element_size == sizeof(char)) {
                        printf("'%c'", ((const char *)items->data)[i]);
                    } else if (items->element_size == sizeof(int)) {
                        printf("%d", ((const int *)items->data)[i]);
                    } else if (items->element_size == sizeof(long)) {
                        printf("%ld", ((const long *)items->data)[i]);
                    } else if (items->element_size == sizeof(double)) {
                        printf("%g", ((const double *)items->data)[i]);
                    } else {
                        printf("<%zu bytes>", items->element_size);
                    }
                }
                printf("]");
            }

            static inline void eh_view_objectdynamic(const objectdynamic *obj) {
                size_t i;
                if (obj == NULL) {
                    printf("{}");
                    return;
                }

                printf("{");
                for (i = 0U; i < obj->length; ++i) {
                    if (i > 0U) {
                        printf(", ");
                    }
                    printf("\"%s\": ", obj->entries[i].key);
                    switch (obj->entries[i].type) {
                        case OBJECT_TYPE_INT:
                            printf("%d", *(const int *)obj->entries[i].value);
                            break;
                        case OBJECT_TYPE_BOOL:
                            printf("%s", *(const int *)obj->entries[i].value ? "true" : "false");
                            break;
                        case OBJECT_TYPE_DOUBLE:
                            printf("%g", *(const double *)obj->entries[i].value);
                            break;
                        case OBJECT_TYPE_CHAR:
                            printf("'%c'", *(const char *)obj->entries[i].value);
                            break;
                        case OBJECT_TYPE_STRING:
                            printf("\"%s\"", (const char *)obj->entries[i].value);
                            break;
                        case OBJECT_TYPE_NULL:
                            printf("null");
                            break;
                        case OBJECT_TYPE_RAW:
                        default:
                            printf("<raw>");
                            break;
                    }
                }
                printf("}");
            }

            static inline void view_char(char value) {
                eh_view_char(value);
            }

            static inline void view_string(const char *value) {
                eh_view_string(value);
            }

            static inline void view_array(const arraydynamic *items) {
                eh_view_arraydynamic(items);
            }

            static inline void eh_view_object(const object *value) {
                if (value == NULL) { printf("{}"); return; }
                printf("{\"nome\": \"%s\", \"idade\": %d, \"cidade\": \"%s\"}",
                    value->nome == NULL ? "" : value->nome,
                    value->idade,
                    value->cidade == NULL ? "" : value->cidade);
            }

            static inline void view_object(const object *value) {
                eh_view_object(value);
            }

            static inline void view_objectdynamic(const objectdynamic *obj) {
                eh_view_objectdynamic(obj);
            }

            static inline void show_array_value(arraydynamic items) {
                eh_view_arraydynamic(&items);
            }

            static inline void show_objectdynamic_value(objectdynamic obj) {
                eh_view_objectdynamic(&obj);
            }

            static inline void show_object_value(object obj) {
                eh_view_object(&obj);
            }

            #define show(value) _Generic((value), \
                char: eh_view_char, \
                signed char: eh_view_int, \
                unsigned char: eh_view_uint, \
                short: eh_view_int, \
                unsigned short: eh_view_uint, \
                int: eh_view_int, \
                unsigned int: eh_view_uint, \
                long: eh_view_long, \
                unsigned long: eh_view_ulong, \
                long long: eh_view_longlong, \
                unsigned long long: eh_view_ulonglong, \
                float: eh_view_double, \
                double: eh_view_double, \
                long double: eh_view_longdouble, \
                char *: eh_view_string, \
                const char *: eh_view_string, \
                arraydynamic: show_array_value, \
                object: show_object_value, \
                objectdynamic: show_objectdynamic_value, \
                default: eh_view_pointer)(value)
        // < 📟/ > 





        
        


    // <  📚/ > Funções EXTRA

    
    
    // <  📚 > Funções EXTRAS 3
        
        // < 🐇 > Funções EXTRAS
        
        //  < MAINGG >


        //  < MAINGG/ >


    // <  📚/ > Funções EXTRAS 3











    // < 👩‍🏫 > Operações  



    // <  👩‍🏫/ > Operações  



    // < 👩‍🏫 > Operações  



    // <  👩‍🏫/ > Operações  


    // < 👩‍🏫 > Operações  



    // <  👩‍🏫/ > Operações  


    // < 👩‍🏫 > Operações  



    // <  👩‍🏫/ > Operações  


        /*  COMPILADORES  */


#endif
