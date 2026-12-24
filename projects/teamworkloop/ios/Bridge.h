#include <stdbool.h>
#include <stdint.h>
void * _Nullable room_new(bool resuming);
bool room_update(void * _Nonnull, int64_t id, int64_t parent, bool open, bool existing);
// Write visible IDs in display order. A negative count indicates failure.
intptr_t room_publish(void * _Nonnull, int64_t * _Nullable ids, intptr_t capacity);
bool room_can_send(void * _Nonnull, int64_t);
void room_free(void * _Nonnull);
