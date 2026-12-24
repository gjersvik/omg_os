use async_task::Runnable;
use omg_os_core::api::{Channel, Metadata};

pub static WORK_CHANNEL: Channel<Runnable<Metadata>, 128> = Channel::new();

fn schedule(runnable: Runnable<Metadata>) {
    WORK_CHANNEL
        .try_send(runnable)
        .expect("Work channel is full. Too many active tasks");
}

pub fn task_metadata() -> Metadata {
    Metadata { schedule: schedule }
}
