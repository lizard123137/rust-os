mod lapic;

use x86_64::VirtAddr;

use crate::{
    arch::interrupts::acpi::{Rsdp, Madt},
    println, //
};

pub fn init(phys_mem_offset: VirtAddr, rsdp_addr: u64) {
    //lapic::enable_lapic();

    // Use RSDP to get MADT
    let virt_rsdp_addr = phys_mem_offset + rsdp_addr;
    let rsdp_ptr = virt_rsdp_addr.as_u64() as *const Rsdp;
    let rsdp = unsafe { core::ptr::read_unaligned(rsdp_ptr) };
    
    let signature = rsdp.signature;
    println!("{}", core::str::from_utf8(&signature).unwrap());
    println!("{}", rsdp.revision);

    // Use MADT to get IO APIC
}