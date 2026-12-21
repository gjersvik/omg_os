use async_channel::{Receiver, Sender};
use async_task::Runnable;

pub struct Executor {
    pub sender: Sender<Runnable>,
    pub receiver: Receiver<Runnable>,
}

impl Executor {
    pub fn new() -> Executor {
        let (sender, receiver) = async_channel::unbounded();

        Executor { sender, receiver }
    }
}
