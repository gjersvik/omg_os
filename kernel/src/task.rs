use async_channel::{Receiver, Sender};
use async_task::Runnable;
use omg_os_core::api::{Metadata, set_metadata_factory};
use spin::Once;

pub static WORK_CHANNEL: Once<Receiver<Runnable<Metadata>>> = Once::new();

pub fn setup_tasks() {
    static POST_WORK: Once<Sender<Runnable<Metadata>>> = Once::new();

    let (sender, receiver) = async_channel::unbounded();
    POST_WORK.call_once(move || sender);
    WORK_CHANNEL.call_once(move || receiver);

    fn schedule(runnable: Runnable<Metadata>) {
        POST_WORK
            .wait()
            .try_send(runnable)
            .expect("Receiver is static and chanel unbounded. Should not fail.");
    }

    fn metadata_factory() -> Metadata {
        Metadata { schedule: schedule }
    }

    set_metadata_factory(metadata_factory);
}
