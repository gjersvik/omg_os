use async_task::{Builder, Runnable};

use crate::api::vtable::task_metadata;

pub type Task<T> = async_task::Task<T, Metadata>;

#[derive(Debug)]
pub struct Metadata {
    pub schedule: fn(Runnable<Metadata>),
}

pub fn spawn<F>(future: F) -> Task<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let builder = Builder::new();
    let metadata = task_metadata();
    let schedule = metadata.schedule;
    let builder = builder.metadata(metadata);

    let (runnable, task) = builder.spawn(move |_| future, schedule);
    runnable.schedule();

    task
}
