use std::sync::Mutex;

use bevy::prelude::*;
use tokio::{
    self,
    net::UdpSocket,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
};

#[derive(Resource)]
pub struct Network {
    sender: UnboundedSender<Vec<u8>>,
    receiver: Mutex<UnboundedReceiver<Vec<u8>>>,
}

impl Default for Network {
    fn default() -> Self {
        let (from_send, from_recv) = unbounded_channel::<Vec<u8>>();
        let (to_send, mut to_rec) = unbounded_channel::<Vec<u8>>();
        tokio::spawn(async move {
            let socket: UdpSocket = UdpSocket::bind("0.0.0.0").await.expect("could not connect");
            socket
                .connect("127.0.0.1:6980")
                .await
                .expect("could not connect to the sever");
            let mut buf = vec![0u8; 1024];
            loop {
                tokio::select! {
                    res = to_rec.recv() => match res {
                            Some(bytes) => {
                                if socket.send(&bytes).await.is_err() {
                                    eprintln!("could not read");
                                }
                            },
                            None => {
                                break;
                            }

                        },
                    msg = socket.recv_from(&mut buf) => match msg {

                        Ok((n, addres)) => {
                            if let Ok(_) = from_send.send(buf[..n].to_vec()) {
                                println!("got stuff from {}", addres);
                            };
                        }
                        Err(_) => {
                            break;
                        }
                    }
                }
            }
        });

        Self {
            sender: to_send,
            receiver: Mutex::new(from_recv),
        }
    }
}

impl Network {
    pub fn send(&self, data: Vec<u8>) {
        let _ = self.sender.send(data);
    }
    pub async fn recv(&mut self) -> Vec<u8> {
        if let Ok(mut guard) = self.receiver.try_lock() {
            if let Some(res) = guard.recv().await {
                res
            } else {
                eprintln!("could not recv packet");
                return Vec::new();
            }
        } else {
            eprintln!("could not lock");
            return Vec::new();
        }
    }
}
