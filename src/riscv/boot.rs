use core::arch::naked_asm;

use crate::config::STACK_SIZE;
use crate::println;
use crate::riscv::statics::QEMU;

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
            "csrr a0, mhartid\n",    // Get hart id.
            "addi   t0, a0, 1\n",    // Add one to it because we want the end.
            "li t1, {stack_size}\n", // Add configured stack size to t1.
            "mul t0, t0, t1\n",      // Stack size with hart id + 1 to get relative address of stack
            "la t1, _kernel_end\n",  // Get _kernel_end from linker as base.
            "add sp, t1, t0\n",      // Add set stack pointer to the absolute address.
            "mv a1, sp\n",           // Give the value to rust so it can be printed.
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
pub extern "C" fn start(hart_id: usize, stack_address: usize) -> ! {
    println!("Hart({}): Hello, world!", hart_id);

    let end = &raw const _kernel_end as *const u8 as usize;
    let calculated = end + STACK_SIZE * (hart_id + 1);
    println!(
        "Hart({}): Stack address {:#X} it should be {:#X} ",
        hart_id, stack_address, calculated
    );

    // Only the first core quits. Rest wait.
    if hart_id == 0 { QEMU.quit() } else { loop {} }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    QEMU.panic("\r\n KERNEL PANIC.")
}
