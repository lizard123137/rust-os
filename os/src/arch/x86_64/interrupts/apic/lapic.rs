use x86_64::VirtAddr;
use core::{
    arch::global_asm,
    sync::atomic::{
        AtomicU64,
        Ordering, //
    },
};

global_asm!(include_str!("lapic.s"));

unsafe extern "C" {
    fn lapic_check_support() -> u32;
    fn lapic_get_base() -> usize;
    fn lapic_set_base(base: usize);
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
pub enum Registers {
    LapicId                         = 0x20,
    LapicVersion                    = 0x30,
    TaskPriority                    = 0x80,
    ArbitrationPriority             = 0x90,
    ProcessorPriority               = 0xA0,
    Eoi                             = 0xB0,
    RemoteRead                      = 0xC0,
    LogicalDestination              = 0xD0,
    DestinationFormat               = 0xE0,
    SpuriousInterruptVector         = 0xF0,
    // InService shows interrupt vectors currently being serviced
    // Useful for debugging
    InService0                      = 0x100,
    InService1                      = 0x110,
    InService2                      = 0x120,
    InService3                      = 0x130,
    InService4                      = 0x140,
    InService5                      = 0x150,
    InService6                      = 0x160,
    InService7                      = 0x170,
    // TriggerModeRegister (TMR) shows if interrupts are edge or level triggered
    // Useful for debugging
    Tmr0                            = 0x180,
    Tmr1                            = 0x190,
    Tmr2                            = 0x1A0,
    Tmr3                            = 0x1B0,
    Tmr4                            = 0x1C0,
    Tmr5                            = 0x1D0,
    Tmr6                            = 0x1E0,
    Tmr7                            = 0x1F0,
    // InterruptRequestRegister (IRR) shows Interrupts pending to be accepted
    // Useful for debugging
    Irr0                            = 0x200,
    Irr1                            = 0x210,
    Irr2                            = 0x220,
    Irr3                            = 0x230,
    Irr4                            = 0x240,
    Irr5                            = 0x250,
    Irr6                            = 0x260,
    Irr7                            = 0x270,
    ErrorStatus                     = 0x280,
    LvtCmci                         = 0x2F0,
    // InterruptCommandRegister (ICR) - Always write IcrHigh first.
    IcrLow                          = 0x300,
    IcrHigh                         = 0x310,
    LvtTimer                        = 0x320,
    LvtThermalSensor                = 0x330,
    LvtPerformanceMonitorCounters   = 0x340,
    LvtLint0                        = 0x350,
    LvtLint1                        = 0x360,
    LvtError                        = 0x370,
    TimerInitialCount               = 0x380,
    TimerCurrentCount               = 0x390,
    TimerDivideConfig               = 0x3E0,
}

fn is_supported() -> bool {
    unsafe { lapic_check_support() != 0 }
}

static LAPIC_VIRT_BASE: AtomicU64 = AtomicU64::new(0);

pub fn lapic_enable(phys_mem_offset: VirtAddr) -> Result<(), &'static str> {
    if !is_supported() {
        return Err("Local APIC not supported");
    }

    let phys_base = unsafe { lapic_get_base() };
    unsafe {
        lapic_set_base(phys_base);
    }

    let virt_base = phys_mem_offset.as_u64() + phys_base as u64;
    LAPIC_VIRT_BASE.store(virt_base, Ordering::Release);

    // Enable interrupts
    let siv = lapic_read_reg(Registers::SpuriousInterruptVector) | (1 << 8);
    lapic_write_reg(Registers::SpuriousInterruptVector, siv);

    // TODO remove once I/O APIC is implemented
    // Route PIC interrupts using LVT LINT0
    let lint0 = lapic_read_reg(Registers::LvtLint0) & !(1 << 16) | 0x700;
    lapic_write_reg(Registers::LvtLint0, lint0);

    Ok(())
}

pub fn lapic_write_reg(reg: Registers, value: u32) {
    let virt_base = LAPIC_VIRT_BASE.load(Ordering::Acquire);
    if virt_base == 0 {
        panic!("lapic not initialized! call lapic_enable() first.")
    }

    let virt_reg = virt_base + reg as u64;
    let reg_ptr = virt_reg as *mut u32;
    unsafe { core::ptr::write_volatile(reg_ptr, value) }
}

pub fn lapic_read_reg(reg: Registers) -> u32 {
    let virt_base = LAPIC_VIRT_BASE.load(Ordering::Acquire);
    if virt_base == 0 {
        panic!("lapic not initialized! call lapic_enable() first.")
    }
    
    let virt_reg = virt_base + reg as u64;
    let reg_ptr = virt_reg as *mut u32;
    unsafe { core::ptr::read_unaligned(reg_ptr) }
}