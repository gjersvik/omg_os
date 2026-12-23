#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod api;
pub mod app;
pub mod config;
pub mod kernel;

/// Start of app code.
pub async fn main() {
    app::echo().await;

    println!("Time since boot: {}", api::now())
}
