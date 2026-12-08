use ugfx::{Display, Error, Rgb};

extern "C" {
    fn test_display_pixel() -> u16;
}

fn main() {
    let mut screen = unsafe { Display::init_native().unwrap() };
    assert_eq!(screen.size(), (32, 32));
    screen.draw_pixel(3, 4, Rgb(255, 0, 0));
    assert_eq!(unsafe { test_display_pixel() }, 0xf800);
    assert_eq!(screen.draw_image(0, 0, &[]), Err(Error::Disabled));
    assert_eq!(
        screen.draw_text(0, 0, c"*", c"A", Rgb(0, 0, 0)),
        Err(Error::Disabled)
    );
}
