use smoltcp::wire::Ipv4Address;

use alloc::string::String;

use crate::{
    api::{
        net::{Network, TcpSocket},
        task,
    },
    println,
};

pub async fn echo() {
    //return manual_echo().await;
    println!("Echo stared");
    let network = Network::loopback().await;

    println!("Starting server");
    let server = task::spawn(echo_server(TcpSocket::listen(&network, 1234).await));

    println!("Sending message");
    let socket = TcpSocket::connect(&network, Ipv4Address::new(127, 0, 0, 1), 1234, 65000).await;
    let client = task::spawn(echo_client(socket, "This is a test message"));

    let reply = client.await;
    server.await;
    println!("Reply: {}", reply);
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
