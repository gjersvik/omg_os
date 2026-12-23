use smoltcp::phy::{Loopback, Medium};

use crate::println;

pub async fn echo() {
    println!("Creating loop back device");
    let _device = Loopback::new(Medium::Ethernet);
}
