use core::arch::{asm, naked_asm};

use crate::statics::QEMU;

#[unsafe(naked)]
pub extern "C" fn _trap() {
    naked_asm!(".align 2",
    "tail {panic}",
    panic = sym trap_panic
        )
}

fn trap_panic() -> ! {
    let hart_id: usize;
    unsafe { asm!("csrr {}, mhartid", out(reg) hart_id) };
    let mcause: usize;
    unsafe { asm!("csrr {}, mcause", out(reg) mcause) };
    let mtval: usize;
    unsafe { asm!("csrr {}, mtval", out(reg) mtval) };

    QEMU.panic(format_args!(
        "\n\
        KERNEL PANIC\n\
        Unhandled cpu trap.\n\
        Hart: {hart_id:#X}, Cause: {mcause:#X}, Value: {mtval:#X}\n"
    ))
}
