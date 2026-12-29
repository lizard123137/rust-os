use crate::arch::interrupts;

const VECTOR_TIMER: u8 = 48;

pub fn init() {
    interrupts::register_interrupt(VECTOR_TIMER, on_interrupt);
}

fn on_interrupt() {
    // For now does nothing
}