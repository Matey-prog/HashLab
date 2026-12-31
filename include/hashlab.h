#ifndef HASHLAB_H
#define HASHLAB_H
#include <stddef.h>
#include <stdint.h>
int32_t hashlab_hash_bytes(const uint8_t *input, size_t len, uint32_t alg, size_t shake_len, size_t buffer_size, char *out, size_t cap);
int32_t hashlab_hash_file(const char *path, uint32_t alg, size_t shake_len, size_t buffer_size, char *out, size_t cap);
#endif
