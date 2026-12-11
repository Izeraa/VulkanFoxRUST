//	###################################################################
/*
🐇 HareBackend.c — implementação (contrato e regras em HareBackend.h)
*/
//	###################################################################

#define _POSIX_C_SOURCE 200809L

#include "HareBackend.h"

#include <errno.h>
#include <glib/gstdio.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>

#define HLOG(...) do { fprintf(stderr, "[hare] " __VA_ARGS__); } while (0)

#define MARK        "\xE2\x99\x9C"            /* ♜ */
#define CELL_OPEN   "[" MARK " "
#define CELL_CLOSE  " " MARK "]"
#define MARK_PAD    4U                        /* "♜ " ou " ♜": 3 bytes + 1 espaço */
#define MAX_FILE    (8 * 1024 * 1024)
#define MAX_DEPTH   16
#define SCHEMA_FILE "Class.txt"
#define PROPS_FILE  "Properties.txt"

unsigned hare_abi_version(void) { return HARE_ABI_VERSION; }

const char *hare_strerror(int status) {
    switch (status) {
        case HARE_OK:            return "ok";
        case HARE_ERR_ARG:       return "argumento inválido";
        case HARE_ERR_NOT_FOUND: return "não encontrado";
        case HARE_ERR_TYPE:      return "valor não é do tipo da propriedade";
        case HARE_ERR_RANGE:     return "valor fora da faixa permitida";
        case HARE_ERR_IO:        return "erro de leitura/gravação";
        case HARE_ERR_STATE:     return "usado na hora errada";
        case HARE_ERR_MEM:       return "sem memória";
        default:                 return "erro desconhecido";
    }
}

/* ===================================================================
🧰 Nomes
=================================================================== */

/* Mesma regra do Turtle: 1..255 bytes, sem '/', '\', controle, "." ".." ou '-'
   no começo; sem espaço nas pontas; UTF-8 válido. */
static gboolean valid_name(const char *n) {
    gsize len, i;
    if (n == NULL) return FALSE;
    len = strlen(n);
    if (len == 0 || len > 255) return FALSE;
    if (n[0] == '-' || n[0] == ' ' || n[len - 1] == ' ') return FALSE;
    if (strcmp(n, ".") == 0 || strcmp(n, "..") == 0) return FALSE;
    for (i = 0; i < len; i++) {
        unsigned char c = (unsigned char)n[i];
        if (c < 0x20 || c == 0x7F || c == '/' || c == '\\') return FALSE;
    }
    return g_utf8_validate(n, (gssize)len, NULL);
}

/* Nome de classe -> pedaço válido para nome de GType (letras/dígitos; resto vira _HH). */
static char *mangle(const char *s) {
    GString *g = g_string_new(NULL);
    for (; *s; s++) {
        unsigned char c = (unsigned char)*s;
        if (g_ascii_isalnum(c)) g_string_append_c(g, (char)c);
        else g_string_append_printf(g, "_%02X", c);
    }
    return g_string_free(g, FALSE);
}

/* ===================================================================
📄 Formato de células do DataRabbit:  [♜ valor ♜][♜ valor ♜]
   Escapes dentro do valor: \\ \[ \] \n \r \t \xHH   (idêntico ao DataRabbit.h)
=================================================================== */

static int hexv(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    return -1;
}

/* Lê uma célula em line[*pos]. Devolve o texto novo (g_free) ou NULL se inválida. */
static char *cell_parse(const char *line, gsize len, gsize *pos) {
    gsize p = *pos;
    GString *raw;
    gboolean closed = FALSE;
    char *out = NULL;

    if (p >= len || line[p] != '[') return NULL;
    p++;
    raw = g_string_sized_new(len - p + 1U);
    while (p < len) {
        unsigned char ch = (unsigned char)line[p++];
        if (ch == ']') { closed = TRUE; break; }
        if (ch == '\\') {
            if (p >= len) goto bad;
            ch = (unsigned char)line[p++];
            switch (ch) {
                case 'n': ch = '\n'; break;
                case 'r': ch = '\r'; break;
                case 't': ch = '\t'; break;
                case '\\': case '[': case ']': break;
                case 'x': {
                    int hi, lo;
                    if (p + 1U >= len) goto bad;
                    hi = hexv(line[p]);
                    lo = hexv(line[p + 1U]);
                    if (hi < 0 || lo < 0) goto bad;
                    ch = (unsigned char)((hi << 4) | lo);
                    p += 2U;
                    if (ch == 0U) goto bad;
                    break;
                }
                default: goto bad;
            }
        }
        g_string_append_c(raw, (char)ch);
    }
    if (!closed || raw->len < 2U * MARK_PAD) goto bad;
    if (memcmp(raw->str, MARK " ", MARK_PAD) != 0) goto bad;
    if (memcmp(raw->str + raw->len - MARK_PAD, " " MARK, MARK_PAD) != 0) goto bad;
    if (!g_utf8_validate(raw->str + MARK_PAD, (gssize)(raw->len - 2U * MARK_PAD), NULL)) goto bad;
    out = g_strndup(raw->str + MARK_PAD, raw->len - 2U * MARK_PAD);
    *pos = p;
bad:
    g_string_free(raw, TRUE);
    return out;
}

/* "[..][..]" -> GPtrArray de char*. NULL se a linha é inválida. */
static GPtrArray *row_parse(const char *line, gsize len) {
    GPtrArray *cells = g_ptr_array_new_with_free_func(g_free);
    gsize pos = 0;
    while (pos < len) {
        char *c = cell_parse(line, len, &pos);
        if (c == NULL) { g_ptr_array_unref(cells); return NULL; }
        g_ptr_array_add(cells, c);
    }
    return cells;
}

/* Lê um arquivo de células. Arquivo inexistente = lista vazia (sem erro). Linhas
   inválidas são puladas e contadas em *bad. *io_err = 1 se não deu para ler.
   Devolve sempre uma lista (de GPtrArray de char*). */
static GPtrArray *cells_read(const char *path, int *bad, int *io_err) {
    GPtrArray *rows = g_ptr_array_new_with_free_func((GDestroyNotify)g_ptr_array_unref);
    GStatBuf st;
    gchar *data = NULL;
    gsize size = 0, i = 0;

    *bad = 0;
    *io_err = 0;
    if (g_stat(path, &st) != 0) {
        if (errno != ENOENT) *io_err = 1;
        return rows;
    }
    if (!S_ISREG(st.st_mode) || st.st_size > MAX_FILE) { *io_err = 1; return rows; }
    if (!g_file_get_contents(path, &data, &size, NULL)) { *io_err = 1; return rows; }

    while (i < size) {
        const char *nl = memchr(data + i, '\n', size - i);
        gsize end = nl ? (gsize)(nl - data) : size;
        gsize len = end - i;
        if (len > 0 && data[i + len - 1U] == '\r') len--;
        if (len > 0) {
            GPtrArray *r = row_parse(data + i, len);
            if (r != NULL) g_ptr_array_add(rows, r);
            else (*bad)++;
        }
        i = end + 1U;
    }
    g_free(data);
    return rows;
}

static void cell_append(GString *s, const char *v) {
    static const char hex[] = "0123456789ABCDEF";
    const unsigned char *c = (const unsigned char *)(v ? v : "");
    g_string_append(s, CELL_OPEN);
    for (; *c; c++) {
        switch (*c) {
            case '\\': g_string_append(s, "\\\\"); break;
            case '[':  g_string_append(s, "\\[");  break;
            case ']':  g_string_append(s, "\\]");  break;
            case '\n': g_string_append(s, "\\n");  break;
            case '\r': g_string_append(s, "\\r");  break;
            case '\t': g_string_append(s, "\\t");  break;
            default:
                if (*c < 0x20U || *c == 0x7FU) {
                    g_string_append(s, "\\x");
                    g_string_append_c(s, hex[*c >> 4U]);
                    g_string_append_c(s, hex[*c & 0x0FU]);
                } else {
                    g_string_append_c(s, (char)*c);
                }
        }
    }
    g_string_append(s, CELL_CLOSE);
}

static void row_append2(GString *s, const char *a, const char *b) {
    cell_append(s, a);
    cell_append(s, b);
    g_string_append_c(s, '\n');
}

/* ===================================================================
🔢 Texto <-> valor tipado
=================================================================== */

typedef enum { HK_STRING, HK_INT, HK_DOUBLE, HK_BOOL } HareKind;

static gboolean parse_int(const char *t, gint64 *out) {
    char *s = g_strstrip(g_strdup(t)), *end = NULL;
    gboolean ok = FALSE;
    if (*s != '\0') {
        gint64 v;
        errno = 0;
        v = g_ascii_strtoll(s, &end, 10);
        if (errno == 0 && end != NULL && *end == '\0') { *out = v; ok = TRUE; }
    }
    g_free(s);
    return ok;
}

static gboolean parse_double(const char *t, double *out) {
    char *s = g_strstrip(g_strdup(t)), *end = NULL;
    gboolean ok = FALSE;
    if (*s != '\0') {
        double v;
        errno = 0;
        v = g_ascii_strtod(s, &end);
        if (errno == 0 && end != NULL && *end == '\0' && isfinite(v)) { *out = v; ok = TRUE; }
    }
    g_free(s);
    return ok;
}

static gboolean parse_bool(const char *t, gboolean *out) {
    char *s = g_strstrip(g_strdup(t));
    gboolean ok = TRUE;
    if (g_ascii_strcasecmp(s, "true") == 0 || strcmp(s, "1") == 0) *out = TRUE;
    else if (g_ascii_strcasecmp(s, "false") == 0 || strcmp(s, "0") == 0) *out = FALSE;
    else ok = FALSE;
    g_free(s);
    return ok;
}

/* Texto -> GValue do tipo da propriedade, já validado (tipo e faixa).
   0 = ok (quem chamou faz g_value_unset); erro = HARE_ERR_TYPE/RANGE e *out fica zerado. */
static int value_from_text(GParamSpec *ps, const char *text, GValue *out) {
    GType t = G_PARAM_SPEC_VALUE_TYPE(ps);
    g_value_init(out, t);
    if (t == G_TYPE_STRING) {
        if (!g_utf8_validate(text, -1, NULL)) goto type_err;
        g_value_set_string(out, text);
    } else if (t == G_TYPE_INT) {
        gint64 v;
        if (!parse_int(text, &v)) goto type_err;
        if (v < G_MININT || v > G_MAXINT) goto range_err;
        g_value_set_int(out, (gint)v);
    } else if (t == G_TYPE_DOUBLE) {
        double v;
        if (!parse_double(text, &v)) goto type_err;
        g_value_set_double(out, v);
    } else if (t == G_TYPE_BOOLEAN) {
        gboolean v;
        if (!parse_bool(text, &v)) goto type_err;
        g_value_set_boolean(out, v);
    } else {
        goto type_err;
    }
    if (g_param_value_validate(ps, out)) goto range_err;   /* TRUE = teria sido corrigido = fora da faixa */
    return HARE_OK;
type_err:
    g_value_unset(out);
    return HARE_ERR_TYPE;
range_err:
    g_value_unset(out);
    return HARE_ERR_RANGE;
}

static char *double_to_text(double d) {
    char buf[G_ASCII_DTOSTR_BUF_SIZE];
    int prec;
    for (prec = 15; prec <= 17; prec++) {              /* o mais curto que volta igual */
        char fmt[8];
        g_snprintf(fmt, sizeof fmt, "%%.%dg", prec);
        g_ascii_formatd(buf, sizeof buf, fmt, d);
        if (g_ascii_strtod(buf, NULL) == d) break;
    }
    return g_strdup(buf);
}

static char *value_to_text(const GValue *v) {
    GType t = G_VALUE_TYPE(v);
    if (t == G_TYPE_STRING)  { const char *s = g_value_get_string(v); return g_strdup(s ? s : ""); }
    if (t == G_TYPE_INT)     return g_strdup_printf("%d", g_value_get_int(v));
    if (t == G_TYPE_DOUBLE)  return double_to_text(g_value_get_double(v));
    if (t == G_TYPE_BOOLEAN) return g_strdup(g_value_get_boolean(v) ? "true" : "false");
    return NULL;
}

/* ===================================================================
🏷️  Rótulo e ordem de cada propriedade (guardados no próprio GParamSpec)
=================================================================== */

static gint prop_counter = 0;

static GQuark label_quark(void) { return g_quark_from_static_string("hare-label"); }
static GQuark index_quark(void) { return g_quark_from_static_string("hare-index"); }

/* Nome como foi escrito no Class.txt (o GLib troca '_' por '-' no nome interno). */
static const char *prop_label(GParamSpec *ps) {
    const char *l = (const char *)g_param_spec_get_qdata(ps, label_quark());
    return l ? l : ps->name;
}

static gint prop_cmp(gconstpointer a, gconstpointer b) {
    gsize ia = GPOINTER_TO_SIZE(g_param_spec_get_qdata(*(GParamSpec *const *)a, index_quark()));
    gsize ib = GPOINTER_TO_SIZE(g_param_spec_get_qdata(*(GParamSpec *const *)b, index_quark()));
    return (ia > ib) - (ia < ib);
}

/* Propriedades da classe em ordem estável: pai primeiro, depois a ordem do Class.txt. */
static GParamSpec **sorted_props(GObjectClass *c, guint *n) {
    GParamSpec **ps = g_object_class_list_properties(c, n);
    if (ps != NULL && *n > 1U) qsort(ps, *n, sizeof(GParamSpec *), (int (*)(const void *, const void *))prop_cmp);
    return ps;
}

/* ===================================================================
🧱 HareObject — a base de todo Subject
=================================================================== */

typedef struct { char *key; char *value; } HareKV;

typedef struct {
    char       *class_name;
    char       *name;
    char       *dir;
    GHashTable *values;     /* nome interno da propriedade -> GValue*            */
    GPtrArray  *extras;     /* HareKV*: chaves que o esquema não conhece         */
    gboolean    dirty;
    gboolean    loading;    /* lendo do disco: não marca sujo                    */
    int         bad_lines;  /* linhas inválidas vistas ao ler                    */
    gboolean    protect;    /* não deu para ler o arquivo: não sobrescrever      */
} HareObjectPrivate;

G_DEFINE_TYPE_WITH_PRIVATE(HareObject, hare_object, G_TYPE_OBJECT)

static void value_free(gpointer p) {
    GValue *v = (GValue *)p;
    g_value_unset(v);
    g_free(v);
}

static void kv_free(gpointer p) {
    HareKV *kv = (HareKV *)p;
    g_free(kv->key);
    g_free(kv->value);
    g_free(kv);
}

static void hare_object_set_property(GObject *obj, guint id, const GValue *value, GParamSpec *pspec) {
    HareObjectPrivate *p = hare_object_get_instance_private((HareObject *)obj);
    GValue *old = (GValue *)g_hash_table_lookup(p->values, pspec->name);
    gboolean changed;
    (void)id;

    if (old != NULL) {
        changed = g_param_values_cmp(pspec, old, value) != 0;
        if (changed) g_value_copy(value, old);
    } else {
        GValue def = G_VALUE_INIT;
        GValue *nv = g_new0(GValue, 1);
        g_value_init(&def, pspec->value_type);
        g_param_value_set_default(pspec, &def);
        changed = g_param_values_cmp(pspec, &def, value) != 0;
        g_value_unset(&def);
        g_value_init(nv, pspec->value_type);
        g_value_copy(value, nv);
        g_hash_table_insert(p->values, (gpointer)pspec->name, nv);
    }
    if (changed && !p->loading) {
        p->dirty = TRUE;
        g_object_notify_by_pspec(obj, pspec);        /* G_PARAM_EXPLICIT_NOTIFY */
    }
}

static void hare_object_get_property(GObject *obj, guint id, GValue *value, GParamSpec *pspec) {
    HareObjectPrivate *p = hare_object_get_instance_private((HareObject *)obj);
    GValue *v = (GValue *)g_hash_table_lookup(p->values, pspec->name);
    (void)id;
    if (v != NULL) g_value_copy(v, value);
    else g_param_value_set_default(pspec, value);
}

static void hare_object_finalize(GObject *obj) {
    HareObjectPrivate *p = hare_object_get_instance_private((HareObject *)obj);
    g_free(p->class_name);
    g_free(p->name);
    g_free(p->dir);
    if (p->values) g_hash_table_destroy(p->values);
    if (p->extras) g_ptr_array_free(p->extras, TRUE);
    G_OBJECT_CLASS(hare_object_parent_class)->finalize(obj);
}

static void hare_object_class_init(HareObjectClass *klass) {
    GObjectClass *oc = G_OBJECT_CLASS(klass);
    oc->set_property = hare_object_set_property;
    oc->get_property = hare_object_get_property;
    oc->finalize     = hare_object_finalize;
}

static void hare_object_init(HareObject *self) {
    HareObjectPrivate *p = hare_object_get_instance_private(self);
    p->values = g_hash_table_new_full(g_str_hash, g_str_equal, NULL, value_free);
    p->extras = g_ptr_array_new_with_free_func(kv_free);
}

/* ===================================================================
📚 Classes (Category) — esquema, herança e registro do GType
=================================================================== */

typedef struct {
    char    *name;
    HareKind kind;
    char    *def, *min, *max, *desc;     /* sempre != NULL ("" quando faltam) */
} HareProp;

typedef enum { CS_TODO, CS_BUSY, CS_OK, CS_FAILED } ClassState;

typedef struct {
    char      *name;
    char      *dir;
    char      *parent;      /* NULL se não herda */
    GPtrArray *props;       /* HareProp* */
    GType      type;
    ClassState state;
} ClassInfo;

struct _HareBackend {
    GHashTable *classes;    /* nome -> ClassInfo* */
    GPtrArray  *order;      /* nomes na ordem de declaração (emprestados) */
    guint       ctx_id;
};

static gint ctx_counter = 0;

static void prop_free(gpointer p) {
    HareProp *hp = (HareProp *)p;
    g_free(hp->name); g_free(hp->def); g_free(hp->min); g_free(hp->max); g_free(hp->desc);
    g_free(hp);
}

static void class_free(gpointer p) {
    ClassInfo *ci = (ClassInfo *)p;
    g_free(ci->name); g_free(ci->dir); g_free(ci->parent);
    if (ci->props) g_ptr_array_free(ci->props, TRUE);
    g_free(ci);
}

#define PARAM_FLAGS (G_PARAM_READWRITE | G_PARAM_EXPLICIT_NOTIFY)

/* Monta o GParamSpec de uma linha do esquema. NULL + *why se a linha é inválida.
   Tudo é conferido ANTES de chamar o GLib, que abortaria/avisaria em valores ruins. */
static GParamSpec *make_pspec(const HareProp *hp, const char **why) {
    GParamSpec *ps = NULL;
    const char *blurb = hp->desc[0] ? hp->desc : NULL;

    if (!g_param_spec_is_valid_name(hp->name)) { *why = "nome inválido (letra primeiro; letras, dígitos, '-' e '_')"; return NULL; }

    switch (hp->kind) {
    case HK_STRING:
        if (!g_utf8_validate(hp->def, -1, NULL)) { *why = "padrão não é UTF-8"; return NULL; }
        ps = g_param_spec_string(hp->name, hp->name, blurb, hp->def, PARAM_FLAGS);
        break;
    case HK_INT: {
        gint64 mn = G_MININT, mx = G_MAXINT, df = 0;
        if (hp->min[0] && !parse_int(hp->min, &mn)) { *why = "min não é inteiro"; return NULL; }
        if (hp->max[0] && !parse_int(hp->max, &mx)) { *why = "max não é inteiro"; return NULL; }
        if (mn < G_MININT || mx > G_MAXINT)         { *why = "min/max fora do limite de int"; return NULL; }
        if (mn > mx)                                { *why = "min maior que max"; return NULL; }
        if (hp->def[0]) { if (!parse_int(hp->def, &df)) { *why = "padrão não é inteiro"; return NULL; } }
        else df = (0 < mn) ? mn : (0 > mx ? mx : 0);
        if (df < mn || df > mx)                     { *why = "padrão fora de min..max"; return NULL; }
        ps = g_param_spec_int(hp->name, hp->name, blurb, (gint)mn, (gint)mx, (gint)df, PARAM_FLAGS);
        break;
    }
    case HK_DOUBLE: {
        double mn = -G_MAXDOUBLE, mx = G_MAXDOUBLE, df = 0.0;
        if (hp->min[0] && !parse_double(hp->min, &mn)) { *why = "min não é número"; return NULL; }
        if (hp->max[0] && !parse_double(hp->max, &mx)) { *why = "max não é número"; return NULL; }
        if (mn > mx)                                   { *why = "min maior que max"; return NULL; }
        if (hp->def[0]) { if (!parse_double(hp->def, &df)) { *why = "padrão não é número"; return NULL; } }
        else df = (0.0 < mn) ? mn : (0.0 > mx ? mx : 0.0);
        if (df < mn || df > mx)                        { *why = "padrão fora de min..max"; return NULL; }
        ps = g_param_spec_double(hp->name, hp->name, blurb, mn, mx, df, PARAM_FLAGS);
        break;
    }
    case HK_BOOL: {
        gboolean df = FALSE;
        if (hp->def[0] && !parse_bool(hp->def, &df)) { *why = "padrão não é true/false/1/0"; return NULL; }
        ps = g_param_spec_boolean(hp->name, hp->name, blurb, df, PARAM_FLAGS);
        break;
    }
    }
    if (ps == NULL) { *why = "o GLib recusou a propriedade"; return NULL; }
    g_param_spec_set_qdata_full(ps, label_quark(), g_strdup(hp->name), g_free);
    g_param_spec_set_qdata(ps, index_quark(), GSIZE_TO_POINTER((gsize)g_atomic_int_add(&prop_counter, 1) + 1U));
    return ps;
}

/* Roda uma vez por classe, dentro do g_type_class_ref (feito em build_one). */
static void dyn_class_init(gpointer klass, gpointer data) {
    GObjectClass *oc = (GObjectClass *)klass;
    ClassInfo *ci = (ClassInfo *)data;
    guint i, id = 1;

    /* O GObject ZERA set_property/get_property em toda classe derivada; quem
       instala propriedades precisa defini-los de novo. */
    oc->set_property = hare_object_set_property;
    oc->get_property = hare_object_get_property;

    for (i = 0; i < ci->props->len; i++) {
        const HareProp *hp = (const HareProp *)g_ptr_array_index(ci->props, i);
        const char *why = NULL;
        GParamSpec *ps = make_pspec(hp, &why);
        if (ps == NULL) { HLOG("⚠️  %s.%s ignorada: %s\n", ci->name, hp->name, why); continue; }
        if (g_object_class_find_property(oc, ps->name) != NULL) {
            HLOG("⚠️  %s.%s ignorada: já existe nesta classe ou na que ela herda\n", ci->name, hp->name);
            g_param_spec_ref_sink(ps);
            g_param_spec_unref(ps);
            continue;
        }
        g_object_class_install_property(oc, id++, ps);
    }
}

static gboolean kind_from_text(const char *t, HareKind *k) {
    if (g_ascii_strcasecmp(t, "string") == 0) *k = HK_STRING;
    else if (g_ascii_strcasecmp(t, "int") == 0) *k = HK_INT;
    else if (g_ascii_strcasecmp(t, "double") == 0) *k = HK_DOUBLE;
    else if (g_ascii_strcasecmp(t, "bool") == 0) *k = HK_BOOL;
    else return FALSE;
    return TRUE;
}

static const char *cell_at(const GPtrArray *row, guint i) {
    return i < row->len ? (const char *)g_ptr_array_index(row, i) : "";
}

/* Lê <dir>/Class.txt: preenche ci->parent e ci->props. Linhas ruins são puladas. */
static void read_schema(ClassInfo *ci) {
    char *path = g_build_filename(ci->dir, SCHEMA_FILE, NULL);
    int bad = 0, io = 0;
    GPtrArray *rows = cells_read(path, &bad, &io);
    guint i;

    if (io) HLOG("⚠️  %s: não consegui ler %s (classe sem propriedades)\n", ci->name, path);
    if (bad) HLOG("⚠️  %s: %d linha(s) inválida(s) em %s foram ignoradas\n", ci->name, bad, SCHEMA_FILE);

    for (i = 0; i < rows->len; i++) {
        const GPtrArray *row = (const GPtrArray *)g_ptr_array_index(rows, i);
        const char *c0 = cell_at(row, 0);
        HareProp *hp;
        HareKind kind;
        guint j;
        gboolean dup = FALSE;

        if (c0[0] == '#') continue;                                   /* comentário */
        if (strcmp(c0, "@parent") == 0) {
            const char *pn = cell_at(row, 1);
            if (valid_name(pn)) { g_free(ci->parent); ci->parent = g_strdup(pn); }
            else HLOG("⚠️  %s: @parent inválido, ignorado\n", ci->name);
            continue;
        }
        if (row->len < 2U) { HLOG("⚠️  %s: linha '%s' sem tipo, ignorada\n", ci->name, c0); continue; }
        if (!kind_from_text(cell_at(row, 1), &kind)) {
            HLOG("⚠️  %s.%s ignorada: tipo '%s' desconhecido (use string, int, double ou bool)\n", ci->name, c0, cell_at(row, 1));
            continue;
        }
        for (j = 0; j < ci->props->len; j++)
            if (strcmp(((const HareProp *)g_ptr_array_index(ci->props, j))->name, c0) == 0) dup = TRUE;
        if (dup) { HLOG("⚠️  %s.%s repetida no %s, ignorada\n", ci->name, c0, SCHEMA_FILE); continue; }

        hp = g_new0(HareProp, 1);
        hp->name = g_strdup(c0);
        hp->kind = kind;
        hp->def  = g_strdup(cell_at(row, 2));
        hp->min  = g_strdup(cell_at(row, 3));
        hp->max  = g_strdup(cell_at(row, 4));
        hp->desc = g_strdup(cell_at(row, 5));
        g_ptr_array_add(ci->props, hp);
    }
    g_ptr_array_free(rows, TRUE);
    g_free(path);
}

static gboolean build_one(HareBackend *h, ClassInfo *ci, int depth) {
    GType parent_type = HARE_TYPE_OBJECT;
    GTypeInfo ti;
    char *mg, *tn;

    if (ci->state == CS_OK) return TRUE;
    if (ci->state == CS_FAILED) return FALSE;
    if (ci->state == CS_BUSY) { HLOG("❌ %s: herança em ciclo\n", ci->name); ci->state = CS_FAILED; return FALSE; }
    if (depth > MAX_DEPTH) { HLOG("❌ %s: herança funda demais (máx. %d)\n", ci->name, MAX_DEPTH); ci->state = CS_FAILED; return FALSE; }

    ci->state = CS_BUSY;
    read_schema(ci);

    if (ci->parent != NULL) {
        ClassInfo *pi = (ClassInfo *)g_hash_table_lookup(h->classes, ci->parent);
        if (pi == NULL) { HLOG("❌ %s: a classe-pai '%s' não foi declarada\n", ci->name, ci->parent); ci->state = CS_FAILED; return FALSE; }
        if (!build_one(h, pi, depth + 1)) { HLOG("❌ %s: a classe-pai '%s' não ficou pronta\n", ci->name, ci->parent); ci->state = CS_FAILED; return FALSE; }
        parent_type = pi->type;
    }

    mg = mangle(ci->name);
    tn = g_strdup_printf("HareObj%u_%s", h->ctx_id, mg);
    g_free(mg);
    if (g_type_from_name(tn) != 0) { HLOG("❌ %s: o GLib já tem um tipo '%s'\n", ci->name, tn); g_free(tn); ci->state = CS_FAILED; return FALSE; }

    memset(&ti, 0, sizeof ti);
    ti.class_size    = sizeof(HareObjectClass);
    ti.class_init    = dyn_class_init;
    ti.class_data    = ci;
    ti.instance_size = sizeof(HareObject);
    ci->type = g_type_register_static(parent_type, tn, &ti, 0);
    g_free(tn);
    if (ci->type == 0) { HLOG("❌ %s: o GLib recusou registrar o tipo\n", ci->name); ci->state = CS_FAILED; return FALSE; }

    g_type_class_ref(ci->type);        /* roda o dyn_class_init agora; a classe fica no GLib */
    ci->state = CS_OK;
    return TRUE;
}

/* ===================================================================
🐇 API — contexto e classes
=================================================================== */

HareBackend *hare_new(void) {
    HareBackend *h = g_new0(HareBackend, 1);
    h->classes = g_hash_table_new_full(g_str_hash, g_str_equal, NULL, class_free);
    h->order   = g_ptr_array_new();
    h->ctx_id  = (guint)g_atomic_int_add(&ctx_counter, 1) + 1U;
    return h;
}

void hare_free(HareBackend *h) {
    if (h == NULL) return;
    g_hash_table_destroy(h->classes);
    g_ptr_array_free(h->order, TRUE);
    g_free(h);
}

int hare_class_declare(HareBackend *h, const char *name, const char *dir) {
    ClassInfo *ci;
    if (h == NULL || dir == NULL) return HARE_ERR_ARG;
    if (!valid_name(name)) { HLOG("❌ nome de classe inválido\n"); return HARE_ERR_ARG; }
    if (!g_file_test(dir, G_FILE_TEST_IS_DIR)) { HLOG("❌ %s: a pasta '%s' não existe\n", name, dir); return HARE_ERR_NOT_FOUND; }

    ci = (ClassInfo *)g_hash_table_lookup(h->classes, name);
    if (ci != NULL) {
        if (strcmp(ci->dir, dir) == 0) return 1;
        HLOG("❌ %s já foi declarada com outra pasta\n", name);
        return HARE_ERR_STATE;
    }
    ci = g_new0(ClassInfo, 1);
    ci->name  = g_strdup(name);
    ci->dir   = g_strdup(dir);
    ci->props = g_ptr_array_new_with_free_func(prop_free);
    ci->state = CS_TODO;
    g_hash_table_insert(h->classes, ci->name, ci);
    g_ptr_array_add(h->order, ci->name);
    return HARE_OK;
}

int hare_classes_build(HareBackend *h) {
    guint i;
    int ok = 0;
    if (h == NULL) return HARE_ERR_ARG;
    for (i = 0; i < h->order->len; i++) {
        ClassInfo *ci = (ClassInfo *)g_hash_table_lookup(h->classes, g_ptr_array_index(h->order, i));
        if (ci != NULL && build_one(h, ci, 0)) ok++;
    }
    return ok;
}

GType hare_class_type(HareBackend *h, const char *name) {
    ClassInfo *ci;
    if (h == NULL || name == NULL) return G_TYPE_INVALID;
    ci = (ClassInfo *)g_hash_table_lookup(h->classes, name);
    return (ci != NULL && ci->state == CS_OK) ? ci->type : G_TYPE_INVALID;
}

const char *hare_class_parent_name(HareBackend *h, const char *name) {
    ClassInfo *ci;
    if (h == NULL || name == NULL) return NULL;
    ci = (ClassInfo *)g_hash_table_lookup(h->classes, name);
    return ci != NULL ? ci->parent : NULL;
}

static const char *kind_name(GParamSpec *ps) {
    if (G_IS_PARAM_SPEC_STRING(ps))  return "string";
    if (G_IS_PARAM_SPEC_INT(ps))     return "int";
    if (G_IS_PARAM_SPEC_DOUBLE(ps))  return "double";
    if (G_IS_PARAM_SPEC_BOOLEAN(ps)) return "bool";
    return "?";
}

static const char *owner_class_name(HareBackend *h, GType t) {
    GHashTableIter it;
    gpointer k, v;
    g_hash_table_iter_init(&it, h->classes);
    while (g_hash_table_iter_next(&it, &k, &v))
        if (((ClassInfo *)v)->state == CS_OK && ((ClassInfo *)v)->type == t) return ((ClassInfo *)v)->name;
    return "?";
}

char *hare_class_describe(HareBackend *h, const char *name) {
    ClassInfo *ci;
    GObjectClass *oc;
    GParamSpec **props;
    guint n = 0, i;
    GString *s;

    if (h == NULL || name == NULL) return NULL;
    ci = (ClassInfo *)g_hash_table_lookup(h->classes, name);
    if (ci == NULL || ci->state != CS_OK) return NULL;

    oc = (GObjectClass *)g_type_class_ref(ci->type);
    props = sorted_props(oc, &n);
    s = g_string_new(NULL);
    if (ci->parent) g_string_append_printf(s, "%s (herda de %s)\n", ci->name, ci->parent);
    else            g_string_append_printf(s, "%s\n", ci->name);

    for (i = 0; i < n; i++) {
        GValue def = G_VALUE_INIT;
        char *dt;
        g_value_init(&def, props[i]->value_type);
        g_param_value_set_default(props[i], &def);
        dt = value_to_text(&def);
        g_value_unset(&def);
        g_string_append_printf(s, "  %s.%s  %s  padrão=%s", owner_class_name(h, props[i]->owner_type),
                               prop_label(props[i]), kind_name(props[i]), dt ? dt : "");
        g_free(dt);
        if (G_IS_PARAM_SPEC_INT(props[i])) {
            GParamSpecInt *pi = G_PARAM_SPEC_INT(props[i]);
            g_string_append_printf(s, "  faixa=%d..%d", pi->minimum, pi->maximum);
        } else if (G_IS_PARAM_SPEC_DOUBLE(props[i])) {
            GParamSpecDouble *pd = G_PARAM_SPEC_DOUBLE(props[i]);
            char *a = double_to_text(pd->minimum), *b = double_to_text(pd->maximum);
            g_string_append_printf(s, "  faixa=%s..%s", a, b);
            g_free(a); g_free(b);
        }
        if (g_param_spec_get_blurb(props[i]) != NULL) g_string_append_printf(s, "  \"%s\"", g_param_spec_get_blurb(props[i]));
        g_string_append_c(s, '\n');
    }
    g_free(props);
    g_type_class_unref(oc);
    return g_string_free(s, FALSE);
}

/* ===================================================================
🧍 API — objetos (Subject)
=================================================================== */

static HareObjectPrivate *priv_of(HareObject *o) {
    return HARE_IS_OBJECT(o) ? (HareObjectPrivate *)hare_object_get_instance_private(o) : NULL;
}

static HareKV *extra_find(HareObjectPrivate *p, const char *key) {
    guint i;
    for (i = 0; i < p->extras->len; i++) {
        HareKV *kv = (HareKV *)g_ptr_array_index(p->extras, i);
        if (strcmp(kv->key, key) == 0) return kv;
    }
    return NULL;
}

/* Grava um extra (cria ou troca). Devolve TRUE se mudou alguma coisa. */
static gboolean extra_put(HareObjectPrivate *p, const char *key, const char *value) {
    HareKV *kv = extra_find(p, key);
    if (kv != NULL) {
        if (strcmp(kv->value, value) == 0) return FALSE;
        g_free(kv->value);
        kv->value = g_strdup(value);
        return TRUE;
    }
    kv = g_new0(HareKV, 1);
    kv->key = g_strdup(key);
    kv->value = g_strdup(value);
    g_ptr_array_add(p->extras, kv);
    return TRUE;
}

static void apply_row(HareObject *o, HareObjectPrivate *p, const GPtrArray *row, const char *obj_name) {
    const char *key = cell_at(row, 0), *val = cell_at(row, 1);
    GParamSpec *ps = g_object_class_find_property(G_OBJECT_GET_CLASS(o), key);
    if (ps != NULL) {
        GValue v = G_VALUE_INIT;
        int rc = value_from_text(ps, val, &v);
        if (rc == HARE_OK) { g_object_set_property(G_OBJECT(o), ps->name, &v); g_value_unset(&v); }
        else HLOG("⚠️  %s: '%s' = '%s' %s — mantido o padrão\n", obj_name, key, val, hare_strerror(rc));
    } else {
        extra_put(p, key, val);
    }
}

HareObject *hare_object_load(HareBackend *h, const char *class_name, const char *object_name, const char *dir) {
    ClassInfo *ci;
    HareObject *o;
    HareObjectPrivate *p;
    char *path;
    GPtrArray *rows;
    int bad = 0, io = 0;
    guint i;

    if (h == NULL || class_name == NULL || object_name == NULL || dir == NULL) { HLOG("❌ hare_object_load: argumento nulo\n"); return NULL; }
    if (!valid_name(object_name)) { HLOG("❌ nome de objeto inválido\n"); return NULL; }
    ci = (ClassInfo *)g_hash_table_lookup(h->classes, class_name);
    if (ci == NULL || ci->state != CS_OK) { HLOG("❌ a classe '%s' não está pronta (declare e construa antes)\n", class_name); return NULL; }

    o = (HareObject *)g_object_new(ci->type, NULL);
    p = priv_of(o);
    p->class_name = g_strdup(class_name);
    p->name = g_strdup(object_name);
    p->dir  = g_strdup(dir);

    path = g_build_filename(dir, PROPS_FILE, NULL);
    rows = cells_read(path, &bad, &io);
    if (io) {
        HLOG("⚠️  %s: não consegui ler %s — o arquivo não será sobrescrito\n", object_name, path);
        p->protect = TRUE;
    }
    p->loading = TRUE;
    for (i = 0; i < rows->len; i++) {
        const GPtrArray *row = (const GPtrArray *)g_ptr_array_index(rows, i);
        if (row->len < 2U || cell_at(row, 0)[0] == '\0') { bad++; continue; }
        apply_row(o, p, row, object_name);
    }
    p->loading = FALSE;
    p->dirty = FALSE;
    p->bad_lines = bad;
    if (bad) HLOG("⚠️  %s: %d linha(s) inválida(s) em %s; no save vou guardar uma cópia .bak\n", object_name, bad, PROPS_FILE);

    g_ptr_array_free(rows, TRUE);
    g_free(path);
    return o;
}

int hare_object_save(HareObject *o) {
    HareObjectPrivate *p = priv_of(o);
    GObjectClass *oc;
    GParamSpec **props;
    guint n = 0, i;
    GString *s;
    char *path;
    GError *err = NULL;
    int rc = HARE_OK;

    if (p == NULL) return HARE_ERR_ARG;
    if (p->protect) { HLOG("❌ %s: o arquivo existente não foi lido; não vou sobrescrever\n", p->name); return HARE_ERR_IO; }
    if (g_mkdir_with_parents(p->dir, 0755) != 0) { HLOG("❌ %s: não consegui criar a pasta '%s'\n", p->name, p->dir); return HARE_ERR_IO; }

    s = g_string_new(NULL);
    oc = G_OBJECT_GET_CLASS(o);
    props = sorted_props(oc, &n);
    for (i = 0; i < n; i++) {
        GValue v = G_VALUE_INIT;
        char *t;
        g_value_init(&v, props[i]->value_type);
        g_object_get_property(G_OBJECT(o), props[i]->name, &v);
        t = value_to_text(&v);
        g_value_unset(&v);
        row_append2(s, prop_label(props[i]), t ? t : "");
        g_free(t);
    }
    g_free(props);
    for (i = 0; i < p->extras->len; i++) {
        const HareKV *kv = (const HareKV *)g_ptr_array_index(p->extras, i);
        row_append2(s, kv->key, kv->value);
    }

    path = g_build_filename(p->dir, PROPS_FILE, NULL);
    if (p->bad_lines > 0 && g_file_test(path, G_FILE_TEST_IS_REGULAR)) {
        char *bak = g_strconcat(path, ".bak", NULL);
        gchar *old = NULL;
        gsize olen = 0;
        if (!g_file_test(bak, G_FILE_TEST_EXISTS) && g_file_get_contents(path, &old, &olen, NULL)) {
            if (!g_file_set_contents(bak, old, (gssize)olen, NULL)) {
                HLOG("❌ %s: não consegui guardar a cópia %s — nada foi gravado\n", p->name, bak);
                rc = HARE_ERR_IO;
            }
        }
        g_free(old);
        g_free(bak);
    }
    if (rc == HARE_OK) {
        if (g_file_set_contents(path, s->str, (gssize)s->len, &err)) {
            p->dirty = FALSE;
            p->bad_lines = 0;
        } else {
            HLOG("❌ %s: não consegui gravar %s: %s\n", p->name, path, err ? err->message : "?");
            g_clear_error(&err);
            rc = HARE_ERR_IO;
        }
    }
    g_free(path);
    g_string_free(s, TRUE);
    return rc;
}

void hare_object_free(HareObject *o) {
    if (HARE_IS_OBJECT(o)) g_object_unref(o);
}

void hare_text_free(char *text) {
    g_free(text);
}

const char *hare_object_name(HareObject *o)       { HareObjectPrivate *p = priv_of(o); return p ? p->name : NULL; }
const char *hare_object_class_name(HareObject *o) { HareObjectPrivate *p = priv_of(o); return p ? p->class_name : NULL; }
const char *hare_object_dir(HareObject *o)        { HareObjectPrivate *p = priv_of(o); return p ? p->dir : NULL; }
gboolean    hare_object_is_dirty(HareObject *o)   { HareObjectPrivate *p = priv_of(o); return p ? p->dirty : FALSE; }

int hare_object_set_text(HareObject *o, const char *prop, const char *text) {
    GParamSpec *ps;
    GValue v = G_VALUE_INIT;
    int rc;
    if (priv_of(o) == NULL || prop == NULL || text == NULL) return HARE_ERR_ARG;
    ps = g_object_class_find_property(G_OBJECT_GET_CLASS(o), prop);
    if (ps == NULL) return HARE_ERR_NOT_FOUND;
    rc = value_from_text(ps, text, &v);
    if (rc != HARE_OK) return rc;
    g_object_set_property(G_OBJECT(o), ps->name, &v);
    g_value_unset(&v);
    return HARE_OK;
}

char *hare_object_get_text(HareObject *o, const char *prop) {
    GParamSpec *ps;
    GValue v = G_VALUE_INIT;
    char *t;
    if (priv_of(o) == NULL || prop == NULL) return NULL;
    ps = g_object_class_find_property(G_OBJECT_GET_CLASS(o), prop);
    if (ps == NULL) return NULL;
    g_value_init(&v, ps->value_type);
    g_object_get_property(G_OBJECT(o), ps->name, &v);
    t = value_to_text(&v);
    g_value_unset(&v);
    return t;
}

int hare_object_set_extra(HareObject *o, const char *key, const char *value) {
    HareObjectPrivate *p = priv_of(o);
    if (p == NULL || key == NULL || value == NULL) return HARE_ERR_ARG;
    if (key[0] == '\0' || !g_utf8_validate(key, -1, NULL) || !g_utf8_validate(value, -1, NULL)) return HARE_ERR_ARG;
    if (g_object_class_find_property(G_OBJECT_GET_CLASS(o), key) != NULL) return HARE_ERR_ARG;   /* é do esquema: use set_text */
    if (extra_put(p, key, value)) p->dirty = TRUE;
    return HARE_OK;
}

const char *hare_object_get_extra(HareObject *o, const char *key) {
    HareObjectPrivate *p = priv_of(o);
    HareKV *kv;
    if (p == NULL || key == NULL) return NULL;
    kv = extra_find(p, key);
    return kv ? kv->value : NULL;
}
