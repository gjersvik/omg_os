#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod config;
pub mod print;
pub mod qemu;

/// Start of app code.
pub fn main() {
    println!("Hello world!");
}

pub fn halt() -> ! {
    unimplemented!()
}

pub fn kernel_panic(_message: &str) -> ! {
    unimplemented!()
}
