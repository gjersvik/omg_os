use core::hint;

use async_channel::{Receiver, Sender, TryRecvError};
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

    /// Start a worker on this tread/core.
    pub fn work(&self) {
        loop {
            match self.receiver.try_recv() {
                Ok(run) => {
                    run.run();
                }
                Err(TryRecvError::Empty) => {
                    hint::spin_loop();
                }
                Err(TryRecvError::Closed) => {
                    return;
                }
            }
        }
    }
}
