use std::{fmt::Arguments, sync::LazyLock, thread, time::Instant};

use async_task::Runnable;
use futures::executor;
use omg_os_core::{
    api::{self, Channel, Vtable, task::Metadata},
    config::HARTS,
};

fn main() {
    unsafe {
        api::init(Vtable {
            write_args: writer,
            since_boot_ns: instant,
            task_metadata: metadata_factory,
        });
    }
    setup_time();
    setup_tasks();

    let task = omg_os_core::api::spawn(omg_os_core::main());

    futures::executor::block_on(task);
}

fn writer(args: Arguments<'_>) {
    print!("{args}");
}

static WORK_CHANNEL: Channel<Runnable<Metadata>, 128> = Channel::new();

fn setup_tasks() {
    // Start workers cores minus 1.
    for _ in 1..HARTS {
        thread::spawn(|| {
            executor::block_on(async {
                loop {
                    WORK_CHANNEL.receive().await.run();
                }
            });
        });
    }
}

fn schedule(runnable: Runnable<Metadata>) {
    WORK_CHANNEL
        .try_send(runnable)
        .expect("Work channel is full. Too many active tasks");
}

fn metadata_factory() -> Metadata {
    Metadata { schedule: schedule }
}

static BOOT_TIME: LazyLock<Instant> = LazyLock::new(|| Instant::now());

fn instant() -> i64 {
    BOOT_TIME.elapsed().as_nanos() as i64
}

fn setup_time() {
    // Make sure that the zero time is close to boot.
    LazyLock::force(&BOOT_TIME);
}
