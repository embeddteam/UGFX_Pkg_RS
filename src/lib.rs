//! Rust display access to uGFX 2.9. Select the board with `UGFX_BOARD_DIR`.
#![no_std]

pub mod pages;
pub mod widgets;

use core::{
    ffi::{c_char, c_int, CStr},
    marker::PhantomData,
};

/// RGB888, independent of the pixel format selected by the board.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    fn packed(self) -> u32 {
        u32::from_be_bytes([0, self.0, self.1, self.2])
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    DriverInit,
    Disabled,
    FontUnavailable,
    OutOfMemory,
    InvalidFont,
    InvalidBitmap,
    ImageTooLarge,
    /// Original GDISP_IMAGE_ERR_* code.
    Image(u16),
}

fn status(code: c_int) -> Result<(), Error> {
    match code {
        0 => Ok(()),
        -1 => Err(Error::Disabled),
        -2 => Err(Error::FontUnavailable),
        -3 => Err(Error::OutOfMemory),
        e => Err(Error::Image(e as u16)),
    }
}

/// A Rust implementation of a single GDISP display. Callbacks may run on an
/// OS worker thread if enabled in gfxconf.h. Never reenter uGFX from a callback.
#[cfg(feature = "rust-driver")]
pub trait DisplayDriver: Sync + 'static {
    /// Prepare the hardware and return its positive width and height.
    fn init(&self) -> Result<(i16, i16), Error>;
    fn draw_pixel(&self, x: i16, y: i16, color: Rgb);
    /// Transfer pending changes to the panel. Immediate-mode drivers may omit this.
    fn flush(&self) {}
}

extern "C" {
    fn ugfx_rs_init() -> c_int;
    fn ugfx_rs_width() -> i16;
    fn ugfx_rs_height() -> i16;
    fn ugfx_rs_clear(color: u32);
    fn ugfx_rs_pixel(x: i16, y: i16, color: u32);
    fn ugfx_rs_fill(x: i16, y: i16, w: i16, h: i16, color: u32);
    fn ugfx_rs_flush();
    fn ugfx_rs_text(x: i16, y: i16, font: *const c_char, text: *const c_char, color: u32) -> c_int;
    fn ugfx_rs_register_font(
        name: *const c_char,
        w: u8,
        h: u8,
        first: u16,
        data: *const u8,
        count: u32,
    ) -> c_int;
    fn ugfx_rs_image(data: *const u8, len: i32, x: i16, y: i16) -> c_int;
    fn ugfx_rs_image_file(name: *const c_char, x: i16, y: i16) -> c_int;
}

/// Exclusive access to the process-wide default display.
pub struct Display(PhantomData<*mut ()>);

impl Display {
    /// Install a Rust driver before starting uGFX.
    ///
    /// # Safety
    /// Call once, after board/OS prerequisites are ready, with exclusive access
    /// to uGFX. Keep external native callers from changing or destroying its
    /// global display or font registry while this handle is in use.
    #[cfg(feature = "rust-driver")]
    pub unsafe fn init<D: DisplayDriver>(driver: &'static D) -> Result<Self, Error> {
        use core::ffi::c_void;
        extern "C" {
            fn ugfx_rs_set_driver(
                ctx: *const c_void,
                w: i16,
                h: i16,
                pixel: extern "C" fn(*const c_void, i16, i16, u32),
                flush: extern "C" fn(*const c_void),
            );
        }
        extern "C" fn pixel<D: DisplayDriver>(ctx: *const c_void, x: i16, y: i16, color: u32) {
            let [_, r, g, b] = color.to_be_bytes();
            unsafe { &*ctx.cast::<D>() }.draw_pixel(x, y, Rgb(r, g, b));
        }
        extern "C" fn flush<D: DisplayDriver>(ctx: *const c_void) {
            unsafe { &*ctx.cast::<D>() }.flush();
        }
        let (w, h) = driver.init()?;
        if w <= 0 || h <= 0 {
            return Err(Error::DriverInit);
        }
        unsafe { ugfx_rs_set_driver((driver as *const D).cast(), w, h, pixel::<D>, flush::<D>) };
        Self::start()
    }

    /// Start uGFX with the native GDISP driver selected by the board.
    ///
    /// # Safety
    /// Call once after preparing the native driver and OS. Maintain exclusive
    /// access to the uGFX display and font registry for the handle's lifetime.
    #[cfg(not(feature = "rust-driver"))]
    pub unsafe fn init_native() -> Result<Self, Error> {
        Self::start()
    }

    fn start() -> Result<Self, Error> {
        if unsafe { ugfx_rs_init() } == 0 {
            Err(Error::DriverInit)
        } else {
            Ok(Self(PhantomData))
        }
    }

    pub fn size(&self) -> (i16, i16) {
        unsafe { (ugfx_rs_width(), ugfx_rs_height()) }
    }
    pub fn clear(&mut self, color: Rgb) {
        unsafe { ugfx_rs_clear(color.packed()) }
    }
    pub fn draw_pixel(&mut self, x: i16, y: i16, color: Rgb) {
        unsafe { ugfx_rs_pixel(x, y, color.packed()) }
    }
    pub fn fill_rect(&mut self, x: i16, y: i16, w: i16, h: i16, color: Rgb) {
        if w > 0 && h > 0 {
            unsafe { ugfx_rs_fill(x, y, w, h, color.packed()) }
        }
    }
    pub fn flush(&mut self) {
        unsafe { ugfx_rs_flush() }
    }

    /// Add a fixed-width Rust bitmap font to uGFX's global font registry.
    /// Glyphs start at `first` and follow consecutive UTF-16 code units. Rows
    /// are byte-aligned, MSB first. Missing characters use the first glyph.
    /// Register each font once at startup. uGFX retains it for the application lifetime.
    pub fn register_font(
        &mut self,
        name: &'static CStr,
        w: u8,
        h: u8,
        first: u16,
        glyphs: &'static [u8],
    ) -> Result<(), Error> {
        let glyph_size = usize::from(w).div_ceil(8) * usize::from(h);
        if glyph_size == 0 || glyphs.is_empty() || glyphs.len() % glyph_size != 0 || name.is_empty()
        {
            return Err(Error::InvalidFont);
        }
        let count = glyphs.len() / glyph_size;
        if count > 65536 - usize::from(first) {
            return Err(Error::InvalidFont);
        }
        status(unsafe {
            ugfx_rs_register_font(name.as_ptr(), w, h, first, glyphs.as_ptr(), count as u32)
        })
    }

    /// Draw with a registered name or uGFX wildcard. uGFX falls back to its
    /// default font when the name does not match.
    pub fn draw_text(
        &mut self,
        x: i16,
        y: i16,
        font: &CStr,
        text: &CStr,
        color: Rgb,
    ) -> Result<(), Error> {
        status(unsafe { ugfx_rs_text(x, y, font.as_ptr(), text.as_ptr(), color.packed()) })
    }

    /// Draw a row-major RGB raster. Works even when image decoders are disabled.
    pub fn draw_bitmap(
        &mut self,
        x: i16,
        y: i16,
        w: u16,
        h: u16,
        pixels: &[Rgb],
    ) -> Result<(), Error> {
        if usize::from(w).checked_mul(usize::from(h)) != Some(pixels.len()) {
            return Err(Error::InvalidBitmap);
        }
        let (screen_w, screen_h) = self.size();
        let (x, y) = (i32::from(x), i32::from(y));
        for dy in y.max(0)..(y + i32::from(h)).min(i32::from(screen_h)) {
            let row = (dy - y) as usize * usize::from(w);
            for dx in x.max(0)..(x + i32::from(w)).min(i32::from(screen_w)) {
                self.draw_pixel(dx as i16, dy as i16, pixels[row + (dx - x) as usize]);
            }
        }
        Ok(())
    }

    /// Decode and draw an embedded image synchronously (e.g. `include_bytes!`).
    pub fn draw_image(&mut self, x: i16, y: i16, bytes: &[u8]) -> Result<(), Error> {
        let len = i32::try_from(bytes.len()).map_err(|_| Error::ImageTooLarge)?;
        status(unsafe { ugfx_rs_image(bytes.as_ptr(), len, x, y) })
    }

    /// Draw an image by its GFILE name, including files from ROMFS.
    pub fn draw_image_file(&mut self, x: i16, y: i16, name: &CStr) -> Result<(), Error> {
        status(unsafe { ugfx_rs_image_file(name.as_ptr(), x, y) })
    }
}
