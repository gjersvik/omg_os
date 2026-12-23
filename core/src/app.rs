use async_channel::Receiver;
use futures_lite::future;
use smoltcp::{
    iface::{Config, Interface, SocketSet},
    phy::{Loopback, Medium},
    time::Duration,
    wire::{EthernetAddress, IpAddress, IpCidr},
};

use alloc::{boxed::Box, vec::Vec};

use crate::{
    api::{
        task,
        time::{self, wait},
    },
    println,
};

type NetCallback = Box<dyn FnOnce(&mut SocketSet) + Send>;

pub async fn echo() {
    println!("Echo stared");
    let (sender, receiver) = async_channel::unbounded();

    println!("Starting hardware");
    let hardware = task::spawn(hardware(receiver));

    drop(sender);

    hardware.await;
}

async fn hardware(work: Receiver<NetCallback>) {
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
        let maybe_work = future::or(async { Some(work.recv().await) }, async {
            match delay {
                Some(Duration::ZERO) => None,
                Some(duration) => {
                    wait(duration).await;
                    None
                }
                None => future::pending().await,
            }
        })
        .await;

        iface.poll(time::now(), &mut device, &mut sockets);

        match maybe_work {
            Some(Ok(callback)) => callback(&mut sockets),
            Some(Err(_)) => {
                println!("Stopping interface loop.");
                return;
            }
            None => (),
        };

        while let Ok(callback) = work.try_recv() {
            callback(&mut sockets);
        }

        delay = iface.poll_delay(time::now(), &sockets);
    }
}
