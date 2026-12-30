use core::{future, ops::DerefMut, task::Poll};

use futures_lite::FutureExt;
use smoltcp::{
    iface::{Config, Interface, PollResult, SocketHandle, SocketSet},
    phy::{Loopback, Medium},
    socket::{
        self,
        tcp::{self, Socket},
    },
    storage::RingBuffer,
    time::Duration,
    wire::{EthernetAddress, IpAddress, IpCidr, Ipv4Address},
};

use alloc::{string::String, sync::Arc, vec, vec::Vec};

use crate::{
    api::{
        sync::Mutex,
        task,
        time::{self, wait},
    },
    println,
};

pub async fn echo() {
    //return manual_echo().await;
    println!("Echo stared");

    println!("Creating Network");
    let network = Network::new();

    println!("Starting hardware and server");
    task::spawn(hardware(network.clone())).detach();
    let server = task::spawn(echo_server(network.listen(1234).await));

    println!("Sending message");
    let socket = network
        .connect(Ipv4Address::new(127, 0, 0, 1), 1234, 65000)
        .await;
    let client = task::spawn(echo_client(socket, "This is a test message"));

    let reply = client.await;
    server.await;
    println!("Reply: {}", reply);
}

async fn hardware(network: Network) {
    println!("Starting loop");
    loop {
        match network.tick().await {
            Duration::ZERO => {
                println!("Network tick instant.");
            }
            duration => {
                println!("Network tick sleep for: {}.", duration);
                wait(duration).await;
            }
        }
    }
}

async fn echo_server(socket: TcpSocket) {
    println!("Server: Waiting for client.");
    let message = socket.read().await;

    println!("Server: Echo back the reply.");
    socket.send(&message).await
}

async fn echo_client(socket: TcpSocket, message: &'static str) -> String {
    println!("Client: Sending message");
    socket.send(message.as_bytes()).await;

    println!("Client: Waiting for reply.");
    let data = socket.read().await;
    String::from_utf8(data).unwrap()
}

#[derive(Clone)]
struct Network {
    inner: Arc<Mutex<NetworkInner>>,
}

struct NetworkInner {
    loopback: Loopback,
    interface: Interface,
    sockets: SocketSet<'static>,
}

impl Network {
    fn new() -> Network {
        let mut loopback = Loopback::new(Medium::Ethernet);

        let config = Config::new(EthernetAddress([0x02, 0x00, 0x00, 0x00, 0x00, 0x01]).into());
        let mut interface = Interface::new(config, &mut loopback, time::now());
        interface.update_ip_addrs(|ip_addrs| {
            ip_addrs
                .push(IpCidr::new(IpAddress::v4(127, 0, 0, 1), 8))
                .unwrap();
        });

        let sockets = SocketSet::new(Vec::new());

        let inner = Arc::new(Mutex::new(NetworkInner {
            loopback,
            interface,
            sockets,
        }));

        Network { inner }
    }

    async fn tick(&self) -> Duration {
        let mut inner = self.inner.lock().await;
        let inner_mut = inner.deref_mut();
        let result =
            inner_mut
                .interface
                .poll(time::now(), &mut inner_mut.loopback, &mut inner_mut.sockets);
        match result {
            PollResult::None => Duration::from_millis(100),
            PollResult::SocketStateChanged => Duration::ZERO,
        }
    }

    async fn listen(&self, port: u16) -> TcpSocket {
        let mut socket = Socket::new(
            RingBuffer::new(vec![0u8; 1500]),
            RingBuffer::new(vec![0u8; 1500]),
        );
        socket.listen(port).unwrap();

        let handle = self.inner.lock().await.sockets.add(socket);

        TcpSocket {
            network: self.inner.clone(),
            handle,
        }
    }

    async fn connect(&self, address: Ipv4Address, port: u16, local_port: u16) -> TcpSocket {
        let mut socket = Socket::new(
            RingBuffer::new(vec![0u8; 1500]),
            RingBuffer::new(vec![0u8; 1500]),
        );

        socket
            .connect(
                self.inner.lock().await.interface.context(),
                (address, port),
                local_port,
            )
            .unwrap();
        let handle = self.inner.lock().await.sockets.add(socket);

        TcpSocket {
            network: self.inner.clone(),
            handle,
        }
    }
}

struct TcpSocket {
    network: Arc<Mutex<NetworkInner>>,
    handle: SocketHandle,
}

impl TcpSocket {
    async fn read(&self) -> Vec<u8> {
        future::poll_fn(|cx| {
            let mut network = match self.network.lock().poll(cx) {
                Poll::Ready(network) => network,
                Poll::Pending => return Poll::Pending,
            };
            let socket = network.sockets.get_mut::<tcp::Socket>(self.handle);
            if socket.can_recv() {
                Poll::Ready(())
            } else {
                socket.register_recv_waker(cx.waker());
                Poll::Pending
            }
        })
        .await;

        let mut network = self.network.lock().await;
        let socket = network.sockets.get_mut::<tcp::Socket>(self.handle);
        socket.recv(|b| (b.len(), b.to_vec())).unwrap()
    }

    async fn send(&self, data: &[u8]) {
        future::poll_fn(|cx| {
            let mut network = match self.network.lock().poll(cx) {
                Poll::Ready(network) => network,
                Poll::Pending => return Poll::Pending,
            };
            let socket = network.sockets.get_mut::<tcp::Socket>(self.handle);
            if socket.can_send() {
                Poll::Ready(())
            } else {
                socket.register_send_waker(cx.waker());
                Poll::Pending
            }
        })
        .await;
        let mut network = self.network.lock().await;
        let socket = network.sockets.get_mut::<tcp::Socket>(self.handle);
        socket.send_slice(&data).unwrap();
    }
}
