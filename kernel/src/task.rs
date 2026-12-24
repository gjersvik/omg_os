use async_task::Runnable;
use embassy_sync::channel::Channel;
use omg_os_core::api::{Metadata, RawSpinlock};

pub static WORK_CHANNEL: Channel<RawSpinlock, Runnable<Metadata>, 128> = Channel::new();

fn schedule(runnable: Runnable<Metadata>) {
    WORK_CHANNEL
        .try_send(runnable)
        .expect("Work channel is full. Too many active tasks");
}

pub fn task_metadata() -> Metadata {
    Metadata { schedule: schedule }
}
