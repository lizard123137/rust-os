pub mod ata;
pub mod framebuffers;
pub mod keyboard;
pub mod serial;
pub mod timer;
pub mod vga_buffer;

pub fn init() {
    timer::init();
    keyboard::init();
    ata::init();
}