use std::{error::Error, sync::Mutex};

use bevy::{gltf::gltf::json::deserialize, prelude::*};
use tokio::{
    self,
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
};

use serde::{Serialize, de::DeserializeOwned, Deserialize};


pub enum PlayerState {
    Active{},
    AwaitingID{}
}

#[derive(Serialize, Deserialize)]
pub enum ClientMSG {
    Spawn{},
    Move {
        x: u32,
        y: u32,
    },
    Talk
    {
        s: String,
    },
 } 

#[derive(Serialize, Deserialize)]
pub enum ServerRES {
    Hello {id: u32},
    Move {
        x: u32,
        y: u32,
    },
    Talk
    {
        s: String,
    },
 } 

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
            let stream: TcpStream = TcpStream::connect("127.0.0.1:6980")
                .await
                .expect("could not connect");
            let (mut reader, mut writer) = stream.into_split();
            tokio::spawn(async move {
                loop {
                    let res = to_rec.recv().await;
                    match res {
                        Some(bytes) => {
                            if writer.write_u32(size_of::<Vec<u8>>() as u32).await.is_err() {
                                eprintln!("could not connect");
                                break;
                            };
                            if writer.write_all(&bytes.to_vec()).await.is_err() {
                                eprintln!("could not read");
                            }
                        }
                        None => {
                            eprintln!("failed to read");
                            break;
                        }
                    };
                }
            });
            tokio::spawn(async move {
                loop {
                    let n = reader.read_u32().await;
                    match n {
                        Ok(0) | Err(_) => {
                            eprintln!("could not write");
                            break;
                        }
                        Ok(n) => {
                            let mut buf = vec![0u8; n as usize];
                            let _ = reader.read_exact(&mut buf).await;
                            let addres = reader.peer_addr().expect("could not get the peer addres");
                            if let Ok(_) = from_send.send(buf[..n as usize].to_vec()) {
                                println!("got stuff from {}", addres);
                            };
                        }
                    }
                }
            });
        });

        Self {
            sender: to_send,
            receiver: Mutex::new(from_recv),
        }
    }
}

pub trait Transmit: DeserializeOwned + Serialize {
    fn send(self, writer: &UnboundedSender<Vec<u8>>) {
        let bytes = postcard::to_allocvec(&self).expect("could not encode");
        if writer.send(bytes).is_err() {
            eprintln!("could not send packet");
        }
    }

    fn recv(
        reader: &Mutex<UnboundedReceiver<Vec<u8>>>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let lock = reader.lock();
        match lock {
            Ok(mut n) => {
                let res = n.try_recv()?;
                let out = postcard::from_bytes(&res)?;
                Ok(out)
            }
            Err(e) => {
                Err(e.to_string().into())
            }
    }
    }
}
impl<T: Serialize + DeserializeOwned> Transmit for T {}

#[derive(Resource)]
pub struct  Player {
    x: u32,
    y: u32,
    id: u32,
    state: PlayerState,
}

impl Player {
    pub fn spawn(&mut self, net: &Network) {
        let msg = ClientMSG::Spawn {};
        msg.send(&net.sender);
    }
    pub fn new(net: &Network) -> Self {
        
        let mut out =Self {
            x: 0,
            y: 0,
            id: 0,
            state: PlayerState::AwaitingID{}

        };
        out.spawn(net);
        out
    }
    
}
