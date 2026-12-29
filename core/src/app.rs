use core::{
    pin::Pin,
    task::{Context, Poll},
};

use futures_lite::FutureExt;
use smoltcp::{
    iface::{Config, Interface, SocketHandle, SocketSet},
    phy::{Loopback, Medium},
    socket::tcp::{self, Socket},
    storage::RingBuffer,
    time::Duration,
    wire::{EthernetAddress, IpAddress, IpCidr},
};

use alloc::{string::String, sync::Arc, vec::Vec};

use crate::{
    api::{
        sync::Mutex,
        task,
        time::{self, wait},
    },
    println,
};

type SharedSockets = Arc<Mutex<SocketSet<'static>>>;

pub async fn echo() {
    println!("Echo stared");
    let sockets: SharedSockets = Arc::new(Mutex::new(SocketSet::new(Vec::new())));

    println!("Starting hardware and server");
    task::spawn(hardware(sockets.clone())).detach();
    task::spawn(echo_server(sockets.clone())).detach();

    println!("Sending message");
    let reply = task::spawn(echo_client(sockets.clone(), "This is a test message")).await;
    println!("Reply: {}", reply);
}

async fn hardware(shared_sockets: SharedSockets) {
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

    println!("Starting loop");
    loop {
        let delay = {
            let mut sockets = shared_sockets.lock().await;
            iface.poll(time::now(), &mut device, &mut sockets);
            iface.poll_delay(time::now(), &sockets)
        };

        match delay {
            Some(Duration::ZERO) => (),
            Some(duration) => {
                wait(duration).await;
            }
            None => wait(Duration::from_millis(1)).await,
        }
    }
}

pub async fn echo_server(sockets: SharedSockets) {
    let mut socket = Socket::new(RingBuffer::new(Vec::new()), RingBuffer::new(Vec::new()));
    socket.listen(1234).unwrap();

    let handle = sockets.lock().await.add(socket);

    // Read message
    wait_recv(handle, &sockets).await;
    let message = {
        let mut sockets = sockets.lock().await;
        let socket = sockets.get_mut::<tcp::Socket>(handle);
        socket.recv(|b| (b.len(), b.to_vec())).unwrap()
    };

    // Write message
    wait_send(handle, &sockets).await;
    let mut sockets = sockets.lock().await;
    let socket = sockets.get_mut::<tcp::Socket>(handle);
    socket.send_slice(&message).unwrap();
}

pub async fn echo_client(_sockets: SharedSockets, _message: &'static str) -> String {
    let mut _socket = Socket::new(RingBuffer::new(Vec::new()), RingBuffer::new(Vec::new()));
    //socket.connect(cx, remote_endpoint, local_endpoint)
    todo!()
}

struct CanRecvFuture {
    handle: SocketHandle,
    sockets: SharedSockets,
}

impl Future for CanRecvFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // Get lock
        let mut sockets = match self.sockets.lock().poll(cx) {
            Poll::Ready(sockets) => sockets,
            Poll::Pending => return Poll::Pending,
        };
        let socket = sockets.get_mut::<tcp::Socket>(self.handle);
        if socket.can_recv() {
            Poll::Ready(())
        } else {
            socket.register_recv_waker(cx.waker());
            Poll::Pending
        }
    }
}

fn wait_recv(handle: SocketHandle, sockets: &SharedSockets) -> CanRecvFuture {
    CanRecvFuture {
        handle,
        sockets: sockets.clone(),
    }
}

struct CanSendFuture {
    handle: SocketHandle,
    sockets: SharedSockets,
}

impl Future for CanSendFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // Get lock
        let mut sockets = match self.sockets.lock().poll(cx) {
            Poll::Ready(sockets) => sockets,
            Poll::Pending => return Poll::Pending,
        };
        let socket = sockets.get_mut::<tcp::Socket>(self.handle);
        if socket.can_send() {
            Poll::Ready(())
        } else {
            socket.register_send_waker(cx.waker());
            Poll::Pending
        }
    }
}

fn wait_send(handle: SocketHandle, sockets: &SharedSockets) -> CanSendFuture {
    CanSendFuture {
        handle,
        sockets: sockets.clone(),
    }
}
