use core::sync::atomic::{
    AtomicU64,
    Ordering,
};
use x86_64::{
    PhysAddr,
    instructions::interrupts,
    structures::paging::{
        Mapper,
        Page,
        PageTableFlags,
        PhysFrame,
        Size4KiB, //
    },
    VirtAddr, //
};

use crate::memory;

static NEXT_MMIO_VIRT: AtomicU64 = AtomicU64::new(0xFFFF_8000_0000_0000);

pub fn map_mmio(phys_addr: u64, size: usize) -> u64 {
    // Round addr down
    let addr_offset = phys_addr % 4096;
    // Round size up
    let unaligned_end = size as u64 + addr_offset;
    let size_offset = (4096 - (unaligned_end % 4096)) % 4096;

    let phys_start = phys_addr - addr_offset;
    let total_size = unaligned_end + size_offset;
    
    let virt_next = NEXT_MMIO_VIRT.fetch_add(total_size, Ordering::Relaxed);
        
    let flags = PageTableFlags::PRESENT |
                PageTableFlags::WRITABLE |
                PageTableFlags::NO_CACHE |
                PageTableFlags::WRITE_THROUGH;

    for offset in (0..total_size).step_by(4096) {
        let frame = PhysFrame::<Size4KiB>::containing_address(
            PhysAddr::new(phys_start + offset)
        );

        let page = Page::containing_address(
            VirtAddr::new(virt_next + offset)
        );

        interrupts::without_interrupts(|| {
            let mut frame_allocator = memory::FRAME_ALLOCATOR
                .r#try()
                .expect("Memory not initialized")
                .lock();

            unsafe {
                memory::MAPPER
                    .r#try()
                    .expect("Memory not initialized")
                    .lock()
                    .map_to(
                        page,
                        frame,
                        flags,
                        &mut *frame_allocator,
                    )
                    .expect("Failed to map MMIO page")
                    .flush();
            }
        });
    }

    virt_next + addr_offset
}