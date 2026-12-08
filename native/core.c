#include <stdint.h>
#include <string.h>
#include "gfx_mk_extended.c"

int ugfx_rs_init(void) {
    gfxInit();
    return GDISP != 0;
}
int16_t ugfx_rs_width(void) { return gdispGetWidth(); }
int16_t ugfx_rs_height(void) { return gdispGetHeight(); }
void ugfx_rs_clear(uint32_t rgb) { gdispClear(HTML2COLOR(rgb)); }
void ugfx_rs_pixel(int16_t x, int16_t y, uint32_t rgb) {
    gdispDrawPixel(x, y, HTML2COLOR(rgb));
}
void ugfx_rs_fill(int16_t x, int16_t y, int16_t w, int16_t h, uint32_t rgb) {
    gdispFillArea(x, y, w, h, HTML2COLOR(rgb));
}
void ugfx_rs_flush(void) { gdispFlush(); }

// Negative results are wrapper errors. Positive results are uGFX decoder errors.
int ugfx_rs_text(int16_t x, int16_t y, const char *name, const char *s, uint32_t rgb) {
#if GDISP_NEED_TEXT
    gFont font = gdispOpenFont(name);
    if (!font) return -2;
    gdispDrawString(x, y, s, font, HTML2COLOR(rgb));
    gdispCloseFont(font);
    return 0;
#else
    return -1;
#endif
}

#if GDISP_NEED_TEXT
typedef struct {
    struct mf_font_s font;
    const uint8_t *data;
    uint32_t count;
} RustFont;

static gU8 glyph_width(const struct mf_font_s *font, gU16 ch) {
    const RustFont *f = (const RustFont *)font;
    return ch >= font->fallback_character &&
           (uint32_t)(ch - font->fallback_character) < f->count ? font->width : 0;
}

static gU8 glyph_render(const struct mf_font_s *font, gI16 x, gI16 y, gU16 ch,
                        mf_pixel_callback_t pixel, void *state) {
    if (!glyph_width(font, ch)) return 0;
    const RustFont *f = (const RustFont *)font;
    size_t stride = (font->width + 7u) / 8u;
    const uint8_t *row = f->data + (size_t)(ch - font->fallback_character) * stride * font->height;
    for (unsigned j = 0; j < font->height; ++j, row += stride)
        for (unsigned i = 0; i < font->width; ++i)
            if (row[i / 8] & (0x80u >> (i % 8)))
                pixel(x + (int)i, y + (int)j, 1, 255, state);
    return font->width;
}
#endif

int ugfx_rs_register_font(const char *name, uint8_t w, uint8_t h, uint16_t first,
                          const uint8_t *data, uint32_t count) {
#if GDISP_NEED_TEXT
    RustFont *f = gfxAlloc(sizeof(*f));
    if (!f) return -3;
    struct mf_font_s font = {
        name, name, w, h, w, w, 0, h - 1, h,
        MF_FONT_FLAG_MONOSPACE | MF_FONT_FLAG_BW | FONT_FLAG_DYNAMIC | FONT_FLAG_UNLISTED,
        first, glyph_width, glyph_render
    };
    f->font = font;
    f->data = data;
    f->count = count;
    if (gdispAddFont(&f->font)) return 0;
    gfxFree(f);
    return -3;
#else
    return -1;
#endif
}

#if GDISP_NEED_IMAGE
#include "src/gfile/gfile_fs.h"
typedef struct {
    const uint8_t *bytes;
    gFileSize length;
} ImageBytes;

static gFileSize image_size(GFILE *f) { return ((ImageBytes *)f->obj)->length; }
static gBool image_seek(GFILE *f, gFileSize pos) { return pos >= 0 && pos <= image_size(f); }
static gBool image_eof(GFILE *f) { return f->pos == image_size(f); }
static int image_read(GFILE *f, void *dest, int size) {
    const ImageBytes *image = f->obj;
    gFileSize left = image->length - f->pos;
    if (size > left) size = left;
    if (size <= 0) return 0;
    memcpy(dest, image->bytes + f->pos, size);
    return size;
}
static const GFILEVMT image_vmt = {
    .flags = GFSFLG_SEEKABLE, .read = image_read, .setpos = image_seek,
    .getsize = image_size, .eof = image_eof
};

static int draw_image(GFILE *file, int16_t x, int16_t y) {
    gdispImage image = {0};
    gdispImageInit(&image);
    gdispImageError result = gdispImageOpenGFile(&image, file);
    if (result == GDISP_IMAGE_ERR_OK)
        result = gdispImageDraw(&image, x, y, image.width, image.height, 0, 0);
    if (image.fns) gdispImageClose(&image);
    return result;
}
#endif

int ugfx_rs_image(const uint8_t *bytes, int32_t length, int16_t x, int16_t y) {
#if GDISP_NEED_IMAGE
    ImageBytes source = {bytes, length};
    GFILE file = {&image_vmt, GFILEFLG_OPEN | GFILEFLG_READ | GFILEFLG_BINARY | GFILEFLG_CANSEEK, &source, 0};
    return draw_image(&file, x, y);
#else
    return -1;
#endif
}

int ugfx_rs_image_file(const char *name, int16_t x, int16_t y) {
#if GDISP_NEED_IMAGE
    return draw_image(gfileOpen(name, "rb"), x, y);
#else
    return -1;
#endif
}
