#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod config;
pub mod print;
pub mod qemu;

pub use print::set_writer;

/// Start of app code.
pub fn main() {
    println!("Hello world!");
}
