use core::arch::naked_asm;

use crate::{
    console::Console,
    riscv::{cpu::Cpu, qemu, uart::Uart},
};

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

    let uart = Uart::claim().unwrap();
    let mut console = Console::new(uart);
    console.println("Hello, world!");

    qemu::exit_normally()
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    qemu::exit_failure()
}
