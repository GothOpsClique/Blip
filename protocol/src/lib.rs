<<<<<<< HEAD
pub mod models;

<<<<<<< HEAD
pub use models::*;
=======
pub struct Message<'a> {
	pub msg: &'a String,
	pub channel: usize
=======
include!(concat!(env!("OUT_DIR"), "/blip.rs"));

use prost::Message as ProstMessage;

pub fn encode_message(message: &ChatMessage) -> Vec<u8> {
    let mut buffer = Vec::new();
    message
        .encode(&mut buffer)
        .expect("failed to encode protobuf message");
    buffer
>>>>>>> cef45d1 (Server/channels proto (#7))
}

pub fn decode_message(bytes: &[u8]) -> Result<ChatMessage, prost::DecodeError> {
    ChatMessage::decode(bytes)
}
>>>>>>> 3cf69b3 (feat(server/channels): add joinable channels WIP)
