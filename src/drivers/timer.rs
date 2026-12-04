use crate::arch::interrupts;
use crate::print;

const IRQ_TIMER: u8 = 0;

pub fn init() {
    interrupts::register_irq(IRQ_TIMER, on_interrupt);
}

fn on_interrupt() {
    // For now does nothing
}