use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Msg {
    Hello(Hello),
    HelloAck(HelloAck),
    Ping(Ping),
    Pong(Pong),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Hello {
    pub device_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HelloAck {
    pub server_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Ping {
    pub ts_ms: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Pong {
    pub ts_ms: u64,
}

pub fn serialize_msg(msg: &Msg) -> Result<Vec<u8>> {
    serde_json::to_vec(msg).context("serialize message to json")
}

pub fn deserialize_msg(bytes: &[u8]) -> Result<Msg> {
    serde_json::from_slice(bytes).context("deserialize message from json")
}
