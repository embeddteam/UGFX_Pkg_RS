#include "gfx.h"
#define GDISP_DRIVER_VMT TestDisplayVMT
#include "src/gdisp/gdisp_driver.h"

static gColor last_pixel;

LLDSPEC gBool gdisp_lld_init(GDisplay *g) {
    g->g.Width = 32;
    g->g.Height = 32;
    return gTrue;
}

LLDSPEC void gdisp_lld_draw_pixel(GDisplay *g) {
    last_pixel = g->p.color;
}

gColor test_display_pixel(void) {
    return last_pixel;
}
