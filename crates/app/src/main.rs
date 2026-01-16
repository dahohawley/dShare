use anyhow::{anyhow, Context, Result};
use dshare_core::protocol::{Hello, HelloAck, Msg, Ping, Pong};
use dshare_net::framed::{recv_msg, send_msg};
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{sleep, Duration};
use tracing::{error, info};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let mut args = env::args().skip(1);
    let mut listen: Option<String> = None;
    let mut connect: Option<String> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--listen" => {
                listen = args.next();
            }
            "--connect" => {
                connect = args.next();
            }
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            _ => {
                return Err(anyhow!("unknown argument: {arg}"));
            }
        }
    }

    match (listen, connect) {
        (Some(addr), None) => run_server(&normalize_addr(&addr)).await,
        (None, Some(addr)) => run_client(&normalize_addr(&addr)).await,
        _ => {
            print_usage();
            Err(anyhow!("must provide either --listen or --connect"))
        }
    }
}

fn print_usage() {
    eprintln!("Usage:");
    eprintln!("  app --listen 0.0.0.0:24800");
    eprintln!("  app --connect 127.0.0.1:24800");
}

fn normalize_addr(addr: &str) -> String {
    if addr.contains(':') {
        addr.to_string()
    } else {
        format!("{addr}:24800")
    }
}

async fn run_server(addr: &str) -> Result<()> {
    let listener = TcpListener::bind(addr)
        .await
        .with_context(|| format!("bind server to {addr}"))?;
    info!("listening on {addr}");

    loop {
        let (stream, peer) = listener.accept().await.context("accept connection")?;
        info!("accepted connection from {peer}");
        tokio::spawn(async move {
            if let Err(err) = handle_server_conn(stream).await {
                error!("connection error: {err:#}");
            }
        });
    }
}

async fn handle_server_conn(mut stream: TcpStream) -> Result<()> {
    match recv_msg(&mut stream).await? {
        Msg::Hello(hello) => {
            info!("hello from {device}", device = hello.device_id);
            let ack = Msg::HelloAck(HelloAck {
                server_id: "dshare-server".to_string(),
            });
            send_msg(&mut stream, &ack).await?;
        }
        other => {
            return Err(anyhow!("expected hello, got {other:?}"));
        }
    }

    loop {
        let msg = recv_msg(&mut stream).await?;
        match msg {
            Msg::Ping(ping) => {
                let pong = Msg::Pong(Pong { ts_ms: ping.ts_ms });
                send_msg(&mut stream, &pong).await?;
            }
            other => {
                return Err(anyhow!("unexpected message: {other:?}"));
            }
        }
    }
}

async fn run_client(addr: &str) -> Result<()> {
    let mut stream = TcpStream::connect(addr)
        .await
        .with_context(|| format!("connect to {addr}"))?;
    info!("connected to {addr}");

    let device_id = make_device_id();
    let hello = Msg::Hello(Hello { device_id });
    send_msg(&mut stream, &hello).await?;

    match recv_msg(&mut stream).await? {
        Msg::HelloAck(ack) => {
            info!("hello ack from {server}", server = ack.server_id);
        }
        other => return Err(anyhow!("expected hello ack, got {other:?}")),
    }

    loop {
        let ts_ms = now_ms()?;
        let ping = Msg::Ping(Ping { ts_ms });
        send_msg(&mut stream, &ping).await?;

        match recv_msg(&mut stream).await? {
            Msg::Pong(pong) => {
                info!("pong ts_ms={}", pong.ts_ms);
            }
            other => return Err(anyhow!("expected pong, got {other:?}")),
        }

        sleep(Duration::from_secs(2)).await;
    }
}

fn make_device_id() -> String {
    match now_ms() {
        Ok(ts) => format!("device-{ts}"),
        Err(_) => "device-unknown".to_string(),
    }
}

fn now_ms() -> Result<u64> {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system time before unix epoch")?;
    Ok(since_epoch.as_millis() as u64)
}
