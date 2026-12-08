#include <stdint.h>
#include <string.h>
#include "gfx.h"
#if GFX_USE_GWIN && GWIN_NEED_WIDGET
#include "src/gwin/gwin_class.h"
#endif

enum WidgetKind {
    KIND_WINDOW = 0,
    KIND_BUTTON = 1,
    KIND_LABEL = 2,
    KIND_CHECKBOX = 3,
    KIND_RADIO = 4,
    KIND_SLIDER = 5,
    KIND_PROGRESSBAR = 6,
    KIND_LIST = 7,
    KIND_TEXTEDIT = 8,
    KIND_KEYBOARD = 9,
    KIND_IMAGE = 10,
    KIND_CONTAINER = 11,
    KIND_FRAME = 12,
    KIND_TABSET = 13,
    KIND_CONSOLE = 14,
    KIND_GRAPH = 15,
    KIND_GL3D = 16,
};

#if GFX_USE_GWIN && GWIN_NEED_WIDGET && GWIN_WIDGET_TAGS
// GWIN and its listener share the process-wide lifetime of Display.
static GListener events;
static int listening;

static int listen_widgets(void) {
    if (listening) return 1;
    geventListenerInit(&events);
    if (!gwinAttachListener(&events)) {
        gfxSemDestroy(&events.waitqueue);
        return 0;
    }
    listening = 1;
    return 1;
}
#endif

int ugfx_rs_widget_create(int kind, uint16_t id, int16_t x, int16_t y,
                          int16_t w, int16_t h, void *parent, const char *label,
                          uint16_t option, void **out) {
#if GFX_USE_GWIN
    GWindowInit base = {0};
    base.x = x;
    base.y = y;
    base.width = w;
    base.height = h;
    #if GWIN_NEED_CONTAINERS
        base.parent = parent;
    #endif
    #if GDISP_NEED_TEXT
        if (!gwinGetDefaultFont()) gwinSetDefaultFont(gdispOpenFont("*"));
    #endif
    #if GWIN_NEED_WIDGET
        GWidgetInit wi;
        gwinWidgetClearInit(&wi);
        wi.g = base;
        wi.text = label;
        #if GWIN_WIDGET_TAGS
            wi.tag = id;
            if (!listen_widgets()) return -2;
        #else
            // Drawing-only windows do not use GEVENT tags.
            if (kind != KIND_WINDOW && kind != KIND_IMAGE && kind != KIND_GRAPH &&
                kind != KIND_CONSOLE && kind != KIND_GL3D) return -1;
        #endif
    #endif
    switch (kind) {
    #if GFX_USE_GWIN
    case KIND_WINDOW: *out = gwinGWindowCreate(GDISP, 0, &base); break;
    #endif
    #if GWIN_NEED_BUTTON
    case KIND_BUTTON: *out = gwinButtonCreate(0, &wi); break;
    #endif
    #if GWIN_NEED_LABEL
    case KIND_LABEL: *out = gwinLabelCreate(0, &wi); break;
    #endif
    #if GWIN_NEED_CHECKBOX
    case KIND_CHECKBOX: *out = gwinCheckboxCreate(0, &wi); break;
    #endif
    #if GWIN_NEED_RADIO
    case KIND_RADIO: *out = gwinRadioCreate(0, &wi, option); break;
    #endif
    #if GWIN_NEED_SLIDER
    case KIND_SLIDER: *out = gwinSliderCreate(0, &wi); break;
    #endif
    #if GWIN_NEED_PROGRESSBAR
    case KIND_PROGRESSBAR: *out = gwinProgressbarCreate(0, &wi); break;
    #endif
    #if GWIN_NEED_LIST
    case KIND_LIST: *out = gwinListCreate(0, &wi, option != 0); break;
    #endif
    #if GWIN_NEED_TEXTEDIT
    case KIND_TEXTEDIT: *out = gwinTexteditCreate(0, &wi, option); break;
    #endif
    #if GWIN_NEED_KEYBOARD
    case KIND_KEYBOARD:
        *out = gwinKeyboardCreate(0, &wi);
        #if GWIN_WIDGET_TAGS
            if (*out && !geventAttachSource(&events, gwinKeyboardGetEventSource(*out), 0)) {
                gwinDestroy(*out);
                *out = 0;
                return -2;
            }
        #endif
        break;
    #endif
    #if GWIN_NEED_IMAGE
    case KIND_IMAGE: *out = gwinImageCreate(0, &base); break;
    #endif
    #if GWIN_NEED_CONTAINER
    case KIND_CONTAINER: *out = gwinContainerCreate(0, &wi, option ? GWIN_CONTAINER_BORDER : 0); break;
    #endif
    #if GWIN_NEED_FRAME
    case KIND_FRAME: *out = gwinGFrameCreate(GDISP, 0, &wi, GWIN_FRAME_KEEPONCLOSE | GWIN_FRAME_CLOSE_BTN | GWIN_FRAME_MINMAX_BTN); break;
    #endif
    #if GWIN_NEED_TABSET
    case KIND_TABSET: *out = gwinGTabsetCreate(GDISP, 0, &wi, option ? GWIN_TABSET_BORDER : 0); break;
    #endif
    #if GWIN_NEED_CONSOLE
    case KIND_CONSOLE: *out = gwinConsoleCreate(0, &base); break;
    #endif
    #if GWIN_NEED_GRAPH
    case KIND_GRAPH: *out = gwinGraphCreate(0, &base); break;
    #endif
    #if GWIN_NEED_GL3D
    case KIND_GL3D: *out = gwinGL3DCreate(0, &base); break;
    #endif
    default: return -1;
    }
    return *out ? 0 : -3;
#else
    return -1;
#endif
}

void ugfx_rs_widget_visible(void *handle, int visible) {
#if GFX_USE_GWIN
    gwinSetVisible(handle, visible != 0);
#endif
}

void ugfx_rs_widget_move(void *handle, int16_t x, int16_t y) {
#if GFX_USE_GWIN
    gwinMove(handle, x, y);
#endif
}

void ugfx_rs_present_page(void) {
#if GFX_USE_GWIN && GWIN_NEED_CONTAINER
    _gwinFlushRedraws(REDRAW_WAIT);
    gdispFlush();
#endif
}

void ugfx_rs_widget_enabled(void *handle, int enabled) {
#if GFX_USE_GWIN
    gwinSetEnabled(handle, enabled != 0);
#endif
}

int ugfx_rs_widget_focus(void *handle) {
#if GFX_USE_GWIN && GWIN_NEED_WIDGET && (GINPUT_NEED_KEYBOARD || GWIN_NEED_KEYBOARD)
    return gwinSetFocus(handle);
#else
    return 0;
#endif
}

void ugfx_rs_widget_destroy(void *handle) {
#if GFX_USE_GWIN
    gwinDestroy(handle);
#endif
}

void ugfx_rs_widget_text(void *handle, const char *text) {
#if GFX_USE_GWIN && GWIN_NEED_WIDGET
    gwinSetText(handle, text, gFalse);
#endif
}

int ugfx_rs_set_owned_text(void *handle, const char *text) {
#if GFX_USE_GWIN && GWIN_NEED_WIDGET
    GHandle h = handle;
    if (!*text) {
        gwinSetText(h, "", gFalse);
        return 1;
    }
    size_t len = strlen(text) + 1;
    char *copy = gfxAlloc(len);
    if (!copy) return 0;
    memcpy(copy, text, len);
    gwinSetText(h, copy, gFalse);
    h->flags |= GWIN_FLG_ALLOCTXT;
    return 1;
#else
    return 0;
#endif
}

int ugfx_rs_read_text(void *handle, char *output, size_t capacity) {
#if GFX_USE_GWIN && GWIN_NEED_WIDGET
    const char *text = gwinGetText(handle);
    if (!text) return 0;
    size_t len = strlen(text) + 1;
    if (len > capacity) return 0;
    memcpy(output, text, len);
    return 1;
#else
    return 0;
#endif
}

// Copy event payloads while the GEVENT buffer is held. No native handle escapes.
int ugfx_rs_poll_widget(uint16_t *id, int32_t *value, uint8_t key[8]) {
#if GFX_USE_GWIN && GWIN_NEED_WIDGET && GWIN_WIDGET_TAGS
    if (!listening) return 0;
    GEvent *e = geventEventWait(&events, gDelayNone);
    if (!e) return 0;
    int kind = 0;
    #if GWIN_NEED_KEYBOARD
    if (e->type == GEVENT_KEYBOARD) {
        GEventKeyboard *ke = (GEventKeyboard *)e;
        *value = ke->bytecount > 8 ? 8 : ke->bytecount;
        memcpy(key, ke->c, *value);
        geventEventComplete(&events);
        return KIND_KEYBOARD;
    }
    #endif
    if (e->type >= GEVENT_GWIN_FIRST)
        *id = ((GEventGWin *)e)->tag;
    switch (e->type) {
    #if GWIN_NEED_BUTTON
    case GEVENT_GWIN_BUTTON: kind = KIND_BUTTON; break;
    #endif
    #if GWIN_NEED_CHECKBOX
    case GEVENT_GWIN_CHECKBOX: kind = KIND_CHECKBOX; *value = ((GEventGWinCheckbox *)e)->isChecked; break;
    #endif
    #if GWIN_NEED_RADIO
    case GEVENT_GWIN_RADIO: kind = KIND_RADIO; *value = ((GEventGWinRadio *)e)->group; break;
    #endif
    #if GWIN_NEED_SLIDER
    case GEVENT_GWIN_SLIDER: kind = KIND_SLIDER; *value = ((GEventGWinSlider *)e)->position; break;
    #endif
    #if GWIN_NEED_LIST
    case GEVENT_GWIN_LIST: kind = KIND_LIST; *value = ((GEventGWinList *)e)->item; break;
    #endif
    #if GWIN_NEED_TABSET
    case GEVENT_GWIN_TABSET: kind = KIND_TABSET; *value = ((GEventGWinTabset *)e)->nPage; break;
    #endif
    case GEVENT_GWIN_CLOSE: kind = KIND_FRAME; break;
    }
    geventEventComplete(&events);
    return kind;
#else
    return 0;
#endif
}

void ugfx_rs_checkbox_set_checked(void *h, int checked) {
#if GFX_USE_GWIN && GWIN_NEED_CHECKBOX
    gwinCheckboxCheck(h, checked);
#endif
}

int ugfx_rs_checkbox_is_checked(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_CHECKBOX
    return gwinCheckboxIsChecked(h);
#else
    return 0;
#endif
}

void ugfx_rs_radio_select(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_RADIO
    gwinRadioPress(h);
#endif
}

int ugfx_rs_radio_is_selected(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_RADIO
    return gwinRadioIsPressed(h);
#else
    return 0;
#endif
}

int ugfx_rs_button_is_pressed(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_BUTTON
    return gwinButtonIsPressed(h);
#else
    return 0;
#endif
}

void ugfx_rs_label_set_border(void *h, int border) {
#if GFX_USE_GWIN && GWIN_NEED_LABEL
    gwinLabelSetBorder(h, border);
#endif
}

void ugfx_rs_slider_set_range(void *h, int16_t min, int16_t max) {
#if GFX_USE_GWIN && GWIN_NEED_SLIDER
    gwinSliderSetRange(h, min, max);
#endif
}

void ugfx_rs_slider_set_value(void *h, int16_t value) {
#if GFX_USE_GWIN && GWIN_NEED_SLIDER
    gwinSliderSetPosition(h, value);
#endif
}

int ugfx_rs_slider_value(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_SLIDER
    return gwinSliderGetPosition(h);
#else
    return 0;
#endif
}

void ugfx_rs_progressbar_set_range(void *h, int16_t min, int16_t max) {
#if GFX_USE_GWIN && GWIN_NEED_PROGRESSBAR
    gwinProgressbarSetRange(h, min, max);
#endif
}

void ugfx_rs_progressbar_set_value(void *h, int16_t value) {
#if GFX_USE_GWIN && GWIN_NEED_PROGRESSBAR
    gwinProgressbarSetPosition(h, value);
#endif
}

int ugfx_rs_progressbar_value(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_PROGRESSBAR
    return gwinProgressbarGetPosition(h);
#else
    return 0;
#endif
}

int ugfx_rs_list_add_item(void *h, const char * text) {
#if GFX_USE_GWIN && GWIN_NEED_LIST
    return gwinListAddItem(h, text, gTrue);
#else
    return -1;
#endif
}

void ugfx_rs_list_set_selected(void *h, uint16_t index, int selected) {
#if GFX_USE_GWIN && GWIN_NEED_LIST
    gwinListSetSelected(h, index, selected);
#endif
}

int ugfx_rs_list_selected(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_LIST
    return gwinListGetSelected(h);
#else
    return -1;
#endif
}

int ugfx_rs_list_is_selected(void *h, uint16_t index) {
#if GFX_USE_GWIN && GWIN_NEED_LIST
    return gwinListItemIsSelected(h, index);
#else
    return 0;
#endif
}

void ugfx_rs_list_clear(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_LIST
    gwinListDeleteAll(h);
#endif
}

void ugfx_rs_console_write(void *h, const char * text) {
#if GFX_USE_GWIN && GWIN_NEED_CONSOLE
    gwinPutString(h, text);
#endif
}

void ugfx_rs_graph_set_origin(void *h, int16_t x, int16_t y) {
#if GFX_USE_GWIN && GWIN_NEED_GRAPH
    gwinGraphSetOrigin(h, x, y);
#endif
}

void ugfx_rs_graph_draw_axes(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_GRAPH
    gwinGraphDrawAxis(h);
#endif
}

void ugfx_rs_graph_start_series(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_GRAPH
    gwinGraphStartSet(h);
#endif
}

void ugfx_rs_graph_plot(void *h, int16_t x, int16_t y) {
#if GFX_USE_GWIN && GWIN_NEED_GRAPH
    gwinGraphDrawPoint(h, x, y);
#endif
}

int ugfx_rs_image_open_file(void *h, const char * name) {
#if GFX_USE_GWIN && GWIN_NEED_IMAGE
    GFILE *file = gfileOpen(name, "rb");
    return file && gwinImageOpenGFile(h, file);
#else
    return 0;
#endif
}

void ugfx_rs_window_draw_line(void *h, int16_t x1, int16_t y1, int16_t x2, int16_t y2) {
#if GFX_USE_GWIN && GFX_USE_GWIN
    gwinDrawLine(h, x1, y1, x2, y2);
#endif
}

void ugfx_rs_gl3d_clear(void *h, uint8_t r, uint8_t g, uint8_t b) {
#if GFX_USE_GWIN && GWIN_NEED_GL3D
    glClearColor(r / 255.f, g / 255.f, b / 255.f, 1.f);
    glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
    gwinRedraw(h);
#endif
}

void *ugfx_rs_add_tab(void *h, const char *title) {
#if GFX_USE_GWIN && GWIN_NEED_TABSET
    return gwinTabsetAddTab(h, title, gFalse);
#else
    return 0;
#endif
}

void ugfx_rs_select_tab(void *h) {
#if GFX_USE_GWIN && GWIN_NEED_TABSET
    gwinTabsetSetTab(h);
#endif
}

void ugfx_rs_triangle(void *h, const float *vertices, uint8_t r, uint8_t g, uint8_t b) {
#if GFX_USE_GWIN && GWIN_NEED_GL3D
    glColor3f(r / 255.f, g / 255.f, b / 255.f);
    glBegin(GL_TRIANGLES);
    for (unsigned i = 0; i < 3; ++i)
        glVertex3f(vertices[3*i], vertices[3*i+1], vertices[3*i+2]);
    glEnd();
    gwinRedraw(h);
#endif
}

