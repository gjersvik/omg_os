use embassy_sync::lazy_lock::LazyLock;

pub static LOOPBACK: LazyLock<Network> = LazyLock::new(|| Network::loopback());

pub struct Network {}

impl Network {
    pub fn loopback() -> Self {
        Network {}
    }
}
