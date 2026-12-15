use core::arch::{asm, naked_asm};
use core::fmt::Write;

use crate::riscv::statics::QEMU;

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

    let mut will = QEMU.panic();
    let _ = write!(will, "\n KERNEL PANIC\n");
    let _ = writeln!(will, "Unhandled cpu trap.");
    let _ = writeln!(
        will,
        "Hart: {hart_id:#X}, Cause: {mcause:#X}, Value: {mtval:#X}"
    );

    will.die()
}
