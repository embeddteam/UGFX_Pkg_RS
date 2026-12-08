#![cfg(feature = "rust-driver")]

use std::sync::Mutex;
use ugfx::pages::{SlideDirection, SlideError, SlideTransition};
use ugfx::widgets::{Rect, WidgetId};
use ugfx::{Display, DisplayDriver, Error, Rgb};

const W: usize = 48;
const H: usize = 35;
struct Panel {
    drawing: Mutex<[Rgb; W * H]>,
    visible: Mutex<[Rgb; W * H]>,
}
static PANEL: Panel = Panel {
    drawing: Mutex::new([Rgb(0, 0, 0); W * H]),
    visible: Mutex::new([Rgb(0, 0, 0); W * H]),
};

impl DisplayDriver for Panel {
    fn init(&self) -> Result<(i16, i16), Error> {
        Ok((W as i16, H as i16))
    }
    fn draw_pixel(&self, x: i16, y: i16, color: Rgb) {
        assert!((0..W as i16).contains(&x) && (0..H as i16).contains(&y));
        self.drawing.lock().unwrap()[y as usize * W + x as usize] = color;
    }
    fn flush(&self) {
        *self.visible.lock().unwrap() = *self.drawing.lock().unwrap();
    }
}

#[test]
#[ignore = "requires UGFX_BOARD_DIR=examples/widgets-board (absolute path)"]
fn slides_gwin_pages_and_their_children() {
    use SlideDirection::*;
    let mut display = unsafe { Display::init(&PANEL) }.unwrap();
    let first = display.page(WidgetId(1)).unwrap();
    let second = display.page(WidgetId(2)).unwrap();
    let marker = Rect {
        x: 4,
        y: 3,
        width: 16,
        height: 14,
    };
    let a = first.child(WidgetId(3), marker).container(true).unwrap();
    let b = second
        .child(
            WidgetId(4),
            Rect {
                x: 27,
                y: 18,
                ..marker
            },
        )
        .container(true)
        .unwrap();
    a.set_visible(true);
    b.set_visible(true);
    first.set_visible(true).unwrap();
    display.flush();
    let first_frame = *PANEL.visible.lock().unwrap();
    first.set_visible(false).unwrap();
    second.set_visible(true).unwrap();
    display.flush();
    let second_frame = *PANEL.visible.lock().unwrap();
    assert_ne!(first_frame, second_frame);

    assert_eq!(
        SlideTransition::start(&first, &first, Left, 1, 1).err(),
        Some(SlideError::SamePage)
    );
    assert_eq!(
        SlideTransition::start(&first, &second, Left, 0, 1).err(),
        Some(SlideError::ZeroStep)
    );
    assert_eq!(
        SlideTransition::start(&first, &second, Left, 1, 0).err(),
        Some(SlideError::ZeroPeriod)
    );
    for (direction, dx, dy, length) in [
        (Left, -1, 0, W),
        (Right, 1, 0, W),
        (Up, 0, -1, H),
        (Down, 0, 1, H),
    ] {
        let mut slide = SlideTransition::start(&first, &second, direction, 11, 20).unwrap();
        assert_eq!(slide.period_ms(), 20);
        assert_eq!(second.set_visible(false), Err(SlideError::PageBusy));
        assert_eq!(*PANEL.visible.lock().unwrap(), first_frame);
        assert_eq!(
            SlideTransition::start(&second, &first, direction, 1, 1).err(),
            Some(SlideError::PageBusy)
        );
        for frame in 1..=length.div_ceil(11) {
            let offset = (frame * 11).min(length);
            assert_eq!(slide.tick(), offset == length);
            let pixels = PANEL.visible.lock().unwrap();
            for y in 0..H {
                for x in 0..W {
                    let sx = x as i32 - dx * offset as i32;
                    let sy = y as i32 - dy * offset as i32;
                    let source = if (0..W as i32).contains(&sx) && (0..H as i32).contains(&sy) {
                        &first_frame
                    } else {
                        &second_frame
                    };
                    let index =
                        sy.rem_euclid(H as i32) as usize * W + sx.rem_euclid(W as i32) as usize;
                    assert_eq!(
                        pixels[y * W + x],
                        source[index],
                        "{direction:?} frame {frame} ({x},{y})"
                    );
                }
            }
        }
        assert!(slide.tick());
    }
    let mut reverse = SlideTransition::start(&second, &first, Right, 9, 20).unwrap();
    assert!(!reverse.tick());
    drop(reverse);
    assert_eq!(*PANEL.visible.lock().unwrap(), first_frame);
    let mut instant = SlideTransition::start(&first, &second, Left, u16::MAX, 1).unwrap();
    assert!(instant.tick());
    assert_eq!(*PANEL.visible.lock().unwrap(), second_frame);
}
