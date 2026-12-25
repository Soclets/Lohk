/* Lohk's C API tested from C (D136, D151, D152), built and run by tests/c_api.rs under AddressSanitizer where the
 * system's compiler has it. Every check that fails prints what and where, and the program exits with 1. With the
 * argument `bench N`, it times N door calls through the API instead and prints the time each took. */
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "lohk.h"

static int failures = 0;

#define CHECK(condition)                                                                                   \
    do {                                                                                                   \
        if (!(condition)) {                                                                                \
            fprintf(stderr, "api_test.c:%d: check failed: %s\n", __LINE__, #condition);                    \
            failures++;                                                                                    \
        }                                                                                                  \
    } while (0)

static const lohk_limits LIMITS = {1000000, 1 << 20};

/* The host's own data: what its doors were given. */
typedef struct {
    int64_t hurt_total;
    int calls;
    char last_said[64];
} game;

static lohk_status damage(void *data, const lohk_arg *args, size_t count, lohk_arg *result) {
    game *the_game = data;
    if (count != 2 || args[0].kind != LOHK_INT || args[1].kind != LOHK_INT) return LOHK_HOST_MISTAKE;
    the_game->hurt_total += args[0].as.integer * args[1].as.integer;
    the_game->calls++;
    result->kind = LOHK_NOTHING;
    return LOHK_OK;
}

/* Text in, text out: the argument is lent for the call, the result is a new value Lohk takes over. */
static lohk_status shout(void *data, const lohk_arg *args, size_t count, lohk_arg *result) {
    game *the_game = data;
    const char *text = NULL;
    size_t length = 0;
    if (count != 1 || args[0].kind != LOHK_TEXT) return LOHK_HOST_MISTAKE;
    if (lohk_value_get_text(args[0].as.value, &text, &length) != LOHK_OK) return LOHK_HOST_MISTAKE;
    snprintf(the_game->last_said, sizeof the_game->last_said, "%.*s", (int)length, text);
    char loud[80];
    int written = snprintf(loud, sizeof loud, "%.*s!", (int)length, text);
    result->kind = LOHK_TEXT;
    result->as.value = lohk_value_text(loud, (size_t)written);
    /* A lent value is the caller's: freeing it does nothing. */
    lohk_value_free(args[0].as.value);
    return LOHK_OK;
}

/* Fails with its first failure, `too_high`, past 10. */
static lohk_status pick(void *data, const lohk_arg *args, size_t count, lohk_arg *result) {
    (void)data;
    if (count != 1) return LOHK_HOST_MISTAKE;
    if (args[0].as.integer > 10) {
        result->as.integer = 0;
        return LOHK_FAILED;
    }
    result->kind = LOHK_INT;
    result->as.integer = args[0].as.integer * 2;
    return LOHK_OK;
}

static lohk_status wait_door(void *data, const lohk_arg *args, size_t count, lohk_arg *result) {
    (void)data;
    (void)args;
    (void)count;
    (void)result;
    return LOHK_PAUSED;
}

static lohk_doors *make_doors(game *the_game) {
    lohk_doors *doors = lohk_doors_new();
    const char *two_ints[] = {"Int", "Int"};
    const char *one_text[] = {"Text"};
    const char *one_int[] = {"Int"};
    const char *pick_failures[] = {"too_high"};
    CHECK(lohk_doors_add(doors, "damage", two_ints, 2, "Nothing", NULL, 0, 0, damage, the_game) == LOHK_OK);
    CHECK(lohk_doors_add(doors, "shout", one_text, 1, "Text", NULL, 0, 0, shout, the_game) == LOHK_OK);
    CHECK(lohk_doors_add(doors, "pick", one_int, 1, "Int", pick_failures, 1, 0, pick, the_game) == LOHK_OK);
    CHECK(lohk_doors_add(doors, "wait", one_int, 1, "Nothing", NULL, 0, 1, wait_door, the_game) == LOHK_OK);
    const char *labels[] = {"seconds"};
    CHECK(lohk_doors_labels(doors, "wait", labels, 1) == LOHK_OK);
    return doors;
}

static const char *SCRIPT =
    "proc fight(rounds : Int) -> Int\n"
    "    mut total <- 0\n"
    "    for round from 1 to rounds\n"
    "        damage(round, 3)\n"
    "        total <- total + round\n"
    "    end\n"
    "    return total\n"
    "end\n"
    "\n"
    "proc greet(name : Text) -> Text\n"
    "    return shout(\"hi {name}\")\n"
    "end\n"
    "\n"
    "proc doubled(n : Int) -> Int ! {too_high}\n"
    "    return pick(n)?\n"
    "end\n"
    "\n"
    "proc patrol\n"
    "    wait(seconds: 2)\n"
    "    damage(1, 1)\n"
    "end\n"
    "\n"
    "proc names -> List<Text>\n"
    "    return {\"Ann\", \"Bo\"}\n"
    "end\n"
    "\n"
    "proc swap(mut a : Int, mut b : Int)\n"
    "    old = a\n"
    "    a <- b\n"
    "    b <- old\n"
    "end\n";

static void test_calls(void) {
    game the_game = {0};
    lohk_doors *doors = make_doors(&the_game);
    lohk_script *script = NULL;
    CHECK(lohk_script_load("game.lohk", SCRIPT, strlen(SCRIPT), doors, LIMITS, &script) == LOHK_OK);

    lohk_arg four = {LOHK_INT, {.integer = 4}};
    lohk_arg result;
    lohk_task task = 0;
    CHECK(lohk_script_call(script, "fight", NULL, &four, 1, &result, &task) == LOHK_OK);
    CHECK(result.kind == LOHK_INT && result.as.integer == 10);
    CHECK(the_game.hurt_total == 30 && the_game.calls == 4);

    /* D226: each `mut` parameter's changed value comes back after the call, in order. */
    lohk_arg pair[2] = {{LOHK_INT, {.integer = 1}}, {LOHK_INT, {.integer = 2}}};
    CHECK(lohk_script_call(script, "swap", NULL, pair, 2, &result, &task) == LOHK_OK && result.kind == LOHK_NOTHING);
    CHECK(lohk_script_changed_count(script) == 2);
    lohk_arg changed;
    CHECK(lohk_script_changed(script, 0, &changed) == LOHK_OK && changed.kind == LOHK_INT && changed.as.integer == 2);
    CHECK(lohk_script_changed(script, 1, &changed) == LOHK_OK && changed.kind == LOHK_INT && changed.as.integer == 1);
    CHECK(lohk_script_changed(script, 2, &changed) == LOHK_HOST_MISTAKE);

    /* Text through a door both ways. */
    lohk_arg name = {LOHK_TEXT, {.value = lohk_value_text("Ann", 3)}};
    CHECK(lohk_script_call(script, "greet", NULL, &name, 1, &result, &task) == LOHK_OK);
    CHECK(result.kind == LOHK_TEXT);
    const char *text = NULL;
    size_t length = 0;
    CHECK(lohk_value_get_text(result.as.value, &text, &length) == LOHK_OK);
    CHECK(length == 7 && memcmp(text, "hi Ann!", 7) == 0);
    CHECK(strcmp(the_game.last_said, "hi Ann") == 0);
    /* A reader on the wrong kind says so, rather than giving something. */
    size_t count = 0;
    CHECK(lohk_value_count(result.as.value, &count) == LOHK_HOST_MISTAKE);
    CHECK(lohk_message_count() == 1 && lohk_message_kind_of(0) == LOHK_MISTAKE);
    /* The message names the function and the parameter, so the host's programmer can find the line. */
    CHECK(strcmp(lohk_message_what(0), "`lohk_value_count`: `value` is `LOHK_TEXT`, which has no items") == 0);
    CHECK(lohk_value_count(result.as.value, NULL) == LOHK_HOST_MISTAKE);
    lohk_value_free(result.as.value);
    lohk_value_free(name.as.value);
    /* A freed handle is refused, never followed, and so is one made up. */
    CHECK(lohk_value_get_text(name.as.value, &text, &length) == LOHK_HOST_MISTAKE);
    CHECK(lohk_value_get_text((lohk_value *)(uintptr_t)0xdeadbeef, &text, &length) == LOHK_HOST_MISTAKE);
    lohk_arg freed = {LOHK_TEXT, {.value = name.as.value}};
    CHECK(lohk_script_call(script, "greet", NULL, &freed, 1, &result, &task) == LOHK_HOST_MISTAKE);
    CHECK(strcmp(lohk_message_what(0), "`lohk_script_call`: `args[0]` is a value handle that's freed, or was never one") == 0);

    /* A failure on purpose: the script carries on. */
    lohk_arg twelve = {LOHK_INT, {.integer = 12}};
    CHECK(lohk_script_call(script, "doubled", NULL, &twelve, 1, &result, &task) == LOHK_FAILED);
    CHECK(lohk_message_count() == 1 && lohk_message_kind_of(0) == LOHK_FAILURE);
    CHECK(lohk_message_what(0) != NULL && strcmp(lohk_message_what(0), "too_high") == 0);
    lohk_arg three = {LOHK_INT, {.integer = 3}};
    CHECK(lohk_script_call(script, "doubled", NULL, &three, 1, &result, &task) == LOHK_OK);
    CHECK(result.as.integer == 6);

    /* A pause, resumed, then another, cancelled. */
    CHECK(lohk_script_call(script, "patrol", NULL, NULL, 0, &result, &task) == LOHK_PAUSED);
    lohk_task again = 0;
    CHECK(lohk_script_resume(script, task, NULL, &result, &again) == LOHK_OK);
    CHECK(the_game.hurt_total == 31);
    CHECK(lohk_script_call(script, "patrol", NULL, NULL, 0, &result, &task) == LOHK_PAUSED);
    CHECK(lohk_script_cancel(script, task) == LOHK_OK);
    CHECK(lohk_script_cancel(script, task) != LOHK_OK);

    /* A list, read item by item. */
    CHECK(lohk_script_call(script, "names", NULL, NULL, 0, &result, &task) == LOHK_OK);
    CHECK(result.kind == LOHK_LIST && lohk_value_count(result.as.value, &count) == LOHK_OK && count == 2);
    lohk_arg item;
    CHECK(lohk_value_item(result.as.value, 1, &item) == LOHK_OK && item.kind == LOHK_TEXT);
    CHECK(lohk_value_get_text(item.as.value, &text, &length) == LOHK_OK && length == 2 && memcmp(text, "Bo", 2) == 0);
    CHECK(lohk_value_item(result.as.value, 2, &item) == LOHK_HOST_MISTAKE);
    lohk_value_free(result.as.value);
    CHECK(lohk_script_memory_in_use(script) > 0);

    /* Built into a file, loaded from it, the same. */
    const char *names[] = {"game.lohk"};
    const char *sources[] = {SCRIPT};
    const uint8_t *bytes = NULL;
    size_t size = 0;
    CHECK(lohk_build(doors, names, sources, 1, &bytes, &size) == LOHK_OK && size > 0);
    lohk_script *compiled = NULL;
    CHECK(lohk_script_load_compiled(bytes, size, "game.lohk", doors, LIMITS, &compiled) == LOHK_OK);
    CHECK(lohk_script_call(compiled, "fight", NULL, &four, 1, &result, &task) == LOHK_OK && result.as.integer == 10);
    lohk_script_free(compiled);
    /* D169: doors that require a signature refuse a key of the wrong size, and then any file not signed with it. */
    static const uint8_t short_key[10] = {0};
    CHECK(lohk_doors_require_signature(doors, short_key, sizeof short_key) == LOHK_REFUSED);
    static uint8_t key[1312];
    for (size_t at = 0; at < sizeof key; at++) key[at] = (uint8_t)(at * 7);
    if (lohk_doors_require_signature(doors, key, sizeof key) == LOHK_OK) {
        CHECK(lohk_script_load_compiled(bytes, size, "game.lohk", doors, LIMITS, &compiled) == LOHK_REFUSED);
    }
    lohk_bytes_free(bytes);

    lohk_script_free(script);
    CHECK(lohk_script_call(script, "fight", NULL, &four, 1, &result, &task) == LOHK_HOST_MISTAKE);
    lohk_doors_free(doors);
}

static void test_messages(void) {
    game the_game = {0};
    lohk_doors *doors = make_doors(&the_game);
    lohk_script *script = NULL;
    const char *bad = "x = 1\nx <- 2\n";
    CHECK(lohk_script_load("bad.lohk", bad, strlen(bad), doors, LIMITS, &script) == LOHK_REFUSED);
    CHECK(script == NULL);
    CHECK(lohk_message_count() >= 1);
    CHECK(lohk_message_kind_of(0) == LOHK_REFUSAL);
    /* With a fix, the whole text shows `fix:` in place of `what:` (Unio D101); the part is there all the same. */
    CHECK(lohk_message_what(0) != NULL && strstr(lohk_message_what(0), "can't be given a new value") != NULL);
    CHECK(lohk_message_text(0) != NULL && strstr(lohk_message_text(0), "fix:") != NULL);
    CHECK(lohk_message_fix(0) != NULL && strcmp(lohk_message_fix(0), "mut x <- 1") == 0);
    CHECK(lohk_message_why(0) != NULL);
    CHECK(lohk_message_file(0) != NULL && strcmp(lohk_message_file(0), "bad.lohk") == 0);
    CHECK(lohk_message_line(0) == 1 && lohk_message_column(0) == 1 && lohk_message_width(0) == 1);
    CHECK(lohk_message_what(99) == NULL && lohk_message_line(99) == 0);
    /* A script that stops: a failed check, with its place. */
    const char *stops = "proc boom -> Int\n    return 1 div.floor (1 - 1)\nend\n";
    CHECK(lohk_script_load("stops.lohk", stops, strlen(stops), doors, LIMITS, &script) == LOHK_OK);
    lohk_arg result;
    lohk_task task;
    CHECK(lohk_script_call(script, "boom", NULL, NULL, 0, &result, &task) == LOHK_STOPPED);
    CHECK(lohk_message_kind_of(0) == LOHK_CHECK_FAILED && lohk_message_line(0) == 2);
    CHECK(lohk_message_when(0) != NULL);
    /* The next call clears them, as errno is cleared. */
    CHECK(lohk_script_call(script, "boom", NULL, NULL, 0, &result, &task) == LOHK_STOPPED);
    lohk_script_free(script);
    CHECK(lohk_message_count() == 0);
    /* Mistakes in the host's own calls. */
    CHECK(lohk_script_load(NULL, bad, strlen(bad), doors, LIMITS, &script) == LOHK_HOST_MISTAKE);
    const char *nothing[] = {"Record"};
    CHECK(lohk_doors_add(doors, "odd", nothing, 1, "Nothing", NULL, 0, 0, damage, &the_game) == LOHK_HOST_MISTAKE);
    CHECK(lohk_doors_add(doors, "damage", nothing, 0, "Nothing", NULL, 0, 0, damage, &the_game) == LOHK_REFUSED);
    lohk_doors_free(doors);
}

/* Each thread loads and refuses scripts of its own; its messages are its own. */
static void *thread_main(void *argument) {
    long number = (long)argument;
    game the_game = {0};
    lohk_doors *doors = make_doors(&the_game);
    for (int round = 0; round < 200; round++) {
        char bad[64];
        int length = snprintf(bad, sizeof bad, "x%ld = 1\nx%ld = 2\n", number, number);
        lohk_script *script = NULL;
        CHECK(lohk_script_load("thread.lohk", bad, (size_t)length, doors, LIMITS, &script) == LOHK_REFUSED);
        char wanted[32];
        snprintf(wanted, sizeof wanted, "`x%ld`", number);
        CHECK(lohk_message_count() >= 1 && strstr(lohk_message_what(0), wanted) != NULL);
    }
    lohk_doors_free(doors);
    return NULL;
}

static void test_threads(void) {
    pthread_t threads[4];
    for (long number = 0; number < 4; number++) pthread_create(&threads[number], NULL, thread_main, (void *)number);
    for (int number = 0; number < 4; number++) pthread_join(threads[number], NULL);
}

static double seconds(void) {
    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    return (double)now.tv_sec + (double)now.tv_nsec / 1e9;
}

/* The door-call row: a script calling a door that takes two integers, `count` times. */
static int bench(long count) {
    game the_game = {0};
    lohk_doors *doors = make_doors(&the_game);
    const char *source = "proc run(n : Int)\n    for round from 1 to n\n        damage(round, 2)\n    end\nend\n";
    lohk_script *script = NULL;
    lohk_limits limits = {UINT64_MAX, 1 << 24};
    if (lohk_script_load("bench.lohk", source, strlen(source), doors, limits, &script) != LOHK_OK) return 1;
    lohk_arg n = {LOHK_INT, {.integer = count}};
    lohk_arg result;
    lohk_task task;
    double best = 1e9;
    for (int run = 0; run < 7; run++) {
        the_game.hurt_total = 0;
        double started = seconds();
        if (lohk_script_call(script, "run", NULL, &n, 1, &result, &task) != LOHK_OK) return 1;
        double took = seconds() - started;
        if (took < best) best = took;
    }
    printf("result %lld\n", (long long)the_game.hurt_total);
    printf("door_call_each %.12f\n", best / (double)count);
    lohk_script_free(script);
    lohk_doors_free(doors);
    return 0;
}

/* D189 to D192, D195: a description of the doors, with a note, written where an editor reads it. */
static void test_description(void) {
    game the_game = {0};
    lohk_doors *doors = make_doors(&the_game);
    CHECK(lohk_doors_note(doors, "shout", "Shouts the text back.") == LOHK_OK);
    CHECK(lohk_doors_note(doors, "no_such_door", "Nothing.") == LOHK_HOST_MISTAKE);
    const char *scripts[] = {"*.lohk"};
    CHECK(lohk_doors_write_description(doors, "api-test.lohk", scripts, 1) == LOHK_HOST_MISTAKE);
    CHECK(lohk_doors_write_description(doors, "api-test.d.lohk", scripts, 1) == LOHK_OK);
    FILE *file = fopen("api-test.d.lohk", "r");
    CHECK(file != NULL);
    if (file != NULL) {
        char text[4096] = {0};
        size_t read = fread(text, 1, sizeof text - 1, file);
        fclose(file);
        CHECK(read > 0);
        CHECK(strstr(text, "scripts {\"*.lohk\"}") != NULL);
        CHECK(strstr(text, "/// Shouts the text back.\nproc shout(value : Text) -> Text") != NULL);
        CHECK(strstr(text, "proc wait(seconds : Int)\n    labels {seconds as seconds}\n    pauses\nend") != NULL);
    }
    remove("api-test.d.lohk");
    lohk_doors_free(doors);
}

/* D276, D281: what a script uses, handed over by the host, then read from a folder. */
static lohk_status hand_over(void *data, const char *path, lohk_arg *text) {
    int *asked = data;
    (*asked)++;
    const char *source = NULL;
    if (strcmp(path, "scores") == 0) source = "best = 40\n";
    if (strcmp(path, "mobs/goblin") == 0) source = "uses {scores{best}}\n\nproc hp -> Int\n    return best div.floor 2\nend\n";
    if (strcmp(path, "broken") == 0) source = "x = \n";
    if (strcmp(path, "both") == 0) return LOHK_REFUSED;
    if (strcmp(path, "wrong") == 0) {
        text->kind = LOHK_INT;
        text->as.integer = 3;
        return LOHK_OK;
    }
    if (source == NULL) return LOHK_FAILED;
    text->kind = LOHK_TEXT;
    text->as.value = lohk_value_text(source, strlen(source));
    return LOHK_OK;
}

static lohk_status load(lohk_doors *doors, const char *source, lohk_script **script) {
    return lohk_script_load("main.lohk", source, strlen(source), doors, LIMITS, script);
}

static void test_files(void) {
    lohk_doors *doors = lohk_doors_new();
    lohk_script *script = NULL;
    const char *source = "uses {mobs{goblin{hp}}, scores{best}}\n\nproc sum -> Int\n    half = hp()\n    return best + half\nend\n";
    CHECK(load(doors, source, &script) == LOHK_REFUSED);
    CHECK(lohk_doors_open_files(doors, NULL, NULL) == LOHK_HOST_MISTAKE);
    int asked = 0;
    CHECK(lohk_doors_open_files(doors, hand_over, &asked) == LOHK_OK);
    CHECK(load(doors, source, &script) == LOHK_OK);
    CHECK(asked == 2);
    lohk_arg result = {0};
    lohk_task task = 0;
    CHECK(lohk_script_call(script, "sum", NULL, NULL, 0, &result, &task) == LOHK_OK);
    CHECK(result.kind == LOHK_INT && result.as.integer == 60);
    lohk_script_free(script);
    /* A file that's built holds everything the script uses, so nothing is asked for again. */
    const uint8_t *bytes = NULL;
    size_t length = 0;
    const char *names[] = {"main.lohk"};
    CHECK(lohk_build(doors, names, &source, 1, &bytes, &length) == LOHK_OK);
    asked = 0;
    CHECK(lohk_script_load_compiled(bytes, length, "main.lohk", doors, LIMITS, &script) == LOHK_OK);
    CHECK(asked == 0);
    CHECK(lohk_script_call(script, "sum", NULL, NULL, 0, &result, &task) == LOHK_OK);
    CHECK(result.as.integer == 60);
    lohk_script_free(script);
    lohk_bytes_free(bytes);
    CHECK(load(doors, "uses {nothing{x}}\n\nshow = x\n", &script) == LOHK_REFUSED);
    CHECK(strstr(lohk_message_what(0), "the game has no file `nothing`") != NULL);
    CHECK(load(doors, "uses {both{x}}\n\nshow = x\n", &script) == LOHK_REFUSED);
    CHECK(strstr(lohk_message_what(0), "`both` is a file and a folder here") != NULL);
    CHECK(load(doors, "uses {wrong{x}}\n\nshow = x\n", &script) == LOHK_REFUSED);
    CHECK(load(doors, "uses {broken{x}}\n\nshow = x\n", &script) == LOHK_REFUSED);
    CHECK(strcmp(lohk_message_file(0), "broken.lohk") == 0);
    CHECK(lohk_message_line(0) == 1);
    CHECK(lohk_doors_open_folder(doors, NULL) == LOHK_HOST_MISTAKE);
    CHECK(lohk_doors_open_folder(doors, ".") == LOHK_OK);
    FILE *file = fopen("lohk_api_scores.lohk", "w");
    CHECK(file != NULL);
    if (file != NULL) {
        fputs("best = 41\n", file);
        fclose(file);
        CHECK(load(doors, "uses {lohk_api_scores{best}}\n\nproc get -> Int\n    return best\nend\n", &script) == LOHK_OK);
        CHECK(lohk_script_call(script, "get", NULL, NULL, 0, &result, &task) == LOHK_OK);
        CHECK(result.as.integer == 41);
        lohk_script_free(script);
    }
    remove("lohk_api_scores.lohk");
    lohk_doors_free(doors);
}

int main(int argc, char **argv) {
    if (argc == 3 && strcmp(argv[1], "bench") == 0) return bench(atol(argv[2]));
    test_calls();
    test_messages();
    test_threads();
    test_description();
    test_files();
    if (failures > 0) {
        fprintf(stderr, "%d checks failed\n", failures);
        return 1;
    }
    printf("every check passed\n");
    return 0;
}
