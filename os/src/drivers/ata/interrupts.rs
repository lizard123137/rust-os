use crate::arch::interrupts;

const VECTOR_ATA_PRIMARY: u8 = 46;
const VECTOR_ATA_SECONDARY: u8 = 47;

pub fn init() {
    interrupts::register_interrupt(VECTOR_ATA_PRIMARY, on_primary_interrupt);
    interrupts::register_interrupt(VECTOR_ATA_SECONDARY, on_secondary_interrupt);
}

fn on_primary_interrupt() {
    // TODO switch to handling status through interrupts
}
fn on_secondary_interrupt() { }