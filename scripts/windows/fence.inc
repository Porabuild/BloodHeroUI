// The standard host waits inside present_offscreen. When explicitly enabled,
// keep timings in memory until teardown so stderr writes never enter a frame.
typedef struct HeroTiming {
    uint64_t encode_us, wait_us;
    uint32_t area, overlays;
} HeroTiming;
typedef struct HeroTimings {
    uint32_t count;
    HeroTiming values[1024];
} HeroTimings;

static void hero_flush(HeroTimings *t, bool software) {
    if (!t) return;
    for (unsigned i=0;i<t->count;++i) {
        const HeroTiming p=t->values[i];
        fprintf(stderr,"hero gpu: backend=%s submit_us=%llu fence_us=%llu area=%u overlays=%u\n",
            software?"warp":"d3d12",(unsigned long long)p.encode_us,
            (unsigned long long)p.wait_us,p.area,p.overlays);
    }
    free(t);
}
