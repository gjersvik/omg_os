use async_task::{Builder, Runnable, Task};

use spin::Once;

pub static METADATA_FACTORY: Once<fn() -> Metadata> = Once::new();

pub fn set_metadata_factory(factory: fn() -> Metadata) {
    METADATA_FACTORY.call_once(|| factory);
}

pub struct Metadata {
    pub schedule: fn(Runnable<Metadata>),
}

pub fn spawn<F>(future: F) -> Task<F::Output, Metadata>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let builder = Builder::new();
    let factory = METADATA_FACTORY.wait();
    let metadata = factory();
    let schedule = metadata.schedule;
    let builder = builder.metadata(factory());

    let (runnable, task) = builder.spawn(move |_| future, schedule);
    runnable.schedule();

    task
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    static TEST_WRITER: Mutex<Option<Runnable<Metadata>>> = Mutex::new(None);

    fn schedule(runnable: Runnable<Metadata>) {
        *TEST_WRITER.lock().unwrap() = Some(runnable)
    }

    fn metadata_factory() -> Metadata {
        Metadata { schedule: schedule }
    }

    static INIT: Once = Once::new();

    fn setup() {
        INIT.call_once(|| {
            set_metadata_factory(metadata_factory);
        });
        *TEST_WRITER.lock().unwrap() = None
    }

    #[test]
    fn test_metadata_get_runner() {
        setup();

        let _ = spawn(async {});

        assert!(TEST_WRITER.lock().unwrap().is_some())
    }
}
