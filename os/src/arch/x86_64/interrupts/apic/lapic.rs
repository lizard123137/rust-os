use core::arch::global_asm;

global_asm!(include_str!("lapic.s"));

unsafe extern "C" {
    fn lapic_check_support() -> u32;
    fn lapic_get_base() -> usize;
    fn lapic_set_base(base: usize);
}

fn is_supported() -> bool {
    unsafe { lapic_check_support() != 0 }
}

pub fn enable_lapic() -> Result<(), &'static str> {
    if !is_supported() {
        return Err("Local APIC not supported");
    }

    unsafe {
        let base = lapic_get_base();
        lapic_set_base(base);
    }

    Ok(())
}