#include <stdbool.h>
#include <stdint.h>
void * _Nullable room_new(void);
char * _Nullable room_receive(void * _Nonnull, const char * _Nonnull);
bool room_can_send(void * _Nonnull, int64_t);
void room_release(char * _Nonnull);
void room_free(void * _Nonnull);
