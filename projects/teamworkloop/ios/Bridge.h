#include <stdbool.h>
void * _Nullable room_new(void);
char * _Nullable room_call(void * _Nonnull, bool, const char * _Nonnull);
void room_release(char * _Nonnull);
void room_free(void * _Nonnull);
