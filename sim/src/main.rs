use std::{
    fmt::Arguments,
    sync::{LazyLock, OnceLock},
    thread,
    time::Instant,
};

use async_channel::Sender;
use async_task::Runnable;
use omg_os_core::{
    api::{
        self, Vtable, set_instant_source_ns,
        task::{Metadata, set_metadata_factory},
    },
    config::HARTS,
};

fn main() {
    unsafe {
        api::init(Vtable { write_args: writer });
    }
    setup_time();
    setup_tasks();

    let task = omg_os_core::api::spawn(omg_os_core::main());

    futures::executor::block_on(task);
}

fn writer(args: Arguments<'_>) {
    print!("{args}");
}

fn setup_tasks() {
    static WORK: OnceLock<Sender<Runnable<Metadata>>> = OnceLock::new();

    let (sender, receiver) = async_channel::unbounded();
    WORK.set(sender).expect("Can only call setup task once.");

    // Start workers cores minus 1.
    for _ in 1..HARTS {
        let local_receiver = receiver.clone();
        thread::spawn(move || {
            while let Ok(runnable) = local_receiver.recv_blocking() {
                runnable.run();
            }
        });
    }
    drop(receiver);

    fn schedule(runnable: Runnable<Metadata>) {
        WORK.wait().send_blocking(runnable).unwrap();
    }

    fn metadata_factory() -> Metadata {
        Metadata { schedule: schedule }
    }

    set_metadata_factory(metadata_factory);
}

fn setup_time() {
    static BOOT_TIME: LazyLock<Instant> = LazyLock::new(|| Instant::now());
    // Make sure that the zero time is close to boot.
    LazyLock::force(&BOOT_TIME);

    fn instant() -> i64 {
        BOOT_TIME.elapsed().as_nanos() as i64
    }

    set_instant_source_ns(instant);
}
