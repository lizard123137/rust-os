pub mod gdt;
pub mod interrupts;
pub mod qemu;

use x86_64::VirtAddr;

pub fn init_early() {
    gdt::init();
    interrupts::init_early();
    x86_64::instructions::interrupts::enable();
}

pub fn init_late(phys_mem_offset: VirtAddr, rsdp_addr: u64) {
    interrupts::init_late(phys_mem_offset, rsdp_addr);
}

pub fn hlt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}