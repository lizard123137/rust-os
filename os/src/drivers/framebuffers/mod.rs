use core::fmt;
use lazy_static::lazy_static;
use spin::Mutex;
use x86_64::instructions::interrupts;

use bootloader_api::{
    info::{
        FrameBuffer,
        FrameBufferInfo, //
    },
};
use font::{ FbGlyph, FONT_16X16 };

pub mod font;

pub struct FrameBufferWriter {
    column_position: usize,
    row_position: usize,
    framebuffer: &'static mut [u8],
    info: FrameBufferInfo,
}

const FONT_SIZE: usize = 16;

lazy_static! {
    pub static ref WRITER: Mutex<Option<FrameBufferWriter>> = Mutex::new(None);
}

impl FrameBufferWriter {
    pub fn clear(&mut self) {
        self.column_position = 0;
        self.row_position = 0;
        self.framebuffer.fill(0);
    }

    fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            match byte {
                0x20..=0x7e | b'\n' => self.write_byte(byte),
                _ => self.write_byte(b'?'),
            }
        }
    }

    fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            byte => {
                if self.column_position * FONT_SIZE >= self.info.width {
                    self.new_line();
                }

                self.write_16x16(&FONT_16X16[(byte - 0x20) as usize]);
            },
        }
    }

    fn new_line(&mut self) {
        self.column_position = 0;

        let rows = self.info.height / FONT_SIZE;
        if self.row_position + 1 >= rows {
            self.scroll_up();
        } else {
            self.row_position += 1;
        }
    }

    fn scroll_up(&mut self) {
        let shift = FONT_SIZE * self.info.stride * self.info.bytes_per_pixel;
        let len = self.framebuffer.len();

        if shift >= len {
            return;
        }

        self.framebuffer.copy_within(shift..len, 0);
        self.framebuffer[len - shift..len].fill(0);
    }

    fn write_16x16(&mut self, glyph: &FbGlyph) {
        for (row, word) in glyph.iter().enumerate() {
            for col in 0..16 {
                let is_set = (word >> (15 - col)) & 1 != 0;

                let px = col + self.column_position * FONT_SIZE;
                let py = row + self.row_position * FONT_SIZE;
                let offset = (py * self.info.stride + px) * self.info.bytes_per_pixel;

                if is_set {
                    self.framebuffer[offset] = 0x67;
                    self.framebuffer[offset + 1] = 0xFF;
                    self.framebuffer[offset + 2] = 0x67;
                } else {
                    self.framebuffer[offset] = 0x00;
                    self.framebuffer[offset + 1] = 0x00;
                    self.framebuffer[offset + 2] = 0x00;
                }
            }
        }

        self.column_position += 1;
    }
}

impl fmt::Write for FrameBufferWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_string(s);
        Ok(())
    }
}

pub fn init(framebuffer: &'static mut FrameBuffer) {
    let info = framebuffer.info();

    framebuffer.buffer_mut().fill(0);

    *WRITER.lock() = Some(FrameBufferWriter {
        column_position: 0,
        row_position: 0,
        framebuffer: framebuffer.buffer_mut(),
        info,
    });
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;

    interrupts::without_interrupts(|| {
        if let Some(writer) = WRITER.lock().as_mut() {
            writer.write_fmt(args).unwrap();
        }
    })
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::drivers::framebuffers::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

#[test_case]
fn test_println_simple() {
    println!("test_println_simple output");
}

#[test_case]
fn test_println_many() {
    for _ in 0..200 {
        println!("test_println_many output");
    }
}

#[test_case]
fn test_println_output() {
    use core::fmt::Write;

    let s = "Some test string that fits on a single line";
    let mut writer = WRITER.lock();
    let writer = writer.as_mut().expect("framebuffer writer not initialized");

    writer.column_position = 0;
    writer.write_str(s).expect("write_str failed");
    assert_eq!(writer.column_position, s.len());
}
