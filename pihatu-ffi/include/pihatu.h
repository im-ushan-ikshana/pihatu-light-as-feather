// Pihatu C ABI.
// Generated from pihatu-ffi/src/lib.rs by cbindgen; do not edit. To regenerate:
//     PIHATU_BLESS=1 cargo test -p pihatu-ffi --test header

#ifndef PIHATU_H
#define PIHATU_H

#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

// Size of the text fields of `PihatuOutput`, including the terminating NUL.
#define PIHATU_TEXT_SIZE 289

// The composition of one input context. Not thread-safe: use it from one thread at a
// time.
typedef struct PihatuEngine PihatuEngine;

// What to do after a call: insert `commit` if it is not empty, then show `preedit` in
// place of the previous one. Both are NUL-terminated UTF-8.
//
// This holds what the user typed. Pass it to `pihatu_output_clear` once it is used.
typedef struct PihatuOutput {
  char commit[PIHATU_TEXT_SIZE];
  char preedit[PIHATU_TEXT_SIZE];
  // Length of `preedit` in code points: the caret position at its end.
  uint32_t preedit_chars;
} PihatuOutput;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// Creates an engine, or returns NULL on failure. Release it with `pihatu_free`.
struct PihatuEngine *pihatu_new(void);

// Erases and frees an engine. NULL is allowed.
//
// # Safety
// `engine` must come from `pihatu_new` and must not be used again.
void pihatu_free(struct PihatuEngine *engine);

// Processes a key press and fills in `out`. Returns whether the key was consumed; if
// not, the application must still receive it, after `commit` has been inserted.
//
// `keysym` is an X11 keysym and `state` the X11 modifier mask, exactly as IBus and
// Fcitx5 deliver them. Key releases are ignored.
//
// # Safety
// `engine` must be NULL or a live engine, and `out` NULL or writable. `out` need not be
// initialised.
bool pihatu_process_key(struct PihatuEngine *engine,
                        uint32_t keysym,
                        uint32_t state,
                        struct PihatuOutput *out);

// Ends the composition and returns its text in `out->commit`: for when the text field
// goes away in some other way than by a key.
//
// # Safety
// As for `pihatu_process_key`.
void pihatu_flush(struct PihatuEngine *engine, struct PihatuOutput *out);

// Discards the composition and erases it from memory.
//
// # Safety
// `engine` must be NULL or a live engine.
void pihatu_reset(struct PihatuEngine *engine);

// Chooses between the modern spelling of `karma` (plain al-lakuna) and the traditional
// one with a repaya, which is the default.
//
// # Safety
// `engine` must be NULL or a live engine.
void pihatu_set_modern_repaya(struct PihatuEngine *engine, bool modern);

// Whether the character with the code point `c` may enter a text from outside, as when pasting.
// Rejects characters that are invisible but have an effect, such as those that reverse the
// direction of text.
//
// `state` is 0 at the beginning of a text and is updated with every call.
//
// # Safety
// `state` must be NULL or valid.
bool pihatu_allows(uint32_t *state, uint32_t c);

// Erases text the caller is done with, in a way the compiler will not optimise out.
//
// # Safety
// `out` must be NULL or a `PihatuOutput` that one of these functions has filled in.
void pihatu_output_clear(struct PihatuOutput *out);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* PIHATU_H */
