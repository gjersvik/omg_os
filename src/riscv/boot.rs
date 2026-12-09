use core::arch::naked_asm;

use crate::riscv::qemu::RiscvQemu;
use crate::{qemu::Qemu, riscv::cpu::Cpu};

/// The true start of the kernel.
/// Setup stack pointer
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.entry")]
#[unsafe(naked)]
extern "C" fn _start() -> ! {
    naked_asm!(
        ".option push",
        ".option norelax",
        "la gp, __global_pointer$",
        ".option pop",
        "la sp, _stack_top",
        "tail start"
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn start() -> ! {
    let cpu = Cpu::new();
    cpu.disable_pmp();

    let console = Qemu::new(RiscvQemu);
    console.println("Hello, world!");

    console.quit()
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    Qemu::new(RiscvQemu).panic("\r\n KERNEL PANIC.")
}
