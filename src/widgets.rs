//! Owned GWIN controls and typed events for a process-wide Display.
//! A control starts hidden. Children borrow their container and cannot outlive it.
use super::Display;
use core::{
    ffi::{c_char, c_int, c_void, CStr},
    marker::PhantomData,
    ptr::{self, NonNull},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidgetId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetError {
    Disabled,
    InvalidSize,
    ListenerUnavailable,
    CreationFailed,
    OutOfMemory,
    BufferTooSmall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyInput {
    bytes: [u8; 8],
    len: u8,
}

impl KeyInput {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetEvent {
    ButtonClicked(WidgetId),
    CheckboxChanged(WidgetId, bool),
    RadioSelected(WidgetId, u16),
    SliderChanged(WidgetId, i32),
    ListSelectionChanged(WidgetId, i32),
    TabSelected(WidgetId, i32),
    CloseRequested(WidgetId),
    KeyPressed(KeyInput),
}

extern "C" {
    fn ugfx_rs_widget_create(
        kind: c_int,
        id: u16,
        x: i16,
        y: i16,
        w: i16,
        h: i16,
        parent: *mut c_void,
        label: *const c_char,
        option: u16,
        out: *mut *mut c_void,
    ) -> c_int;
    fn ugfx_rs_widget_visible(h: *mut c_void, visible: c_int);
    fn ugfx_rs_widget_move(h: *mut c_void, x: i16, y: i16);
    fn ugfx_rs_widget_focus(h: *mut c_void) -> c_int;
    fn ugfx_rs_widget_enabled(h: *mut c_void, enabled: c_int);
    fn ugfx_rs_set_owned_text(h: *mut c_void, text: *const c_char) -> c_int;
    fn ugfx_rs_triangle(h: *mut c_void, vertices: *const f32, r: u8, g: u8, b: u8);
    fn ugfx_rs_widget_text(h: *mut c_void, text: *const c_char);
    fn ugfx_rs_read_text(h: *mut c_void, output: *mut c_char, capacity: usize) -> c_int;
    fn ugfx_rs_widget_destroy(h: *mut c_void);
    fn ugfx_rs_add_tab(h: *mut c_void, title: *const c_char) -> *mut c_void;
    fn ugfx_rs_select_tab(h: *mut c_void);
    fn ugfx_rs_poll_widget(id: *mut u16, value: *mut i32, key: *mut u8) -> c_int;
    fn ugfx_rs_checkbox_set_checked(h: *mut c_void, checked: c_int);
    fn ugfx_rs_checkbox_is_checked(h: *mut c_void) -> c_int;
    fn ugfx_rs_radio_select(h: *mut c_void);
    fn ugfx_rs_radio_is_selected(h: *mut c_void) -> c_int;
    fn ugfx_rs_button_is_pressed(h: *mut c_void) -> c_int;
    fn ugfx_rs_label_set_border(h: *mut c_void, border: c_int);
    fn ugfx_rs_slider_set_range(h: *mut c_void, min: i16, max: i16);
    fn ugfx_rs_slider_set_value(h: *mut c_void, value: i16);
    fn ugfx_rs_slider_value(h: *mut c_void) -> c_int;
    fn ugfx_rs_progressbar_set_range(h: *mut c_void, min: i16, max: i16);
    fn ugfx_rs_progressbar_set_value(h: *mut c_void, value: i16);
    fn ugfx_rs_progressbar_value(h: *mut c_void) -> c_int;
    fn ugfx_rs_list_add_item(h: *mut c_void, text: *const c_char) -> c_int;
    fn ugfx_rs_list_set_selected(h: *mut c_void, index: u16, selected: c_int);
    fn ugfx_rs_list_selected(h: *mut c_void) -> c_int;
    fn ugfx_rs_list_is_selected(h: *mut c_void, index: u16) -> c_int;
    fn ugfx_rs_list_clear(h: *mut c_void);
    fn ugfx_rs_console_write(h: *mut c_void, text: *const c_char);
    fn ugfx_rs_graph_set_origin(h: *mut c_void, x: i16, y: i16);
    fn ugfx_rs_graph_draw_axes(h: *mut c_void);
    fn ugfx_rs_graph_start_series(h: *mut c_void);
    fn ugfx_rs_graph_plot(h: *mut c_void, x: i16, y: i16);
    fn ugfx_rs_image_open_file(h: *mut c_void, name: *const c_char) -> c_int;
    fn ugfx_rs_window_draw_line(h: *mut c_void, x1: i16, y1: i16, x2: i16, y2: i16);
    fn ugfx_rs_gl3d_clear(h: *mut c_void, r: u8, g: u8, b: u8);

}

// These marker types select the operations supported by the native GWIN class.
pub enum Window {}
pub enum Button {}
pub enum Label {}
pub enum Checkbox {}
pub enum Radio {}
pub enum Slider {}
pub enum ProgressBar {}
pub enum List {}
pub enum TextEdit {}
pub enum Keyboard {}
pub enum Image {}
pub enum Container {}
pub enum Frame {}
pub enum TabSet {}
pub enum Console {}
pub enum Graph {}
pub enum Gl3d {}
pub enum Tab {}

pub struct Widget<'parent, K> {
    handle: NonNull<c_void>,
    _parent: PhantomData<&'parent K>,
}

impl<K> Drop for Widget<'_, K> {
    fn drop(&mut self) {
        unsafe { ugfx_rs_widget_destroy(self.handle.as_ptr()) }
    }
}

impl<K> Widget<'_, K> {
    /// Borrow the native GHandle for uGFX extensions. The widget retains ownership.
    /// Native callers must not destroy the handle or use it after the widget is dropped.
    pub fn as_raw(&self) -> *mut c_void {
        self.handle.as_ptr()
    }

    /// Move relative to the parent's client area, or to the display for a root widget.
    pub fn move_to(&self, x: i16, y: i16) {
        unsafe { ugfx_rs_widget_move(self.handle.as_ptr(), x, y) }
    }

    pub fn set_visible(&self, visible: bool) {
        unsafe { ugfx_rs_widget_visible(self.handle.as_ptr(), visible.into()) }
    }
    pub fn set_enabled(&self, enabled: bool) {
        unsafe { ugfx_rs_widget_enabled(self.handle.as_ptr(), enabled.into()) }
    }
    /// Returns false when this control cannot take keyboard focus.
    pub fn focus(&self) -> bool {
        unsafe { ugfx_rs_widget_focus(self.handle.as_ptr()) != 0 }
    }
}

pub struct WidgetBuilder<'parent> {
    id: WidgetId,
    rect: Rect,
    parent: *mut c_void,
    label: &'static CStr,
    _parent: PhantomData<&'parent ()>,
}

impl Display {
    /// Start a root widget with event tag zero. Use `.id(...)` to set a different tag.
    pub fn widget(&mut self, rect: Rect) -> WidgetBuilder<'static> {
        WidgetBuilder::new(rect, ptr::null_mut())
    }

    pub fn button(
        &mut self,
        id: WidgetId,
        rect: Rect,
        label: &'static CStr,
    ) -> Result<Widget<'static, Button>, WidgetError> {
        self.widget(rect).id(id).text(label).button()
    }

    /// Copies a GEVENT payload without blocking. Poll promptly after input dispatch.
    pub fn poll_widget_event(&mut self) -> Option<WidgetEvent> {
        use WidgetEvent::*;
        let mut id = WidgetId(0);
        let mut value = 0;
        let mut bytes = [0u8; 8];
        match unsafe { ugfx_rs_poll_widget(&mut id.0, &mut value, bytes.as_mut_ptr()) } {
            1 => Some(ButtonClicked(id)),
            3 => Some(CheckboxChanged(id, value != 0)),
            4 => Some(RadioSelected(id, value as u16)),
            5 => Some(SliderChanged(id, value)),
            7 => Some(ListSelectionChanged(id, value)),
            9 => Some(KeyPressed(KeyInput {
                bytes,
                len: value as u8,
            })),
            12 => Some(CloseRequested(id)),
            13 => Some(TabSelected(id, value)),
            _ => None,
        }
    }
}

impl<'p> WidgetBuilder<'p> {
    fn new(rect: Rect, parent: *mut c_void) -> Self {
        Self {
            id: WidgetId(0),
            rect,
            parent,
            label: c"",
            _parent: PhantomData,
        }
    }

    /// Set the tag returned in events from this widget.
    pub fn id(mut self, id: WidgetId) -> Self {
        self.id = id;
        self
    }

    /// The native widget retains this label for its lifetime.
    pub fn text(mut self, label: &'static CStr) -> Self {
        self.label = label;
        self
    }

    fn create<K>(self, kind: c_int, option: u16) -> Result<Widget<'p, K>, WidgetError> {
        let r = self.rect;
        if r.width <= 0 || r.height <= 0 {
            return Err(WidgetError::InvalidSize);
        }
        let mut handle = ptr::null_mut();
        match unsafe {
            ugfx_rs_widget_create(
                kind,
                self.id.0,
                r.x,
                r.y,
                r.width,
                r.height,
                self.parent,
                self.label.as_ptr(),
                option,
                &mut handle,
            )
        } {
            0 => Ok(Widget {
                handle: NonNull::new(handle).ok_or(WidgetError::CreationFailed)?,
                _parent: PhantomData,
            }),
            -1 => Err(WidgetError::Disabled),
            -2 => Err(WidgetError::ListenerUnavailable),
            _ => Err(WidgetError::CreationFailed),
        }
    }

    pub fn window(self) -> Result<Widget<'p, Window>, WidgetError> {
        self.create(0, 0)
    }
    pub fn button(self) -> Result<Widget<'p, Button>, WidgetError> {
        self.create(1, 0)
    }
    pub fn label(self) -> Result<Widget<'p, Label>, WidgetError> {
        self.create(2, 0)
    }
    pub fn checkbox(self) -> Result<Widget<'p, Checkbox>, WidgetError> {
        self.create(3, 0)
    }
    pub fn radio(self, group: u16) -> Result<Widget<'p, Radio>, WidgetError> {
        self.create(4, group)
    }
    pub fn slider(self) -> Result<Widget<'p, Slider>, WidgetError> {
        self.create(5, 0)
    }
    pub fn progress_bar(self) -> Result<Widget<'p, ProgressBar>, WidgetError> {
        self.create(6, 0)
    }
    pub fn list(self, multiple: bool) -> Result<Widget<'p, List>, WidgetError> {
        self.create(7, multiple.into())
    }
    pub fn text_edit(self, max_bytes: u16) -> Result<Widget<'p, TextEdit>, WidgetError> {
        self.create(8, max_bytes)
    }
    pub fn keyboard(self) -> Result<Widget<'p, Keyboard>, WidgetError> {
        self.create(9, 0)
    }
    pub fn image(self) -> Result<Widget<'p, Image>, WidgetError> {
        self.create(10, 0)
    }
    pub fn container(self, border: bool) -> Result<Widget<'p, Container>, WidgetError> {
        self.create(11, border.into())
    }
    pub fn frame(self) -> Result<Widget<'p, Frame>, WidgetError> {
        self.create(12, 0)
    }
    pub fn tab_set(self, border: bool) -> Result<Widget<'p, TabSet>, WidgetError> {
        self.create(13, border.into())
    }
    pub fn console(self) -> Result<Widget<'p, Console>, WidgetError> {
        self.create(14, 0)
    }
    pub fn graph(self) -> Result<Widget<'p, Graph>, WidgetError> {
        self.create(15, 0)
    }
    pub fn gl3d(self) -> Result<Widget<'p, Gl3d>, WidgetError> {
        self.create(16, 0)
    }
}

pub trait Parent {}
impl Parent for Container {}
impl Parent for Frame {}
impl Parent for Tab {}
impl<K: Parent> Widget<'_, K> {
    /// Bounds are relative to this container's client area.
    pub fn child(&self, rect: Rect) -> WidgetBuilder<'_> {
        WidgetBuilder::new(rect, self.handle.as_ptr())
    }
}

impl Widget<'_, TabSet> {
    pub fn add_tab(&self, title: &'static CStr) -> Result<Widget<'_, Tab>, WidgetError> {
        let handle = NonNull::new(unsafe { ugfx_rs_add_tab(self.handle.as_ptr(), title.as_ptr()) })
            .ok_or(WidgetError::CreationFailed)?;
        Ok(Widget {
            handle,
            _parent: PhantomData,
        })
    }
}
impl Widget<'_, Tab> {
    pub fn select(&self) {
        unsafe { ugfx_rs_select_tab(self.handle.as_ptr()) }
    }
}

pub trait Caption {}
impl Caption for Button {}
impl Caption for Checkbox {}
impl Caption for Label {}
impl Caption for Radio {}
impl Caption for Frame {}
impl Caption for Container {}
impl Caption for Slider {}
impl Caption for ProgressBar {}
impl<K: Caption> Widget<'_, K> {
    /// Copy a temporary caption into the native widget. Allocation failure keeps the old caption.
    pub fn set_text_copy(&self, label: &CStr) -> Result<(), WidgetError> {
        if unsafe { ugfx_rs_set_owned_text(self.handle.as_ptr(), label.as_ptr()) } == 0 {
            return Err(WidgetError::OutOfMemory);
        }
        Ok(())
    }
    pub fn set_text(&self, label: &'static CStr) {
        unsafe { ugfx_rs_widget_text(self.handle.as_ptr(), label.as_ptr()) }
    }
}

impl Widget<'_, TextEdit> {
    /// Copy the current text into caller-owned storage, including its trailing NUL.
    pub fn text_into<'a>(&self, dest: &'a mut [u8]) -> Result<&'a CStr, WidgetError> {
        if unsafe { ugfx_rs_read_text(self.handle.as_ptr(), dest.as_mut_ptr().cast(), dest.len()) }
            == 0
        {
            return Err(WidgetError::BufferTooSmall);
        }
        CStr::from_bytes_until_nul(dest).map_err(|_| WidgetError::BufferTooSmall)
    }
}

impl Widget<'_, Checkbox> {
    pub fn set_checked(&self, checked: bool) {
        unsafe { ugfx_rs_checkbox_set_checked(self.handle.as_ptr(), checked.into()) }
    }

    pub fn is_checked(&self) -> bool {
        (unsafe { ugfx_rs_checkbox_is_checked(self.handle.as_ptr()) }) != 0
    }
}

impl Widget<'_, Radio> {
    pub fn select(&self) {
        unsafe { ugfx_rs_radio_select(self.handle.as_ptr()) }
    }

    pub fn is_selected(&self) -> bool {
        (unsafe { ugfx_rs_radio_is_selected(self.handle.as_ptr()) }) != 0
    }
}

impl Widget<'_, Button> {
    pub fn is_pressed(&self) -> bool {
        (unsafe { ugfx_rs_button_is_pressed(self.handle.as_ptr()) }) != 0
    }
}
impl Widget<'_, Label> {
    pub fn set_border(&self, border: bool) {
        unsafe { ugfx_rs_label_set_border(self.handle.as_ptr(), border.into()) }
    }
}
impl Widget<'_, Slider> {
    pub fn set_range(&self, min: i16, max: i16) {
        unsafe { ugfx_rs_slider_set_range(self.handle.as_ptr(), min, max) }
    }

    pub fn set_value(&self, value: i16) {
        unsafe { ugfx_rs_slider_set_value(self.handle.as_ptr(), value) }
    }

    pub fn value(&self) -> i32 {
        unsafe { ugfx_rs_slider_value(self.handle.as_ptr()) }
    }
}

impl Widget<'_, ProgressBar> {
    pub fn set_range(&self, min: i16, max: i16) {
        unsafe { ugfx_rs_progressbar_set_range(self.handle.as_ptr(), min, max) }
    }

    pub fn set_value(&self, value: i16) {
        unsafe { ugfx_rs_progressbar_set_value(self.handle.as_ptr(), value) }
    }

    pub fn value(&self) -> i32 {
        unsafe { ugfx_rs_progressbar_value(self.handle.as_ptr()) }
    }
}

impl Widget<'_, List> {
    pub fn add_item(&self, text: &CStr) -> Result<u32, WidgetError> {
        u32::try_from(unsafe { ugfx_rs_list_add_item(self.handle.as_ptr(), text.as_ptr()) })
            .map_err(|_| WidgetError::OutOfMemory)
    }

    pub fn set_selected(&self, index: u16, selected: bool) {
        unsafe { ugfx_rs_list_set_selected(self.handle.as_ptr(), index, selected.into()) }
    }

    pub fn selected(&self) -> Option<u32> {
        u32::try_from(unsafe { ugfx_rs_list_selected(self.handle.as_ptr()) }).ok()
    }

    pub fn is_selected(&self, index: u16) -> bool {
        (unsafe { ugfx_rs_list_is_selected(self.handle.as_ptr(), index) }) != 0
    }

    pub fn clear(&self) {
        unsafe { ugfx_rs_list_clear(self.handle.as_ptr()) }
    }
}

impl Widget<'_, Console> {
    pub fn write(&self, text: &CStr) {
        unsafe { ugfx_rs_console_write(self.handle.as_ptr(), text.as_ptr()) }
    }
}
impl Widget<'_, Graph> {
    pub fn set_origin(&self, x: i16, y: i16) {
        unsafe { ugfx_rs_graph_set_origin(self.handle.as_ptr(), x, y) }
    }

    pub fn draw_axes(&self) {
        unsafe { ugfx_rs_graph_draw_axes(self.handle.as_ptr()) }
    }

    pub fn start_series(&self) {
        unsafe { ugfx_rs_graph_start_series(self.handle.as_ptr()) }
    }

    pub fn plot(&self, x: i16, y: i16) {
        unsafe { ugfx_rs_graph_plot(self.handle.as_ptr(), x, y) }
    }
}

impl Widget<'_, Image> {
    pub fn open_file(&self, name: &CStr) -> bool {
        (unsafe { ugfx_rs_image_open_file(self.handle.as_ptr(), name.as_ptr()) }) != 0
    }
}
impl Widget<'_, Window> {
    pub fn draw_line(&self, x1: i16, y1: i16, x2: i16, y2: i16) {
        unsafe { ugfx_rs_window_draw_line(self.handle.as_ptr(), x1, y1, x2, y2) }
    }
}
impl Widget<'_, Gl3d> {
    pub fn clear(&self, r: u8, g: u8, b: u8) {
        unsafe { ugfx_rs_gl3d_clear(self.handle.as_ptr(), r, g, b) }
    }

    /// Draw a flat-colored triangle in normalized device coordinates.
    pub fn triangle(&self, vertices: [[f32; 3]; 3], color: super::Rgb) {
        unsafe {
            ugfx_rs_triangle(
                self.handle.as_ptr(),
                vertices.as_ptr().cast(),
                color.0,
                color.1,
                color.2,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widget_id_defaults_to_zero_and_can_be_overridden() {
        let rect = Rect {
            x: 0,
            y: 0,
            width: 20,
            height: 10,
        };
        let builder = WidgetBuilder::new(rect, ptr::null_mut()).text(c"Status");
        assert_eq!(builder.id, WidgetId(0));
        assert_eq!(builder.id(WidgetId(42)).id, WidgetId(42));
    }
}
