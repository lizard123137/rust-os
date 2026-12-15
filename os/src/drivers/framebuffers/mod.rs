use bootloader_api::{
    BootInfo,
    info::{
        FrameBuffer,
        FrameBufferInfo, //
    },
};
use font::{ FbGlyph, FONT_16X16 };

pub mod font;

// TODO research how a real shell keeps track of text
// TODO maybe create a text buffer that can be shifted and redrawn
// TODO temporarily just write text from top to bottom
struct FrameBufferWriter {
    column_position: usize,
    row_position: usize,
    framebuffer: &'static mut [u8],
    info: FrameBufferInfo,
}

const FONT_SIZE: usize = 16;

impl FrameBufferWriter {
    pub fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            match byte {
                0x20..=0x7e | b'\n' => self.write_byte(byte),
                _ => self.write_byte(0xfe),
            }
        }
    }

    fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            byte => {
                if self.column_position * FONT_SIZE >= self.info.width {
                    self.row_position += 1;
                }

                self.write_16x16(&FONT_16X16[(byte - 0x20) as usize]);
            },
        }
    }

    fn new_line(&mut self) {
        // TODO this is a temporary proof of concept solution
        self.column_position = 0;
        self.row_position += 1;
    }

    fn write_16x16(&mut self, glyph: &FbGlyph) {
        for (row, word) in glyph.iter().enumerate() {
            for col in 0..16 {
                let is_set = (word >> (15 - col)) & 1 != 0;

                let px = col + self.column_position * FONT_SIZE;
                let py = row + self.row_position * FONT_SIZE;
                let offset = (py * self.info.stride + px) * self.info.bytes_per_pixel;

                if is_set {
                    self.framebuffer[offset] = 0x00;
                    self.framebuffer[offset + 1] = 0x00;
                    self.framebuffer[offset + 2] = 0xFF;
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

pub fn init(framebuffer: &'static mut FrameBuffer) {
    let info = framebuffer.info();

    let mut test = FrameBufferWriter {
        column_position: 0,
        row_position: 0,
        framebuffer: framebuffer.buffer_mut(),
        info: info,
    };

    test.write_string("Hello world!");
}