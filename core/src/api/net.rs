use core::{future, ops::DerefMut, task::Poll};

use futures_lite::FutureExt;
use smoltcp::{
    iface::{Config, Interface, PollResult, SocketHandle, SocketSet},
    phy::{Loopback, Medium},
    socket::tcp::{self, Socket},
    storage::RingBuffer,
    wire::{EthernetAddress, IpAddress, IpCidr, Ipv4Address},
};

use alloc::{sync::Arc, vec, vec::Vec};

use crate::{
    api::{
        Signal,
        sync::Mutex,
        task::{self, Task},
        time,
    },
    println,
};

pub struct Network {
    core: Arc<Mutex<Core>>,
    _poller: Task<()>,
}

struct Core {
    loopback: Loopback,
    interface: Interface,
    sockets: SocketSet<'static>,
    should_poll: Arc<Signal<()>>,
}

impl Network {
    pub async fn loopback() -> Arc<Network> {
        static LOOPBACK: Mutex<Option<Arc<Network>>> = Mutex::new(None);

        let mut maybe_network = LOOPBACK.lock().await;
        if let Some(network) = &*maybe_network {
            return network.clone();
        }

        let mut loopback = Loopback::new(Medium::Ethernet);

        let config = Config::new(EthernetAddress([0x02, 0x00, 0x00, 0x00, 0x00, 0x01]).into());
        let mut interface = Interface::new(config, &mut loopback, time::now());
        interface.update_ip_addrs(|ip_addrs| {
            ip_addrs
                .push(IpCidr::new(IpAddress::v4(127, 0, 0, 1), 8))
                .unwrap();
        });

        let sockets = SocketSet::new(Vec::new());
        let should_poll = Arc::new(Signal::new());

        let core = Arc::new(Mutex::new(Core {
            loopback,
            interface,
            sockets,
            should_poll,
        }));

        let _poller = task::spawn(poller(core.clone()));
        let network = Arc::new(Network { core, _poller });
        *maybe_network = Some(network.clone());
        network
    }
}

async fn poller(core: Arc<Mutex<Core>>) {
    let should_poll = core.lock().await.should_poll.clone();

    loop {
        should_poll.wait().await;

        println!("Network Polled");

        let mut inner = core.lock().await;
        let inner_mut = inner.deref_mut();
        let result =
            inner_mut
                .interface
                .poll(time::now(), &mut inner_mut.loopback, &mut inner_mut.sockets);
        if result == PollResult::SocketStateChanged {
            should_poll.signal(());
        }

        // TODO: Add Support for poll_delay.
    }
}

pub struct TcpSocket {
    network: Arc<Mutex<Core>>,
    handle: SocketHandle,
}

impl TcpSocket {
    pub async fn listen(network: &Network, port: u16) -> TcpSocket {
        let mut socket = Socket::new(
            RingBuffer::new(vec![0u8; 1500]),
            RingBuffer::new(vec![0u8; 1500]),
        );
        socket.listen(port).unwrap();

        let mut core = network.core.lock().await;
        let handle = core.sockets.add(socket);
        core.should_poll.signal(());

        TcpSocket {
            network: network.core.clone(),
            handle,
        }
    }

    pub async fn connect(
        network: &Network,
        address: Ipv4Address,
        port: u16,
        local_port: u16,
    ) -> TcpSocket {
        // TODO have the local_port be assigned.

        let mut socket = Socket::new(
            RingBuffer::new(vec![0u8; 1500]),
            RingBuffer::new(vec![0u8; 1500]),
        );

        let mut core = network.core.lock().await;

        socket
            .connect(core.interface.context(), (address, port), local_port)
            .unwrap();
        let handle = core.sockets.add(socket);
        core.should_poll.signal(());

        TcpSocket {
            network: network.core.clone(),
            handle,
        }
    }

    pub async fn read(&self) -> Vec<u8> {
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
                network.should_poll.signal(());
                Poll::Pending
            }
        })
        .await;

        let mut network = self.network.lock().await;
        let socket = network.sockets.get_mut::<tcp::Socket>(self.handle);
        socket.recv(|b| (b.len(), b.to_vec())).unwrap()
    }

    pub async fn send(&self, data: &[u8]) {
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
                network.should_poll.signal(());
                Poll::Pending
            }
        })
        .await;
        let mut network = self.network.lock().await;
        let socket = network.sockets.get_mut::<tcp::Socket>(self.handle);
        socket.send_slice(&data).unwrap();
        network.should_poll.signal(());
    }
}

// TODO implement traits
