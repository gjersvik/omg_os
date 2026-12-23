#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod api;
pub mod config;
pub mod kernel;

use alloc::vec;

/// Start of app code.
pub async fn main() {
    println!("Hello world!");

    let vec = vec![1, 2, 3];

    println!("Heap works: {vec:?}");

    println!("Time since boot: {}", api::now())
}
