# `lohk-c`: the C API (D136), as proposed

The building session's proposal for the shape and names of Lohk's C API, which D136 leaves to it. Written 2026-11-25
by seal opus claude, and built on 2026-11-26 as `include/lohk.h` and `src/lib.rs`. Where the two differ, the header is
what's built: door arguments are an array of plain tagged values, `lohk_arg`, with numbers inline and big values as
lent handles (D152); every reader of a value reports the wrong kind as a host mistake; and messages are kept per
thread, so one thread never reads another's.

## What it gives a host

Everything a Rust host gets (D48), through plain C functions any language can call:

- **Doors** the host makes and names, each a C function with its own pointer to the host's data, with labels, units
  and whether it can pause.
- **Scripts** loaded from text with their own limits on steps and memory (D14), checked as they load.
- **Calls** into a script's procedures, with labelled arguments, giving a value, a pause, a failure on purpose, or a
  stop.
- **Pauses** resumed with a value, or cancelled (D49, D54).
- **Messages** for every refusal, stop and failure, both as finished text in Unio's layout (Unio D54) and in parts a
  host lays out its own way (D151).

Nothing a script does can crash the host or reach past its doors (Building rule 1). A mistake by the host, as a
handle used after it's freed, is refused with a message where it can be seen, and never trusted.

## Its shape

Every function starts `lohk_`, and every type `lohk_`. Handles are opaque pointers the host frees with the matching
`_free`. Every call that can go wrong returns a `lohk_status` and puts its message where the host can read it.

```c
typedef struct lohk_doors lohk_doors;     /* a host's set of doors */
typedef struct lohk_script lohk_script;   /* one loaded script, with its tasks */
typedef struct lohk_value lohk_value;     /* a value crossing to or from a script */
typedef uint64_t lohk_task;               /* a paused task */

typedef enum {
    LOHK_OK,          /* done: a value, or nothing */
    LOHK_PAUSED,      /* a door paused the script; resume or cancel the task */
    LOHK_REFUSED,     /* refused while loading, or a call named something wrong */
    LOHK_STOPPED,     /* a check failed or a limit was reached; the script is over */
    LOHK_FAILED,      /* the procedure failed on purpose; the script carries on */
    LOHK_HOST_MISTAKE /* the host used the API wrongly: a null, a freed handle, a wrong type */
} lohk_status;

typedef struct { uint64_t steps; size_t memory; } lohk_limits;

/* The kinds a door's values and result can be (D85: the host's own records and one_ofs are added by name). */
typedef enum { LOHK_NOTHING, LOHK_INT, LOHK_BIN_RAT, LOHK_BOOL, LOHK_TEXT, LOHK_LIST, LOHK_MAYBE, ... } lohk_kind;
```

### Doors

```c
typedef lohk_status (*lohk_door_function)(void *host_data, const lohk_value *const *values, size_t count,
                                          lohk_value **result);

lohk_doors *lohk_doors_new(void);
void lohk_doors_free(lohk_doors *doors);
lohk_status lohk_doors_add(lohk_doors *doors, const char *name, const lohk_kind *values, size_t count,
                           lohk_kind result, int can_pause, lohk_door_function function, void *host_data);
lohk_status lohk_doors_labels(lohk_doors *doors, const char *name, const char *const *labels, size_t count);
const char *lohk_doors_message(const lohk_doors *doors);
```

A door's function returns `LOHK_OK` with its result, `LOHK_PAUSED` to pause the script, or `LOHK_FAILED` with the
failure's name in `result` as a text, one the door declared (D44).

### Scripts

```c
lohk_status lohk_script_load(const char *name, const char *source, size_t length, const lohk_doors *doors,
                             lohk_limits limits, lohk_script **script);
void lohk_script_free(lohk_script *script);

lohk_status lohk_script_call(lohk_script *script, const char *procedure, const char *const *labels,
                             const lohk_value *const *values, size_t count, lohk_value **result, lohk_task *task);
lohk_status lohk_script_resume(lohk_script *script, lohk_task task, const lohk_value *value, lohk_value **result,
                               lohk_task *paused_again);
lohk_status lohk_script_cancel(lohk_script *script, lohk_task task);

size_t lohk_script_memory_in_use(const lohk_script *script);
```

`lohk_script_load` gives a script only with `LOHK_OK`; with `LOHK_REFUSED` there's no script, so its messages are
read as the next section says.

### Messages, whole and in parts (D151)

The messages of the last call on a thread that didn't give `LOHK_OK` or `LOHK_PAUSED`, kept until the next `lohk_`
call on that thread, as C's `errno` is. A refusal may hold several; a stop or a failure holds one.

```c
typedef enum {
    LOHK_REFUSAL, LOHK_CHECK_FAILED, LOHK_LIMIT_REACHED, LOHK_NOT_DESIGNED_YET, LOHK_NOT_BUILT_YET,
    LOHK_FAILURE, LOHK_MISTAKE
} lohk_message_kind;

size_t lohk_message_count(void);
lohk_message_kind lohk_message_kind_of(size_t index);
const char *lohk_message_text(size_t index);   /* the whole message, laid out as Lohk prints it */
const char *lohk_message_what(size_t index);   /* each part, or NULL where the message has none */
const char *lohk_message_why(size_t index);
const char *lohk_message_fix(size_t index);
const char *lohk_message_when(size_t index);
const char *lohk_message_file(size_t index);
uint32_t lohk_message_line(size_t index);      /* counted from 1; 0 where there's no place */
uint32_t lohk_message_column(size_t index);
uint32_t lohk_message_width(size_t index);
```

A failure on purpose gives its failure's name as `what`. Every text is UTF-8, ends with a zero, and stays readable
until the next `lohk_` call on the thread.

### Values

```c
lohk_value *lohk_value_int(int64_t whole);
lohk_value *lohk_value_bin_rat(double number);   /* refused unless finite (D18) */
lohk_value *lohk_value_bool(int truth);
lohk_value *lohk_value_text(const char *text, size_t length);   /* refused unless UTF-8 */
lohk_value *lohk_value_list(lohk_value *const *items, size_t count);
void lohk_value_free(lohk_value *value);

lohk_kind lohk_value_kind(const lohk_value *value);
int64_t lohk_value_get_int(const lohk_value *value);
double lohk_value_get_bin_rat(const lohk_value *value);
int lohk_value_get_bool(const lohk_value *value);
const char *lohk_value_get_text(const lohk_value *value, size_t *length);
size_t lohk_value_count(const lohk_value *value);                   /* a list's items, a record's fields */
const lohk_value *lohk_value_item(const lohk_value *value, size_t position);   /* counted from 0 */
```

`HugeInt`, `Decimal` and `HugeDecimal` cross as text, exactly, with their own makers and readers.

## How it's kept safe

- **`unsafe` only in `lohk-c`** (Building rule 2, with Tankun's OK of 2026-11-25), in as few blocks as it can be, each
  saying why it's sound: reading the host's pointers and strings, and handing back owned pointers.
- **No panic crosses into C:** every function catches one, and gives `LOHK_HOST_MISTAKE` or `LOHK_STOPPED` with a
  message, as the Rust host does (D14).
- **Every pointer is checked** for null; a text is checked to be UTF-8; a handle is checked to be one of Lohk's own
  before it's used, so a freed or made-up one is refused, not followed.
- **Tested hard:** a C test program built with the API, and fuzzing through it, under AddressSanitizer where the
  platform has it.

## Questions it leaves for Tankun

1. (Answered by D151: every message whole and in parts, as above.)
2. Whether a door's values arrive as `lohk_value` handles, as proposed, or plain C types where they're plain
   numbers, which is quicker but makes two ways to write a door. The proposal: handles, one way.
