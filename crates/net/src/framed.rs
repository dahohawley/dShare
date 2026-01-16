use anyhow::{Context, Result};
use bytes::BytesMut;
use dshare_core::protocol::{deserialize_msg, serialize_msg, Msg};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub async fn send_msg(stream: &mut TcpStream, msg: &Msg) -> Result<()> {
    let payload = serialize_msg(msg)?;
    let len = u32::try_from(payload.len()).context("message too large")?;
    let mut header = [0u8; 4];
    header.copy_from_slice(&len.to_be_bytes());
    stream
        .write_all(&header)
        .await
        .context("write length prefix")?;
    stream
        .write_all(&payload)
        .await
        .context("write message payload")?;
    Ok(())
}

pub async fn recv_msg(stream: &mut TcpStream) -> Result<Msg> {
    let mut header = [0u8; 4];
    stream
        .read_exact(&mut header)
        .await
        .context("read length prefix")?;
    let len = u32::from_be_bytes(header) as usize;
    let mut buf = BytesMut::with_capacity(len);
    buf.resize(len, 0u8);
    stream
        .read_exact(&mut buf)
        .await
        .context("read message payload")?;
    deserialize_msg(&buf)
}
