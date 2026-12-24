use futures_lite::future;
use smoltcp::{
    iface::{Config, Interface, SocketSet},
    phy::{Loopback, Medium},
    time::Duration,
    wire::{EthernetAddress, IpAddress, IpCidr},
};

use alloc::{boxed::Box, sync::Arc, vec::Vec};

use crate::{
    api::{
        Channel, Signal, task,
        time::{self, wait},
    },
    println,
};

type NetCallback = Box<dyn FnOnce(&mut SocketSet) + Send>;

type NetChannel = Arc<Channel<NetCallback, 16>>;

pub async fn echo() {
    println!("Echo stared");
    let channel: NetChannel = Arc::new(Channel::new());

    println!("Starting hardware");
    task::spawn(hardware(channel.clone())).detach();

    let oneshot = Arc::new(Signal::new());

    let inner_oneshot = oneshot.clone();
    channel
        .send(Box::new(move |_| {
            inner_oneshot.signal(());
        }))
        .await;

    oneshot.wait().await;
}

async fn hardware(channel: NetChannel) {
    println!("Creating loop back device");
    let mut device = Loopback::new(Medium::Ethernet);

    println!("Creating interface");
    let config = Config::new(EthernetAddress([0x02, 0x00, 0x00, 0x00, 0x00, 0x01]).into());
    let mut iface = Interface::new(config, &mut device, time::now());
    iface.update_ip_addrs(|ip_addrs| {
        ip_addrs
            .push(IpCidr::new(IpAddress::v4(127, 0, 0, 1), 8))
            .unwrap();
    });

    let mut sockets = SocketSet::new(Vec::new());

    let mut delay = None;
    println!("Starting loop");
    loop {
        future::or(channel.ready_to_receive(), async {
            match delay {
                Some(Duration::ZERO) => (),
                Some(duration) => {
                    wait(duration).await;
                }
                None => future::pending().await,
            }
        })
        .await;

        iface.poll(time::now(), &mut device, &mut sockets);

        while let Ok(callback) = channel.try_receive() {
            callback(&mut sockets);
        }

        delay = iface.poll_delay(time::now(), &sockets);
    }
}
