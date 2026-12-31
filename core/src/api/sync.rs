use core::hint::spin_loop;
use core::sync::atomic::{AtomicBool, Ordering};
use embassy_sync::blocking_mutex::raw::{ConstInit, ScopedRawMutex};
use embassy_sync::{channel, mutex, rwlock, signal};
use lock_api::GuardSend;

pub struct RawSpinlock {
    locked: AtomicBool,
}

impl RawSpinlock {
    pub const fn new() -> Self {
        Self {
            locked: AtomicBool::new(false),
        }
    }

    pub fn lock(&self) {
        while self.try_lock() == false {
            spin_loop();
        }
    }

    pub fn try_lock(&self) -> bool {
        self.locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
    }

    pub fn unlock(&self) {
        self.locked
            .compare_exchange(true, false, Ordering::Acquire, Ordering::Relaxed)
            .expect("Tried to unlock a already unlocked lock? Double locking is not supported.");
    }

    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::SeqCst)
    }
}

impl ConstInit for RawSpinlock {
    const INIT: Self = Self::new();
}

unsafe impl ScopedRawMutex for RawSpinlock {
    fn try_with_lock<R>(&self, f: impl FnOnce() -> R) -> Option<R> {
        if self.try_lock() {
            let result = f();
            self.unlock();
            Some(result)
        } else {
            None
        }
    }

    fn with_lock<R>(&self, f: impl FnOnce() -> R) -> R {
        self.lock();
        let result = f();
        self.unlock();
        result
    }

    fn is_locked(&self) -> bool {
        self.is_locked()
    }
}

unsafe impl lock_api::RawMutex for RawSpinlock {
    const INIT: Self = RawSpinlock::new();

    type GuardMarker = GuardSend;

    fn lock(&self) {
        self.lock();
    }

    fn try_lock(&self) -> bool {
        self.try_lock()
    }

    unsafe fn unlock(&self) {
        self.unlock();
    }

    fn is_locked(&self) -> bool {
        self.is_locked()
    }
}

pub type Mutex<T> = mutex::Mutex<RawSpinlock, T>;
pub type RwLock<T> = rwlock::RwLock<RawSpinlock, T>;

pub type Channel<T, const N: usize> = channel::Channel<RawSpinlock, T, N>;
pub type Signal<T> = signal::Signal<RawSpinlock, T>;
