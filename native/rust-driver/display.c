#include <stdint.h>
#include "gfx.h"
#define GDISP_DRIVER_VMT RustDisplayVMT
#include "src/gdisp/gdisp_driver.h"

static const void *driver;
static int16_t width, height;
static void (*pixel)(const void *, int16_t, int16_t, uint32_t);
static void (*flush)(const void *);

void ugfx_rs_set_driver(const void *context, int16_t w, int16_t h,
    void (*draw)(const void *, int16_t, int16_t, uint32_t),
    void (*commit)(const void *)) {
    driver = context;
    width = w;
    height = h;
    pixel = draw;
    flush = commit;
}

LLDSPEC gBool gdisp_lld_init(GDisplay *g) {
    g->g.Width = width;
    g->g.Height = height;
    return gTrue;
}

LLDSPEC void gdisp_lld_draw_pixel(GDisplay *g) {
    gColor c = g->p.color;
    uint32_t rgb = ((uint32_t)EXACT_RED_OF(c) << 16) |
                   ((uint32_t)EXACT_GREEN_OF(c) << 8) | EXACT_BLUE_OF(c);
    pixel(driver, g->p.x, g->p.y, rgb);
}

LLDSPEC void gdisp_lld_flush(GDisplay *g) {
    (void)g;
    flush(driver);
}
