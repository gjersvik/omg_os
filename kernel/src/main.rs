#![no_std]
#![no_main]
extern crate alloc;

mod qemu;
mod statics;
mod task;
mod time;
mod trap;

use core::alloc::Layout;
use core::arch::naked_asm;
use core::fmt::Arguments;
use core::hint::spin_loop;
use core::sync::atomic::{AtomicBool, Ordering};

use async_channel::TryRecvError;
use omg_os_core::api::Vtable;
use omg_os_core::{api, main, println};
use talc::TalcLock;
use talc::base::Talc;
use talc::base::binning::Binning;
use talc::source::Source;

use crate::statics::QEMU;
use crate::task::WORK_CHANNEL;
use crate::trap::_trap;
use omg_os_core::config::{HARTS, STACK_SIZE};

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
        )
    };
}

/// Setup the trap pointer
/// Need to supply trap_handler symbol
macro_rules! setup_trap {
    () => {
        concat!(
            "la t0, {trap_handler}\n", // Get trap handler
            "csrw mtvec, t0\n"         // Sets the trap as catch all.
        )
    };
}

/// The true start of the kernel.
/// Setup stack pointer
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.entry")]
#[unsafe(naked)]
extern "C" fn _start() -> ! {
    naked_asm!(
        set_global_pointer!(),
        setup_stack!(),
        setup_trap!(),
        "tail {start}",
        stack_size = const STACK_SIZE,
        start = sym start,
        trap_handler = sym _trap
    )
}

unsafe extern "C" {
    static mut _kernel_end: u8;
}

pub fn start(hart_id: usize) -> ! {
    if hart_id == 0 {
        hardware_start()
    } else {
        worker_start(hart_id)
    }
}

fn hardware_start() -> ! {
    unsafe {
        api::init(Vtable { write_args: writer });
    }
    WORKER_SAFE.store(true, Ordering::SeqCst);
    println!("API initialized");

    api::set_instant_source_ns(time::now_nanos);
    println!("Timing enabled");

    task::setup_tasks();
    println!("Spawning enabled");

    let task = api::spawn(main());

    while task.is_finished() == false {
        spin_loop();
    }

    QEMU.quit()
}

static WORKER_SAFE: AtomicBool = AtomicBool::new(false);

fn worker_start(hart_id: usize) -> ! {
    while !WORKER_SAFE.load(Ordering::SeqCst) {
        spin_loop();
    }

    println!("Hart({}): Starting worker.", hart_id);

    loop {
        match WORK_CHANNEL.wait().try_recv() {
            Ok(run) => {
                run.run();
            }
            Err(TryRecvError::Empty) => {
                spin_loop();
            }
            Err(TryRecvError::Closed) => {
                println!("Hart({}): Executor stooped???", hart_id);
                loop {
                    spin_loop();
                }
            }
        }
    }
}

fn writer(args: Arguments<'_>) {
    QEMU.print_args(args);
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    let location = if let Some(location) = info.location() {
        format_args!("in file '{}' at line {}", location.file(), location.line(),)
    } else {
        format_args!("")
    };

    QEMU.panic(format_args!(
        "\n\
        RUST PANIC!\n\
        panicked: {} {}\n",
        info.message(),
        location
    ))
}

#[derive(Debug)]
struct KernelSource;
static HEAP_INIT: AtomicBool = AtomicBool::new(false);

unsafe impl Source for KernelSource {
    fn acquire<B: Binning>(talc: &mut Talc<Self, B>, _layout: Layout) -> Result<(), ()> {
        if HEAP_INIT.swap(true, Ordering::SeqCst) {
            return Err(());
        }

        let kernel_end = &raw const _kernel_end as *const u8 as usize;
        let heap_start = kernel_end + STACK_SIZE * (HARTS + 1);
        unsafe { talc.claim(heap_start as *mut u8, 2 * 1024 * 1024) };
        Ok(())
    }
}

#[global_allocator]
static TALC: TalcLock<spin::Mutex<()>, KernelSource> = TalcLock::new(KernelSource);
