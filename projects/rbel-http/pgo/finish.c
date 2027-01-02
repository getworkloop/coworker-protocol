// Only the instrumented server links this object. The ordinary listener
// runs indefinitely. Exit normally to flush LLVM counters after validation.
#include <pthread.h>
#include <stdlib.h>
#include <unistd.h>

static void *finish(void *unused) {
    (void)unused;
    char command;
    if (read(STDIN_FILENO, &command, 1) == 1 && command == 'x')
        exit(0);
    _Exit(1);
}

__attribute__((constructor)) static void training_shutdown(void) {
    pthread_t thread;
    if (pthread_create(&thread, NULL, finish, NULL) != 0)
        abort();
    pthread_detach(thread);
}
