use core::{arch::asm, marker::PhantomData};

pub struct Machine;
//pub struct Supervisor;
//pub struct User;

pub struct Cpu<Mode> {
    _mode: PhantomData<Mode>,
}

impl Cpu<Machine> {
    pub const fn new() -> Cpu<Machine> {
        Cpu { _mode: PhantomData }
    }

    /// Disable the Physical Memory Protection
    /// So that Supervisor don't mediately traps.
    pub fn disable_pmp(&self) {
        // This marks a region over all possible physical memory
        let addr: u64 = 0x3FFFFFFFFFFFFF;
        // This sets the region to R W and E. And uses the right addressing mode.
        let flags: u8 = 0x1F;

        // I might be calling the pmpcfg0 wrong and clobbering the pmpcfg1 and so forth.
        // As the first rule always hist it should not be an issue.
        unsafe {
            asm!("csrw pmpaddr0, {0}", "csrw pmpcfg0, {1}", in(reg) addr, in(reg) flags, options(nostack))
        }
    }
}
