//! Run with UGFX_BOARD_DIR pointing to examples/widgets-board.
use std::sync::Mutex;
use ugfx::widgets::{Rect, WidgetError, WidgetId};
use ugfx::{Display, DisplayDriver, Error, Rgb};

const WIDTH: usize = 320;
struct Panel(Mutex<Vec<Rgb>>);
static PANEL: Panel = Panel(Mutex::new(Vec::new()));

impl DisplayDriver for Panel {
    fn init(&self) -> Result<(i16, i16), Error> {
        self.0.lock().unwrap().resize(WIDTH * 240, Rgb(0, 0, 0));
        Ok((WIDTH as i16, 240))
    }

    fn draw_pixel(&self, x: i16, y: i16, color: Rgb) {
        self.0.lock().unwrap()[y as usize * WIDTH + x as usize] = color;
    }
}

fn main() -> Result<(), WidgetError> {
    let mut display = unsafe { Display::init(&PANEL) }.unwrap();
    let area = Rect {
        x: 4,
        y: 4,
        width: 200,
        height: 120,
    };
    let row = Rect {
        x: 4,
        y: 4,
        width: 96,
        height: 24,
    };
    let frame = display
        .widget(WidgetId(1), area)
        .text(c"Settings")
        .frame()?;
    let pages = frame.child(WidgetId(2), area).tab_set(true)?;
    let tab = pages.add_tab(c"Display")?;
    let group = tab.child(WidgetId(3), row).container(false)?;
    let enabled = group.child(WidgetId(4), row).text(c"Enabled").checkbox()?;
    frame.set_visible(true);
    pages.set_visible(true);
    tab.select();
    group.set_visible(true);
    enabled.set_visible(true);
    enabled.set_checked(true);
    assert!(enabled.is_checked());

    let radio = display.widget(WidgetId(5), row).text(c"Auto").radio(1)?;
    radio.select();
    assert!(radio.is_selected());
    let label = display.widget(WidgetId(6), row).text(c"Level").label()?;
    label.set_border(true);
    label.set_text(c"Volume");
    let caption = std::ffi::CString::new(format!("Volume {}", 7)).unwrap();
    label.set_text_copy(&caption)?;
    let slider = display.widget(WidgetId(7), row).slider()?;
    slider.set_range(0, 10);
    slider.set_value(7);
    assert_eq!(slider.value(), 7);
    let progress = display.widget(WidgetId(8), row).progress_bar()?;
    progress.set_range(0, 100);
    progress.set_value(70);
    assert_eq!(progress.value(), 70);

    let list = display.widget(WidgetId(9), area).list(false)?;
    list.add_item(c"First")?;
    list.add_item(c"Second")?;
    list.set_selected(1, true);
    assert_eq!(list.selected(), Some(1));
    let field = display
        .widget(WidgetId(10), row)
        .text(c"Ada")
        .text_edit(32)?;
    assert_eq!(field.text_into(&mut [0; 32])?, c"Ada");
    let keyboard = display.widget(WidgetId(11), area).keyboard()?;
    keyboard.set_visible(true);
    let apply = display.button(WidgetId(12), row, c"Apply")?;
    apply.set_visible(true);
    assert!(!apply.is_pressed());

    let console = display.widget(WidgetId(13), area).console()?;
    console.set_visible(true);
    console.write(c"Ready\n");
    let graph = display.widget(WidgetId(14), area).graph()?;
    graph.set_visible(true);
    graph.set_origin(10, 10);
    graph.draw_axes();
    graph.start_series();
    graph.plot(1, 2);
    let image = display.widget(WidgetId(15), area).image()?;
    let name = std::ffi::CString::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/host-board/assets/pixel.bmp"
    ))
    .unwrap();
    assert!(image.open_file(&name));
    image.set_visible(true);
    let window = display.widget(WidgetId(16), area).window()?;
    window.set_visible(true);
    window.draw_line(0, 0, 10, 10);
    let scene = display.widget(WidgetId(17), area).gl3d()?;
    scene.set_visible(true);
    scene.clear(255, 0, 0);
    scene.triangle(
        [[-0.8, -0.8, 0.], [0.8, -0.8, 0.], [0., 0.8, 0.]],
        Rgb(0, 255, 0),
    );
    display.flush();
    assert!(PANEL.0.lock().unwrap().iter().any(|p| p.0 > 0));
    Ok(())
}
