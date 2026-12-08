use postcard::from_bytes;
use rust_tag::models::{ClientMsg, PlayerID, ServerMsg, Transfer};
use tokio;
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let mut players: PlayerID = PlayerID::new();
    let listener = TcpListener::bind("127.0.0.1:6988").await?;
    loop {
        let (socket, _) = listener.accept().await?;
        let (mut reader, writer) = socket.into_split();
        let mut n_buf = [0u8; 4];
        reader.read_exact(&mut n_buf).await?;
        let size = u32::from_be_bytes(n_buf) as usize;
        let mut buf = vec![0u8; size];
        let Ok(_) = reader.read_exact(&mut buf).await else {

            continue;
        };
        let msg: ClientMsg = if let Ok(n) = from_bytes::<ClientMsg>(&buf) {
            n
        } else {
        eprintln!("could not get msg");
            continue;
        };
        match msg {
            ClientMsg::Spawn => {
                let id =players.add();
                let resp = ServerMsg::Welcome { id };
                resp.send(writer).await?;
            },
            ClientMsg::Touch { id, who } => {},
            ClientMsg::Move { id, x, y } => {},
        }


    }
}

// async fn parse_input()
