use bevy::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::intrinsics::breakpoint;
use std::process::exit;
use std::sync::Mutex;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

#[derive(Resource)]
pub struct Network {
    sender: UnboundedSender<Vec<u8>>,
    receiver: Mutex<UnboundedReceiver<Vec<u8>>>,
}

impl FromWorld for Network {
    fn from_world(_world: &mut World) -> Self {
        let (to_sender, mut to_receiver) = unbounded_channel::<Vec<u8>>();
        let (from_sender, from_receiver) = unbounded_channel::<Vec<u8>>();
        tokio::spawn(async move {
            let mut buf = vec![0u8; 1024];
            let mut stream = TcpStream::connect("127.0.0.1:6988")
                .await
                .expect("could not connect");
            loop {
                tokio::select! {
                        msg = to_receiver.recv() => match msg {
                            Some(msg) => {if stream.write_all(&msg).await.is_err() {break;}},
                            None => {break;},
                            
                        },
                        res = stream.read(&mut buf) => match res {
                            Ok(0) | Err(_) => break,
                            Ok(n) => if from_sender.send(buf[..n].to_vec()).is_err() {break;},
                        }
                }
            }
        });
        Self {
            sender: to_sender,
            receiver: Mutex::new(from_receiver),
        }
    }
}

#[derive(Default, Resource)]
pub struct PlayerMap(HashMap<u32, Entity>);

#[derive(Debug, Serialize, Deserialize)]
pub enum ClientMsg {
    Spawn,
    Move { id: u32, x: u32, y: u32 },
    Touch { id: u32, who: u32 },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ServerMsg {
    Welcome { id: u32 },
    Move { id: u32, x: u32, y: u32 },
    Touch { id: u32, who: u32 },
}

pub trait Transfer: Serialize + DeserializeOwned {
    async fn send<T: AsyncWrite + Unpin>(
        self,
        mut writer: T,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let byte = postcard::to_stdvec(&self)?;
        let size = (byte.len() as usize).to_be_bytes();
        writer.write_all(&size).await?;
        writer.write_all(&byte).await?;
        Ok(())
    }
    async fn recv<T: AsyncRead + Unpin>(mut reader: T) -> Result<(), Box<dyn std::error::Error>> {
        let mut size = [0u8; 4];
        let Ok(_) = reader.read_exact(&mut size).await else {
            exit(1);
        };
        let n_size = u32::from_be_bytes(size) as usize;
        let mut buf = vec![0u8; n_size];
        let Ok(_) = reader.read_exact(&mut buf).await else {
            exit(1);
        };
        let new = postcard::from_bytes(&buf)?;
        Ok(new)
    }
}

#[derive(Debug)]
pub struct Move {
    direction: Vec2,
}

impl Move {
    pub fn new(keys: &Res<ButtonInput<KeyCode>>) -> Self {
        let mut direction = Vec2::ZERO;

        if keys.pressed(KeyCode::KeyW) {
            direction.y += 1.0
        }
        if keys.pressed(KeyCode::KeyS) {
            direction.y -= 1.0
        }
        if keys.pressed(KeyCode::KeyA) {
            direction.x -= 1.0
        }
        if keys.pressed(KeyCode::KeyD) {
            direction.x += 1.0
        }
        Self {
            direction: direction,
        }
    }
    pub fn apply_move(self, transform: &mut Mut<'_, Transform>, time: &Time) {
        let speed = 200.0;
        if self.direction != Vec2::ZERO {
            let delta = self.direction.normalize() * speed * time.delta_secs();
            transform.translation.x += delta.x;
            transform.translation.y += delta.y;
        }
    }
}

#[derive(Debug, Component)]
pub struct Player {
    id: u32,
}
#[derive(Bundle)]
pub struct PlayerBundle {
    player: Player,
    sprite: Sprite,
    transform: Transform,
}

impl PlayerBundle {
    pub fn new(cord: (f32, f32), color: Color, id: u32) -> Self {
        let (x, y) = cord;
        Self {
            player: Player { id },
            sprite: Sprite {
                color: color,
                custom_size: Some(Vec2::splat(50.0)),
                ..default()
            },
            transform: Transform::from_xyz(x, y, 30.0),
        }
    }
    pub fn spawn(command: &mut Commands, color: (u8, u8, u8), cords: (f32, f32), id: u32) {
        let (r, g, b) = color;
        command.spawn(PlayerBundle::new(cords, Color::srgb_u8(r, g, b), id));
    }
}

#[derive(Debug)]
pub struct PlayerID {
    player_vec: Vec<u32>,
    last_id: u32,
}
impl PlayerID {
    pub fn new() -> Self {
        Self {
            player_vec: Vec::new(),
            last_id: 0,
        }
    }
    pub fn add(&mut self) -> u32 {
        let id = self.last_id;
        self.player_vec.push(id);
        self.last_id += 1;
        id
    }
    pub fn remove(&mut self, id: u32) {
        if let Some(pos) = self.player_vec.iter().position(|&x| x == id) {
            self.player_vec.remove(pos);
        }
        self.last_id -= 1;
    }
}

impl<T: Serialize + DeserializeOwned> Transfer for T {}
