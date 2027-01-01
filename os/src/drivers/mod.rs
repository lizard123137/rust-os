pub mod ata;
pub mod framebuffers;
pub mod keyboard;
pub mod serial;
pub mod timer;

pub fn init() {
    // TODO rewrite timer to work with APIC implementation
    // timer::init();
    keyboard::init();
    ata::init();
}