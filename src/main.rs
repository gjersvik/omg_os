#![no_std]
#![no_main]

#[cfg(target_arch = "riscv64")]
mod riscv;

// For the start of the kernel look at [crate::riscv::boot]
