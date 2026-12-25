mod lapic;

use x86_64::VirtAddr;

use crate::{
    arch::interrupts::acpi::{
        Rsdp,
        SdtHeader, //
    },
    println, //
};

pub fn init(phys_mem_offset: VirtAddr, rsdp_addr: u64) {
    //lapic::enable_lapic();

    // Get RSDP
    let virt_rsdp_addr = phys_mem_offset + rsdp_addr;
    let rsdp_ptr = virt_rsdp_addr.as_u64() as *const Rsdp;
    let rsdp = unsafe { core::ptr::read_unaligned(rsdp_ptr) };

    // Use RSDP to get RSDT
    if rsdp.revision != 0 {
        panic!("RSDT not supported, use XSDT instead");
    }
    let virt_rsdt_addr = phys_mem_offset + rsdp.rsdt_address.into();
    let rsdt_ptr = virt_rsdt_addr.as_u64() as *const SdtHeader;
    let sdt_header = unsafe { core::ptr::read_unaligned(rsdt_ptr) };
    

    let signature = sdt_header.signature;
    let length = sdt_header.length;
    println!("{}", core::str::from_utf8(&signature).unwrap());
    println!("{}", length);

    // Use MADT to get IO APIC
}