#![no_std]
#![cfg_attr(not(test), no_main)]

mod console;

#[cfg(target_arch = "riscv64")]
mod riscv;

// For the start of the kernel look at [crate::riscv::boot]
