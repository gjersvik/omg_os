//! This module is for all the code that can only run in the RISC V kernel.
//! And can't be unit tested.

mod boot;
mod cpu;
mod qemu;
mod statics;
mod uart;
