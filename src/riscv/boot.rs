use core::arch::naked_asm;

use crate::riscv::cpu::Cpu;
use crate::riscv::statics::CONSOLE;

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

    CONSOLE.println("Hello, world!");

    CONSOLE.quit()
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    CONSOLE.panic("\r\n KERNEL PANIC.")
}
