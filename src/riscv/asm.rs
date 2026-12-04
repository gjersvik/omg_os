use core::arch::asm;

/// Course grain Physical Memory Protection config.
///
/// This is not meant to configure PMP. Is more to set some hardcoded values. So we can get to S mode.
///
/// This is M mode only.
pub unsafe fn set_pmp(region: u64, flags: u8) {
    unsafe {
        asm!("csrw pmpaddr0, {0}", "csrw pmpcfg0, {1}", in(reg) region, in(reg) flags, options(nostack))
    }
}
