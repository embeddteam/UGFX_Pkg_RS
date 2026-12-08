//! Full-screen GWIN pages and timer-driven slide transitions.
use crate::widgets::{Container, Rect, Widget, WidgetBuilder, WidgetError, WidgetId};
use crate::Display;
use core::cell::Cell;

extern "C" {
    fn ugfx_rs_present_page();
}

/// A full-screen container. Child widgets borrow the page and move with it.
pub struct Page {
    container: Widget<'static, Container>,
    size: (i16, i16),
    sliding: Cell<bool>,
}

impl Display {
    /// Create a hidden page on the default display.
    pub fn page(&mut self, id: WidgetId) -> Result<Page, WidgetError> {
        let (width, height) = self.size();
        let bounds = Rect {
            x: 0,
            y: 0,
            width,
            height,
        };
        Ok(Page {
            container: self.widget(id, bounds).container(false)?,
            size: (width, height),
            sliding: Cell::new(false),
        })
    }
}

impl Page {
    pub fn child(&self, id: WidgetId, bounds: Rect) -> WidgetBuilder<'_> {
        self.container.child(id, bounds)
    }

    /// Show or hide an idle page. A running transition controls its pages' visibility.
    pub fn set_visible(&self, visible: bool) -> Result<(), SlideError> {
        if self.sliding.get() {
            return Err(SlideError::PageBusy);
        }
        self.container.set_visible(visible);
        Ok(())
    }
}

/// Direction of travel of both pages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlideDirection {
    Left,
    Right,
    Up,
    Down,
}

impl SlideDirection {
    fn position(self, distance: i16) -> (i16, i16) {
        match self {
            Self::Left => (-distance, 0),
            Self::Right => (distance, 0),
            Self::Up => (0, -distance),
            Self::Down => (0, distance),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlideError {
    SamePage,
    PageBusy,
    ZeroStep,
    ZeroPeriod,
}

/// Call `tick` from the UI loop every `period_ms()` milliseconds.
/// Dropping an unfinished transition immediately shows its destination.
#[must_use = "keep the transition until its timer ticks have completed"]
pub struct SlideTransition<'a> {
    from: &'a Page,
    to: &'a Page,
    direction: SlideDirection,
    length: u16,
    travelled: u16,
    step: u16,
    period_ms: u32,
}

impl<'a> SlideTransition<'a> {
    /// Present the source at the origin and position the destination just outside the display.
    pub fn start(
        from: &'a Page,
        to: &'a Page,
        direction: SlideDirection,
        step_px: u16,
        period_ms: u32,
    ) -> Result<Self, SlideError> {
        if core::ptr::eq(from, to) {
            return Err(SlideError::SamePage);
        }
        if from.sliding.get() || to.sliding.get() {
            return Err(SlideError::PageBusy);
        }
        if step_px == 0 {
            return Err(SlideError::ZeroStep);
        }
        if period_ms == 0 {
            return Err(SlideError::ZeroPeriod);
        }
        let length = match direction {
            SlideDirection::Left | SlideDirection::Right => from.size.0,
            SlideDirection::Up | SlideDirection::Down => from.size.1,
        };
        from.sliding.set(true);
        to.sliding.set(true);
        let (x, y) = direction.position(-length);
        to.container.set_visible(false);
        to.container.move_to(x, y);
        from.container.move_to(0, 0);
        from.container.set_visible(true);
        to.container.set_visible(true);
        unsafe { ugfx_rs_present_page() };
        Ok(Self {
            from,
            to,
            direction,
            length: length as u16,
            travelled: 0,
            step: step_px,
            period_ms,
        })
    }

    pub fn period_ms(&self) -> u32 {
        self.period_ms
    }

    /// Present one frame. Returns true once the destination is fully visible.
    pub fn tick(&mut self) -> bool {
        let remaining = self.length - self.travelled;
        if remaining <= self.step {
            self.finish();
            return true;
        }
        self.travelled += self.step;
        let (x, y) = self.direction.position(self.travelled as i16);
        self.from.container.move_to(x, y);
        let (x, y) = self
            .direction
            .position(self.travelled as i16 - self.length as i16);
        self.to.container.move_to(x, y);
        unsafe { ugfx_rs_present_page() };
        false
    }

    fn finish(&mut self) {
        if self.travelled == self.length {
            return;
        }
        self.from.container.set_visible(false);
        self.from.container.move_to(0, 0);
        self.to.container.move_to(0, 0);
        self.travelled = self.length;
        self.from.sliding.set(false);
        self.to.sliding.set(false);
        unsafe { ugfx_rs_present_page() };
    }
}

impl Drop for SlideTransition<'_> {
    fn drop(&mut self) {
        self.finish();
    }
}
