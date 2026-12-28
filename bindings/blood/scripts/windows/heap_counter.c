// Diagnostic executable only. Account for the exact requested size of every
// host allocation made by Blood IR. Excludes the C UI host and the CRT itself.
// Leave malloc's alignment, ownership and results untouched.
#include <windows.h>
#include <malloc.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#define CAPACITY (1u << 16)
static struct { void *p; size_t size; } blocks[CAPACITY];
static SRWLOCK lock = SRWLOCK_INIT;
static uint64_t current, peak, live, count, bytes, incomplete;

static uint32_t slot(void *p) {
    return (uint32_t)((((uintptr_t)p >> 4) * UINT64_C(11400714819323198485)) >> 48);
}

static void *track(void *p, size_t size) {
    if (!p) return NULL;
    AcquireSRWLockExclusive(&lock);
    uint32_t i = slot(p);
    for (uint32_t distance = 0; distance < CAPACITY; ++distance) {
        if (blocks[i].p == NULL || blocks[i].p == (void *)1) {
            blocks[i].p = p;
            blocks[i].size = size;
            ++count;
            ++live;
            bytes += size;
            current += size;
            if (current > peak) peak = current;
            ReleaseSRWLockExclusive(&lock);
            return p;
        }
        i = (i + 1) % CAPACITY;
    }
    ++incomplete;
    ReleaseSRWLockExclusive(&lock);
    return p;
}

static void untrack(void *p) {
    if (!p) return;
    AcquireSRWLockExclusive(&lock);
    uint32_t i = slot(p);
    for (uint32_t distance = 0; distance < CAPACITY && blocks[i].p; ++distance) {
        if (blocks[i].p == p) {
            blocks[i].p = (void *)1;
            current -= blocks[i].size;
            --live;
            ReleaseSRWLockExclusive(&lock);
            return;
        }
        i = (i + 1) % CAPACITY;
    }
    ++incomplete;
    ReleaseSRWLockExclusive(&lock);
}

void *hero_meter_malloc(size_t size) { return track(malloc(size), size); }
void *hero_meter_aligned_malloc(size_t size, size_t align) { return track(_aligned_malloc(size, align), size); }
void hero_meter_free(void *p) { untrack(p); free(p); }
void hero_meter_aligned_free(void *p) { untrack(p); _aligned_free(p); }

extern int hero_meter_entry(int argc, char **argv, char **envp);

int main(int argc, char **argv, char **envp) {
    int status = hero_meter_entry(argc, argv, envp);
    fprintf(stderr,
        "{\"heap_allocs\":%llu,\"heap_bytes\":%llu,\"peak_bytes\":%llu,"
        "\"live_bytes\":%llu,\"live_count\":%llu,\"incomplete\":%llu}\n",
        (unsigned long long)count, (unsigned long long)bytes, (unsigned long long)peak,
        (unsigned long long)current, (unsigned long long)live, (unsigned long long)incomplete);
    return status;
}
