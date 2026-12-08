use std::sync::Mutex;
use ugfx::{Display, DisplayDriver, Error, Rgb};

const BLACK: Rgb = Rgb(0, 0, 0);
const WHITE: Rgb = Rgb(255, 255, 255);
const RED: Rgb = Rgb(255, 0, 0);
const WIDTH: usize = 48;
const HEIGHT: usize = 32;
static PANEL: Framebuffer = Framebuffer(Mutex::new([BLACK; WIDTH * HEIGHT]));

struct Framebuffer(Mutex<[Rgb; WIDTH * HEIGHT]>);

impl DisplayDriver for Framebuffer {
    fn init(&self) -> Result<(i16, i16), Error> {
        Ok((WIDTH as i16, HEIGHT as i16))
    }
    fn draw_pixel(&self, x: i16, y: i16, color: Rgb) {
        self.0.lock().unwrap()[y as usize * WIDTH + x as usize] = color;
    }
}

fn main() -> Result<(), Error> {
    // The application's only initialization, before rendering begins.
    let mut display = unsafe { Display::init(&PANEL)? };
    assert_eq!(display.size(), (WIDTH as i16, HEIGHT as i16));
    display.clear(BLACK);
    display.fill_rect(0, 0, 2, 2, WHITE);
    display.draw_text(8, 4, c"courbd20", c"OK", WHITE)?;

    // Cyrillic А, U+0410. Three pixels per row, high bit on the left.
    display.register_font(c"board-3x3", 3, 3, 0x0410, &[0x40, 0xe0, 0xa0])?;
    display.draw_text(2, 2, c"board-3x3", c"А", WHITE)?;
    display.draw_image(0, 0, include_bytes!("host-board/assets/pixel.bmp"))?;
    display.draw_bitmap(-1, 5, 2, 1, &[BLACK, RED])?;
    #[cfg(test)]
    {
        let path = std::ffi::CString::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/host-board/assets/pixel.bmp"
        ))
        .unwrap();
        display.draw_image_file(6, 0, &path)?;
        assert_eq!(PANEL.0.lock().unwrap()[6], RED);
        assert_eq!(
            display.draw_image_file(6, 0, c"missing-resource.bmp"),
            Err(Error::Image(0x8005))
        );
        assert_eq!(
            display.register_font(c"empty", 3, 3, 0, &[]),
            Err(Error::InvalidFont)
        );
        assert_eq!(
            display.draw_bitmap(0, 0, 2, 2, &[RED]),
            Err(Error::InvalidBitmap)
        );
    }
    display.flush();

    let pixels = PANEL.0.lock().unwrap();
    assert_eq!(pixels[0], RED);
    assert_eq!(pixels[WIDTH + 1], WHITE);
    assert_eq!(pixels[5 * WIDTH], RED);
    assert_eq!(
        &pixels[2 * WIDTH + 2..2 * WIDTH + 5],
        &[BLACK, WHITE, BLACK]
    );
    assert_eq!(&pixels[3 * WIDTH + 2..3 * WIDTH + 5], &[WHITE; 3]);
    assert!(pixels.chunks(WIDTH).any(|row| row[8..].contains(&WHITE)));
    println!("Verified framebuffer, Rust font, MCUfont and BMP.");
    Ok(())
}

#[test]
fn renders_board_resources() {
    main().unwrap();
}
