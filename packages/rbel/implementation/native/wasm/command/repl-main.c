/* One native instance holds the reader, evaluator, and mutable Bel world. */
#define _DARWIN_C_SOURCE
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include "module.h"
#include "wasm-rt-impl.h"
#include "wasm-rt-exceptions.h"
#include "value-roots.h"

static uint32_t pair_part(w2c_bel *m, uint32_t pair, size_t offset) {
  if (!w2c_bel_pair_valid(m, pair)) RBEL_FAILURE("invalid value");
  return rb_word(w2c_bel_memory(m)->data + pair + offset);
}
static void scalar(FILE *out, uint32_t c) {
  char bytes[4]; size_t count = rb_scalar(c, bytes);
  if (fwrite(bytes, 1, count, out) != count) RBEL_FAILURE("output failed");
}
static void print_value(w2c_bel *m, uint32_t value, unsigned depth, unsigned *steps, FILE *out) {
  if (++*steps > 8192 || depth > 48) { fputs("...", out); return; }
  if (!value) { fputs("nil", out); return; }
  if ((value & 7) == 1) {
    for (uint32_t name = rb_symbolname(m, value); name; name = pair_part(m, name, 4)) {
      uint32_t c = pair_part(m, name, 0);
      if ((c & 7) != 2) RBEL_FAILURE("invalid symbol");
      scalar(out, c >> 3);
    }
    return;
  }
  if ((value & 7) == 2) { fputc('\\', out); scalar(out, value >> 3); return; }
  if (!w2c_bel_pair_valid(m, value)) RBEL_FAILURE("invalid value");
  fputc('(', out);
  for (;;) {
    print_value(m, pair_part(m, value, 0), depth + 1, steps, out);
    value = pair_part(m, value, 4);
    if (!value) break;
    if (!w2c_bel_pair_valid(m, value)) {
      fputs(" . ", out); print_value(m, value, depth + 1, steps, out); break;
    }
    if (++*steps > 8192) { fputs(" ...", out); break; }
    fputc(' ', out);
  }
  fputc(')', out);
}
static void print_messages(w2c_bel *m) {
  static size_t emitted_bits = 0;
  uint32_t result = w2c_bel_file_get(m, rb_join(m, 0, 0));
  if (!w2c_bel_pair_valid(m, result)) RBEL_FAILURE("invalid output stream");
  uint32_t bits = pair_part(m, result, 4);
  size_t skipped = 0;
  while (bits && skipped < emitted_bits) {
    bits = pair_part(m, bits, 4);
    ++skipped;
  }
  if (skipped < emitted_bits) RBEL_FAILURE("output stream was shortened");
  unsigned char byte = 0;
  unsigned count = 0;
  while (bits) {
    uint32_t bit = pair_part(m, bits, 0);
    if (bit != ((uint32_t)'0' << 3 | 2) && bit != ((uint32_t)'1' << 3 | 2))
      RBEL_FAILURE("invalid output bit");
    byte = (unsigned char)((byte << 1) | (bit == ((uint32_t)'1' << 3 | 2)));
    if (++count == 8) {
      if (fputc(byte, stdout) == EOF) RBEL_FAILURE("output failed");
      byte = 0; count = 0;
    }
    bits = pair_part(m, bits, 4);
    ++emitted_bits;
  }
  if (count) RBEL_FAILURE("incomplete output byte");
}
static uint32_t source_value(w2c_bel *m, const unsigned char *source, size_t size) {
  uint32_t *chars = malloc((size + 1) * sizeof(*chars));
  if (!chars) RBEL_FAILURE("allocation failed");
  size_t used = 0;
  for (size_t i = 0; i < size;) {
    uint32_t c = source[i++], minimum = 0; int continuation = 0;
    if (c < 128) { }
    else if ((c & 0xe0) == 0xc0) { c &= 31; continuation = 1; minimum = 128; }
    else if ((c & 0xf0) == 0xe0) { c &= 15; continuation = 2; minimum = 2048; }
    else if ((c & 0xf8) == 0xf0) { c &= 7; continuation = 3; minimum = 65536; }
    else RBEL_FAILURE("input is not UTF-8");
    while (continuation--) {
      if (i == size || (source[i] & 0xc0) != 0x80) RBEL_FAILURE("input is not UTF-8");
      c = (c << 6) | (source[i++] & 63);
    }
    if (c < minimum || c > 0x10ffff || (c >= 0xd800 && c <= 0xdfff)) RBEL_FAILURE("input is not UTF-8");
    chars[used++] = (c << 3) | 2;
  }
  uint32_t result = 0;
  while (used) result = rb_join(m, chars[--used], result);
  free(chars); return result;
}
int main(void) {
  wasm_rt_init();
  w2c_bel *module = calloc(1, sizeof(*module));
  if (!module) RBEL_FAILURE("allocation failed");
  const wasm_rt_trap_t trap = wasm_rt_impl_try();
  if (trap != WASM_RT_TRAP_NONE) RBEL_FAILURE(wasm_rt_strerror(trap));
  wasm2c_bel_instantiate(module); rb_initialize(module);
  fputs("repl initialized\n", stderr);
  char *line = NULL; size_t capacity = 0;
  while (1) {
    if (isatty(STDIN_FILENO)) { fputs("rbel> ", stdout); fflush(stdout); }
    ssize_t length = getline(&line, &capacity, stdin);
    if (length < 0) break;
    if (length == 1 && line[0] == '\n') continue;
    uint32_t source = source_value(module, (const unsigned char *)line, (size_t)length);
    RbRoot root = rb_hold(module, source);
    uint32_t args = rb_join(module, source, 0);
    fputs("evaluating\n", stderr);
    uint32_t outcome = w2c_bel_repl_eval(module, args);
    fputs("evaluated\n", stderr);
    rb_drop(module, root);
    if (!w2c_bel_pair_valid(module, outcome)) RBEL_FAILURE("invalid REPL outcome");
    RbRoot outcome_root = rb_hold(module, outcome);
    print_messages(module);
    uint32_t value = pair_part(module, outcome, 4);
    unsigned steps = 0;
    if (pair_part(module, outcome, 0)) {
      print_value(module, value, 0, &steps, stdout);
      putchar('\n'); fflush(stdout);
    } else {
      fputs("error: ", stderr);
      print_value(module, value, 0, &steps, stderr);
      fputc('\n', stderr);
    }
    rb_drop(module, outcome_root);
  }
  int status = ferror(stdin) || ferror(stdout);
  free(line); rb_forget(module); wasm2c_bel_free(module); free(module);
  wasm_rt_free(); return status ? 1 : 0;
}
