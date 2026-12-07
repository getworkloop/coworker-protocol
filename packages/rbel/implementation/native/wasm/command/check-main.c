/* Run ordered selectors against one instance so later examples can resume it. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "module.h"
#include "wasm-rt-impl.h"
#include "wasm-rt-exceptions.h"
#include "value-roots.h"
int main(int argc, char **argv) {
  if (argc < 2) return 2;
  wasm_rt_init();
  w2c_bel *module = calloc(1, sizeof(*module));
  if (!module) return 1;
  const wasm_rt_trap_t trap = wasm_rt_impl_try();
  if (trap != WASM_RT_TRAP_NONE) {
    fprintf(stderr, "example trapped: %s\n", wasm_rt_strerror(trap));
    if (w2c_bel_memory(module)->data) { rb_forget(module); wasm2c_bel_free(module); }
    free(module); wasm_rt_free(); return 1;
  }
  wasm2c_bel_instantiate(module);
  rb_initialize(module);
  int status = 0;
  for (int arg = 1; arg < argc; ++arg) {
    uint32_t name = 0;
    for (size_t i = strlen(argv[arg]); i > 0; --i)
      name = rb_join(module, ((uint32_t)(unsigned char)argv[arg][i - 1] << 3) | 2, name);
    uint32_t result = rb_choose(module, rb_intern(module, name));
    if (w2c_bel_pair_valid(module, result)) {
      // Display selectors return formatted text. 0xff ends a UTF-8 record.
      while (result) {
        if (!w2c_bel_pair_valid(module, result)) return 1;
        const uint8_t *pair = w2c_bel_memory(module)->data + result;
        uint32_t c = rb_word(pair);
        if ((c & 7) != 2) return 1;
        char bytes[4]; size_t n = rb_scalar(c >> 3, bytes);
        if (fwrite(bytes, 1, n, stdout) != n) return 1;
        result = rb_word(pair + 4);
      }
    } else if (result != 1) {
      fputs("example comparison failed\n", stderr);
      status = 1;
      break;
    }
    if (fputc(0xff, stdout) == EOF || fflush(stdout) != 0) { status = 1; break; }
  }
  rb_forget(module); wasm2c_bel_free(module); free(module); wasm_rt_free(); return status;
}
