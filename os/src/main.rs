#![no_std]
#![no_main]

#![feature(custom_test_frameworks)]
#![test_runner(os::testing::runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

use core::panic::PanicInfo;
use os::{println, proc};
use bootloader_api::{
    config::{BootloaderConfig, Mapping},
    entry_point, BootInfo,
};

pub static BOOTLOADER_CONFIG: BootloaderConfig = {
    let mut config = BootloaderConfig::new_default();
    config.mappings.physical_memory = Some(Mapping::Dynamic);
    config
};

entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    println!("Hello World{}", "!");
    if let Some(framebuffer) = boot_info.framebuffer.as_mut() {
        let info = framebuffer.info();
        let buffer = framebuffer.buffer_mut();

        let mut cursor_x = 16;
        let mut cursor_y = 16;
        let char_advance = 16;
        let line_advance = 16;

        for glyph in os::drivers::framebuffers::font::FONT_16X16 {
            // Wrap to next line if the glyph won't fit horizontally
            if cursor_x + 16 > info.width {
                cursor_x = 16;
                cursor_y += line_advance;
            }

            // Stop if we run out of vertical screen space
            if cursor_y + 8 > info.height {
                break;
            }

            for (row, word) in glyph.iter().enumerate() {
                for col in 0..16 {
                    // MSB-left: bit 7 is leftmost pixel, bit 0 is rightmost
                    let is_set = (word >> (15 - col)) & 1 != 0;

                    let px = cursor_x + col;
                    let py = cursor_y + row;
                    let offset = (py * info.stride + px) * info.bytes_per_pixel;

                    if is_set {
                        buffer[offset] = 0x00;     // B
                        buffer[offset + 1] = 0x00; // G
                        buffer[offset + 2] = 0xFF; // R (foreground)
                    } else {
                        buffer[offset] = 0x00;     // B
                        buffer[offset + 1] = 0x00; // G
                        buffer[offset + 2] = 0x00; // R (background)
                    }
                }
            }

            cursor_x += char_advance;
        }

    }

    os::init(boot_info);
    
    #[cfg(test)]
    test_main();

    proc::init();
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    os::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    os::testing::panic_handler(info)
}
