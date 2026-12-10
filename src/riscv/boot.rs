use core::arch::naked_asm;
use core::fmt::Write;

use crate::riscv::cpu::Cpu;
use crate::riscv::statics::CONSOLE;

/// Setup the global pointer.
macro_rules! set_global_pointer {
    () => {
        concat!(
            ".option push\n",
            ".option norelax\n",
            "la gp, __global_pointer$\n",
            ".option pop\n",
        )
    };
}

macro_rules! setup_stack {
    () => {
        concat!("csrr a0, mhartid\n", "la sp, _stack_top\n",)
    };
}

/// The true start of the kernel.
/// Setup stack pointer
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.entry")]
#[unsafe(naked)]
extern "C" fn _start() -> ! {
    naked_asm!(set_global_pointer!(), setup_stack!(), "tail start")
}

#[unsafe(no_mangle)]
pub extern "C" fn start(from_boot: u64) -> ! {
    let cpu = Cpu::new();
    cpu.disable_pmp();

    CONSOLE.println("Hello, world!");
    let _ = writeln!(&CONSOLE, "Value from boot: {:#X}", from_boot);

    CONSOLE.quit()
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    CONSOLE.panic("\r\n KERNEL PANIC.")
}
