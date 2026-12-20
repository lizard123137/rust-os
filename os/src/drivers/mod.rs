pub mod ata;
pub mod framebuffers;
pub mod keyboard;
pub mod serial;
pub mod timer;

pub fn init() {
    timer::init();
    keyboard::init();
    ata::init();
}