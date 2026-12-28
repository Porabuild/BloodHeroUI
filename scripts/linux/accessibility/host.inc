// Linux release binding. Only a live window on its desktop session publishes
// accessibility. All controls, labels, edits and input admission belong to Blood.
_Static_assert(sizeof(UiA11yNode) == 64 && UI_EV_A11Y_ACTION == 17 &&
    UI_A11Y_ACT_PRESS == 1 && UI_A11Y_ACT_FOCUS == 2, "Blood accessibility ABI");
_Static_assert(UI_A11Y_ROLE_GROUP == 0 && UI_A11Y_ROLE_GRID == 1 &&
    UI_A11Y_ROLE_SCROLL_VIEW == 2 && UI_A11Y_ROLE_LIST == 3 &&
    UI_A11Y_ROLE_LIST_ITEM == 4 && UI_A11Y_ROLE_HEADING == 5 &&
    UI_A11Y_ROLE_LABEL == 6 && UI_A11Y_ROLE_BUTTON == 7 &&
    UI_A11Y_ROLE_TEXT_FIELD == 8 && UI_A11Y_ROLE_SWITCH == 9 &&
    UI_A11Y_ROLE_DIALOG == 10 && UI_A11Y_ROLE_EMBED == 11 &&
    UI_A11Y_ROLE_RADIO_BUTTON == 12 && UI_A11Y_ROLE_IMAGE == 13, "Blood semantic roles");
_Static_assert(UI_A11Y_FLAG_CHECKED == 1 && UI_A11Y_FLAG_EXPANDED == 2 &&
    UI_A11Y_FLAG_SELECTED == 4 && UI_A11Y_FLAG_DISABLED == 8 &&
    UI_A11Y_FLAG_SELECTABLE == 16 && UI_A11Y_FLAG_READ_ONLY == 32, "Blood state flags");

extern UiLinuxA11y *bloodhero_access_open(const char *, uint64_t, bool);
extern void bloodhero_access_close(UiLinuxA11y *);
extern void bloodhero_access_focus(UiLinuxA11y *, bool);
extern void bloodhero_access_bounds(UiLinuxA11y *, float, float, uint32_t, uint32_t, float);
extern bool bloodhero_access_update(UiLinuxA11y *, const UiA11yNode *, uint64_t,
    const uint64_t *, uint64_t, const uint8_t *, uint64_t, uint64_t, bool,
    uint32_t, uint32_t, float);
extern bool bloodhero_access_announce(UiLinuxA11y *, const uint8_t *, uint64_t, bool);

static bool hero_desktop_accessible(void) {
    const char *optout = getenv("NO_AT_BRIDGE");
    const char *bus = getenv("DBUS_SESSION_BUS_ADDRESS");
    return (!optout || !*optout || strcmp(optout, "0") == 0) && bus && *bus;
}

// X11 screen coordinates require translation through any WM parent. Do
// this on registration and ConfigureNotify, never on a paint-only frame.
static void hero_access_bounds(LinuxShell *s) {
    if (!s->a11y || s->kind != UI_SURFACE_XCB || !s->xwin || !s->xcb) return;
    float xy[2] = {0, 0};
    if (x11_panel_origin(s, xy))
        bloodhero_access_bounds(s->a11y, xy[0] * s->scale, xy[1] * s->scale,
            s->w_pt, s->h_pt, effective_scale(s));
}

static UiLinuxA11y *hero_provider(LinuxShell *s, uint64_t host) {
    if (!s->a11y && s->kind != UI_SURFACE_HEADLESS && hero_desktop_accessible()) {
        s->a11y = bloodhero_access_open(s->title, host, s->focused);
        hero_access_bounds(s);
    }
    return s->a11y;
}
