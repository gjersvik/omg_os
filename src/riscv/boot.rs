use core::arch::naked_asm;
use core::fmt::Write;

use crate::config::STACK_SIZE;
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

/// Setup the per hart stack
/// Need to supply stack_size
macro_rules! setup_stack {
    () => {
        concat!(
            "csrr t0, mhartid\n",    // Get hart id.
            "addi   t0, t0, 1\n",    // Add one to it because we want the end.
            "li t1, {stack_size}\n", // Add configured stack size to t1.
            "mul t0, t0, t1\n",      // Stack size with hart id + 1 to get relative address of stack
            "la t1, _kernel_end\n",  // Get _kernel_end from linker as base.
            "add sp, t1, t0\n",      // Add set stack pointer to the absolute address.
            "mv a0, sp\n",           // Give the value to rust so it can be printed.
        )
    };
}

/// The true start of the kernel.
/// Setup stack pointer
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.entry")]
#[unsafe(naked)]
extern "C" fn _start() -> ! {
    naked_asm!(set_global_pointer!(), setup_stack!(), "tail start", stack_size = const STACK_SIZE)
}

unsafe extern "C" {
    static mut _kernel_end: u8;
}

#[unsafe(no_mangle)]
pub extern "C" fn start(from_boot: u64) -> ! {
    let cpu = Cpu::new();
    cpu.disable_pmp();

    CONSOLE.println("Hello, world!");
    let _ = writeln!(&CONSOLE, "Value from boot: {:#X}", from_boot);

    let end = &raw const _kernel_end as *const u8 as usize;
    let calculated = 0x80000000 + end + STACK_SIZE;
    let _ = writeln!(
        &CONSOLE,
        "What i believe the value should be: {:#X}",
        calculated
    );

    CONSOLE.quit()
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    CONSOLE.panic("\r\n KERNEL PANIC.")
}
