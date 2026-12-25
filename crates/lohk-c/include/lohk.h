/* Lohk's C API (D136, D151, D152). Every function starts `lohk_`. Handles are numbers Lohk checks before it uses
 * them, so a freed or made-up one is refused with LOHK_HOST_MISTAKE, never followed; each belongs to the thread that
 * made it. A call that doesn't give LOHK_OK or LOHK_PAUSED leaves its messages to read with lohk_message_*, kept
 * until the next lohk_ call on the same thread, as C's errno is. Every text is UTF-8. */
#ifndef LOHK_H
#define LOHK_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct lohk_doors lohk_doors;   /* a host's set of doors */
typedef struct lohk_script lohk_script; /* one loaded script, with its tasks */
typedef struct lohk_value lohk_value;   /* a text, a list, a big number or another value that isn't plain */
typedef uint64_t lohk_task;             /* a paused task */

typedef enum {
    LOHK_OK = 0,          /* done: a value, or nothing */
    LOHK_PAUSED = 1,      /* a door paused the script; resume or cancel the task */
    LOHK_REFUSED = 2,     /* refused while loading, or a call named something wrong */
    LOHK_STOPPED = 3,     /* a check failed or a limit was reached; the script is over */
    LOHK_FAILED = 4,      /* the procedure failed on purpose; the script carries on */
    LOHK_HOST_MISTAKE = 5 /* the host used the API wrongly: a null, a freed handle, a wrong kind */
} lohk_status;

typedef enum {
    LOHK_NOTHING = 0,
    LOHK_INT = 1,
    LOHK_BIN_RAT = 2,
    LOHK_BOOL = 3,
    LOHK_TEXT = 4,
    LOHK_DECIMAL = 6,
    LOHK_HUGE_DECIMAL = 7,
    LOHK_LIST = 8,
    LOHK_MAYBE = 9,
    LOHK_DICT = 10,
    LOHK_RECORD = 11,
    LOHK_CASE = 12
} lohk_kind;

/* One value crossing a door or a call (D152): a number or a Bool held in it, anything else as a handle. A door's
 * handles are lent for the call; a result's and a call's are the host's to free. */
typedef struct {
    lohk_kind kind;
    union {
        int64_t integer;
        double number;
        int truth;
        lohk_value *value;
    } as;
} lohk_arg;

typedef struct {
    uint64_t steps;
    size_t memory;
} lohk_limits;

/* A door: LOHK_OK with its result written, LOHK_PAUSED to pause the script (when it was opened able to), or
 * LOHK_FAILED with result->as.integer the place of its failure in the list it was opened with, counting from 0. */
typedef lohk_status (*lohk_door_function)(void *host_data, const lohk_arg *args, size_t count, lohk_arg *result);

/* A script's `uses` line (D276): gives the text of the file at `path`, its folders and its own name counted from the top
 * folder, as "mobs/goblin" for mobs/goblin.lohk. LOHK_OK with text->kind LOHK_TEXT and a value from lohk_value_text, which
 * becomes Lohk's; LOHK_FAILED when there's no such file; LOHK_REFUSED when a file and a folder both have that name. */
typedef lohk_status (*lohk_file_function)(void *host_data, const char *path, lohk_arg *text);

/* ---- doors ---- */
lohk_doors *lohk_doors_new(void);
void lohk_doors_free(lohk_doors *doors);
/* Types are written as a script writes them: "Int", "BinRat", "Bool", "Text", "Decimal",
 * "HugeDecimal", "List<Int>", "Maybe<Text>", "Dict<key: Text, value: Int>", and "Nothing" for no result. */
lohk_status lohk_doors_add(lohk_doors *doors, const char *name, const char *const *value_types, size_t count,
                           const char *result_type, const char *const *failures, size_t failure_count,
                           int can_pause, lohk_door_function function, void *host_data);
lohk_status lohk_doors_labels(lohk_doors *doors, const char *name, const char *const *labels, size_t count);
/* D195: a note on a door, written as the `///` line above it in a description and shown on hover in an editor. */
lohk_status lohk_doors_note(lohk_doors *doors, const char *name, const char *note);
/* D189 to D192: writes a description of these doors to `path`, which ends in `.d.lohk`, for the scripts `scripts`
 * names, counted from the file's folder with `*` for any name, as "*.lohk" inside "enemies". An editor reads it. */
lohk_status lohk_doors_write_description(const lohk_doors *doors, const char *path, const char *const *scripts,
                                       size_t count);
/* D276, D281: the files a script uses. Lohk opens no file itself, so without one of these a script that uses another is
 * refused. `function` is asked for each file every time such a script is loaded or built; `folder` is the top folder
 * of a game whose scripts are files on disk, and nothing outside it can be named. */
lohk_status lohk_doors_open_files(lohk_doors *doors, lohk_file_function function, void *host_data);
lohk_status lohk_doors_open_folder(lohk_doors *doors, const char *folder);
/* D169: every .lohkc file loaded with these doors must be signed with the secret key matching this ML-DSA-44 public
 * key, as `lohk keygen` makes it (1312 bytes). A file that isn't is refused. */
lohk_status lohk_doors_require_signature(lohk_doors *doors, const uint8_t *public_key, size_t length);

/* ---- scripts ---- */
lohk_status lohk_script_load(const char *name, const char *source, size_t length, const lohk_doors *doors,
                             lohk_limits limits, lohk_script **script);
lohk_status lohk_script_load_compiled(const uint8_t *bytes, size_t length, const char *name,
                                      const lohk_doors *doors, lohk_limits limits, lohk_script **script);
void lohk_script_free(lohk_script *script);
/* labels may be NULL; otherwise one per argument, NULL for one with none. */
lohk_status lohk_script_call(lohk_script *script, const char *procedure, const char *const *labels,
                             const lohk_arg *args, size_t count, lohk_arg *result, lohk_task *task);
lohk_status lohk_script_resume(lohk_script *script, lohk_task task, const lohk_arg *value, lohk_arg *result,
                               lohk_task *paused_again);
lohk_status lohk_script_cancel(lohk_script *script, lohk_task task);
/* D226: the values the last call that finished left in its `mut` parameters, in order, each held by the host as a
 * result is. A method is called by its type and name, as "Enemy.take_damage", with the value first. */
size_t lohk_script_changed_count(const lohk_script *script);
lohk_status lohk_script_changed(const lohk_script *script, size_t index, lohk_arg *value);
size_t lohk_script_memory_in_use(const lohk_script *script);

/* ---- compiled files (D141, D153) ---- */
lohk_status lohk_build(const lohk_doors *doors, const char *const *names, const char *const *sources, size_t count,
                       const uint8_t **bytes, size_t *length);
void lohk_bytes_free(const uint8_t *bytes);

/* ---- messages, whole and in parts (D151) ---- */
typedef enum {
    LOHK_REFUSAL = 0,
    LOHK_CHECK_FAILED = 1,
    LOHK_LIMIT_REACHED = 2,
    LOHK_NOT_DESIGNED_YET = 3,
    LOHK_NOT_BUILT_YET = 4,
    LOHK_FAILURE = 5,
    LOHK_MISTAKE = 6
} lohk_message_kind;

size_t lohk_message_count(void);
lohk_message_kind lohk_message_kind_of(size_t index);
const char *lohk_message_text(size_t index); /* the whole message, laid out as Lohk prints it */
const char *lohk_message_what(size_t index); /* each part, or NULL where the message has none */
const char *lohk_message_why(size_t index);
const char *lohk_message_fix(size_t index);
const char *lohk_message_when(size_t index);
const char *lohk_message_file(size_t index);
uint32_t lohk_message_line(size_t index); /* counted from 1; 0 where there's no place */
uint32_t lohk_message_column(size_t index);
uint32_t lohk_message_width(size_t index);

/* ---- values that aren't plain ---- */
lohk_value *lohk_value_text(const char *text, size_t length); /* NULL, with a message, unless UTF-8 */
lohk_value *lohk_value_number(lohk_kind kind, const char *written); /* a Decimal or HugeDecimal */
lohk_value *lohk_value_list(const lohk_arg *items, size_t count);   /* takes the items' handles over */
lohk_value *lohk_value_maybe(const lohk_arg *inner);                /* NULL for none; takes its handle over */
void lohk_value_free(lohk_value *value);

/* Each reader gives LOHK_HOST_MISTAKE, with a message, for a value of another kind. */
lohk_status lohk_value_kind(const lohk_value *value, lohk_kind *kind);
lohk_status lohk_value_get_text(const lohk_value *value, const char **text, size_t *length);
lohk_status lohk_value_count(const lohk_value *value, size_t *count);
lohk_status lohk_value_item(const lohk_value *value, size_t position, lohk_arg *item); /* counted from 0 */

#ifdef __cplusplus
}
#endif

#endif
