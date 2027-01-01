use core::{future, ops::DerefMut, task::Poll};

use embedded_io_async::{ErrorKind, ErrorType, Read, Write};
use futures_lite::FutureExt;
use smoltcp::{
    iface::{Config, Interface, PollResult, SocketHandle, SocketSet},
    phy::{Loopback, Medium},
    socket::tcp::{self, RecvError, SendError, Socket},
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
    config::TCP_BUFFER,
    println,
};

pub struct Network {
    core: Arc<Mutex<Core>>,
    _poller: Task<()>,
}

impl Network {
    pub async fn loopback() -> Arc<Network> {
        static LOOPBACK: Mutex<Option<Arc<Network>>> = Mutex::new(None);

        let mut maybe_network = LOOPBACK.lock().await;
        if let Some(network) = &*maybe_network {
            return network.clone();
        }

        let core = Arc::new(Mutex::new(Core::new()));

        let _poller = task::spawn(poller(core.clone()));
        let network = Arc::new(Network { core, _poller });
        *maybe_network = Some(network.clone());
        network
    }
}

const EPHEMERAL_FIRST: u16 = 49152;
const EPHEMERAL_LAST: u16 = 65535;

struct Core {
    loopback: Loopback,
    interface: Interface,
    sockets: SocketSet<'static>,
    should_poll: Arc<Signal<()>>,
    port_free: Vec<u16>,
    port_last_top: u16,
}

impl Core {
    fn new() -> Core {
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

        Core {
            loopback,
            interface,
            sockets,
            should_poll,
            port_free: Vec::new(),
            port_last_top: EPHEMERAL_FIRST - 1, // Before the first port
        }
    }

    fn get_port(&mut self) -> u16 {
        // Add a new port to the free list if empty.
        if self.port_free.is_empty() {
            assert!(
                self.port_last_top != EPHEMERAL_LAST,
                "Tcp private port exhaustion"
            );
            self.port_last_top += 1;
            self.port_free.push(self.port_last_top);
        }

        self.port_free
            .pop()
            .expect("We have made sure there is at lest one free port.")
    }

    fn new_socket(&mut self) -> SocketHandle {
        let socket = Socket::new(
            RingBuffer::new(vec![0u8; TCP_BUFFER]),
            RingBuffer::new(vec![0u8; TCP_BUFFER]),
        );

        self.sockets.add(socket)
    }

    fn get_socket(&mut self, handle: SocketHandle) -> &mut Socket<'static> {
        self.sockets.get_mut::<tcp::Socket>(handle)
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
        let mut core = network.core.lock().await;

        let handle = core.new_socket();
        core.get_socket(handle).listen(port).unwrap();

        core.should_poll.signal(());

        TcpSocket {
            network: network.core.clone(),
            handle,
        }
    }

    pub async fn connect(network: &Network, address: Ipv4Address, port: u16) -> TcpSocket {
        let mut core = network.core.lock().await;

        let handle = core.new_socket();
        let local_port = core.get_port();
        let core_mut = core.deref_mut();
        core_mut
            .sockets
            .get_mut::<tcp::Socket>(handle)
            .connect(core_mut.interface.context(), (address, port), local_port)
            .unwrap();

        core.should_poll.signal(());

        TcpSocket {
            network: network.core.clone(),
            handle,
        }
    }

    pub async fn read(&self) -> Vec<u8> {
        self.read_wait().await;

        let mut network = self.network.lock().await;
        let socket = network.sockets.get_mut::<tcp::Socket>(self.handle);
        socket.recv(|b| (b.len(), b.to_vec())).unwrap()
    }

    pub async fn send(&self, data: &[u8]) {
        self.write_wait().await;
        let mut network = self.network.lock().await;
        network.get_socket(self.handle).send_slice(&data).unwrap();
        network.should_poll.signal(());
    }

    fn read_wait(&self) -> impl Future {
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
    }

    fn write_wait(&self) -> impl Future {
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
    }
}

impl ErrorType for TcpSocket {
    type Error = ErrorKind;
}

impl Read for TcpSocket {
    async fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        self.read_wait().await;

        let mut network = self.network.lock().await;
        let socket = network.sockets.get_mut::<tcp::Socket>(self.handle);
        socket.recv_slice(buf).map_err(|err| match err {
            RecvError::InvalidState => ErrorKind::Other,
            RecvError::Finished => ErrorKind::BrokenPipe,
        })
    }
}

impl Write for TcpSocket {
    async fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        self.write_wait().await;

        let mut network = self.network.lock().await;
        let socket = network.sockets.get_mut::<tcp::Socket>(self.handle);
        let result = socket.send_slice(&buf);
        network.should_poll.signal(());
        result.map_err(|err| match err {
            SendError::InvalidState => ErrorKind::Other,
        })
    }

    async fn flush(&mut self) -> Result<(), Self::Error> {
        // I think flush is a no-op. As the data is already sent.
        Ok(())
    }
}

// TODO impl close and drop.
