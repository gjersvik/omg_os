use core::arch::naked_asm;

#[unsafe(naked)]
pub extern "C" fn _trap() {
    naked_asm!(".align 2")
}
