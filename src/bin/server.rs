use tokio;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let listener = TcpListener::bind("127.0.0.1::6988").await?;
    loop {
        let (socket, addrs) = listener.accept().await?;

    }
}
