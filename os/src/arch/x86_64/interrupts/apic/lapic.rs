use core::arch::global_asm;

global_asm!(include_str!("lapic.s"));

unsafe extern "C" {
    fn lapic_check_support() -> u32;
    // ...
}

pub fn is_supported() -> bool {
    unsafe { lapic_check_support() != 0 }
}