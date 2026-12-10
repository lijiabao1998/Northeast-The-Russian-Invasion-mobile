//! The messages, and how they go over TCP: four bytes of length (little-endian,
//! counting what follows), a byte saying which message, then its body. Bodies are
//! JSON, or gzipped JSON for the world.

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use sim::interior::InteriorLive;
use sim::survival::{SimInput, TickOutput, WorldSim};
use std::io::{self, Read, Write};

/// Larger than this is not a message of ours.
pub const MAX_MESSAGE: usize = 64 << 20;

// Guest to host.
pub const HELLO: u8 = 1;
pub const PROBE: u8 = 2;
pub const INPUT: u8 = 3;
pub const LEAVE: u8 = 4;
// Host to guest.
pub const INFO: u8 = 10;
pub const WELCOME: u8 = 11;
pub const REFUSED: u8 = 12;
pub const FRAME: u8 = 13;
pub const ROOMS: u8 = 14;
pub const BYE: u8 = 15;

/// The first bytes of a host's UDP beacon; the rest is `Info` as JSON.
pub const BEACON_MAGIC: &[u8] = b"NEHOST1";

pub fn write_msg(w: &mut impl Write, kind: u8, body: &[u8]) -> io::Result<()> {
    let len = u32::try_from(body.len() + 1).map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "message too long"))?;
    let mut head = [0u8; 5];
    head[..4].copy_from_slice(&len.to_le_bytes());
    head[4] = kind;
    w.write_all(&head)?;
    w.write_all(body)?;
    w.flush()
}

pub fn read_msg(r: &mut impl Read) -> io::Result<(u8, Vec<u8>)> {
    let mut head = [0u8; 4];
    r.read_exact(&mut head)?;
    let len = u32::from_le_bytes(head) as usize;
    if len == 0 || len > MAX_MESSAGE {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("a message of {len} bytes")));
    }
    let mut kind = [0u8; 1];
    r.read_exact(&mut kind)?;
    let mut body = vec![0u8; len - 1];
    r.read_exact(&mut body)?;
    Ok((kind[0], body))
}

pub fn gz(bytes: &[u8]) -> Vec<u8> {
    let mut e = GzEncoder::new(Vec::with_capacity(bytes.len() / 4), Compression::fast());
    e.write_all(bytes).expect("gzip into memory");
    e.finish().expect("gzip into memory")
}

pub fn gunzip(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    GzDecoder::new(bytes).read_to_end(&mut out)?;
    Ok(out)
}

pub fn json<T: Serialize>(v: &T) -> Vec<u8> {
    serde_json::to_vec(v).expect("our messages serialize")
}

pub fn parse<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> io::Result<T> {
    serde_json::from_slice(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// A guest says who it is.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hello {
    pub net: u32,
    pub build: String,
    pub name: String,
}

/// A host says who it is (in answer to a probe, and in its beacons).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Info {
    pub net: u32,
    pub build: String,
    /// The host player's name.
    pub host: String,
    /// Players in the game now, the host counted.
    pub players: u8,
    pub max: u8,
    pub port: u16,
}

/// What a guest presses (one-shot keys are gathered until sent: `input::merge`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct InputMsg {
    pub input: SimInput,
    /// Which way they face while standing (the flashlight's way).
    pub facing: Option<f32>,
}

/// The host takes a guest in: their id, and the world as a save holds it
/// (`sim::save::to_bytes`), sent after this header.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Welcome {
    pub id: u8,
    pub host: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Refused {
    pub why_zh: String,
    pub why_en: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bye {
    pub why_zh: String,
    pub why_en: String,
}

/// Who is in the game: (id, name), the host first (id 0).
pub type Roster = Vec<(u8, String)>;

/// What every guest gets each frame: the world without its rooms (they come in
/// `ROOMS` when they change), the shots and blasts since the last frame, who is
/// playing, and the host's clock.
#[derive(Serialize)]
pub struct SharedOut<'a> {
    pub tick: u64,
    /// Whether `world.tracks` (the footprints) came in this frame: they change
    /// slowly and are most of a frame in a fight, so they come twice a second.
    pub tracks: bool,
    pub paused: bool,
    pub speed: f32,
    pub roster: &'a Roster,
    pub fx: &'a TickOutput,
    pub world: &'a WorldSim,
}

#[derive(Deserialize)]
pub struct Shared {
    pub tick: u64,
    #[serde(default)]
    pub tracks: bool,
    pub paused: bool,
    pub speed: f32,
    pub roster: Roster,
    pub fx: TickOutput,
    pub world: WorldSim,
}

/// A frame's body: the shared part gzipped (made once for all guests), then this
/// guest's own footsteps, doors and hits as JSON.
pub fn frame_body(shared_gz: &[u8], mine: &TickOutput) -> Vec<u8> {
    let mine = json(mine);
    let mut body = Vec::with_capacity(4 + shared_gz.len() + mine.len());
    body.extend_from_slice(&(shared_gz.len() as u32).to_le_bytes());
    body.extend_from_slice(shared_gz);
    body.extend_from_slice(&mine);
    body
}

pub fn split_frame(body: &[u8]) -> io::Result<(Shared, TickOutput)> {
    let bad = || io::Error::new(io::ErrorKind::InvalidData, "a short frame");
    let n = u32::from_le_bytes(body.get(..4).ok_or_else(bad)?.try_into().unwrap()) as usize;
    let shared_gz = body.get(4..4 + n).ok_or_else(bad)?;
    let shared: Shared = parse(&gunzip(shared_gz)?)?;
    let mine: TickOutput = parse(&body[4 + n..])?;
    Ok((shared, mine))
}

/// A welcome's body: the header's length, the header, the saved world.
pub fn welcome_body(w: &Welcome, save: &[u8]) -> Vec<u8> {
    let head = json(w);
    let mut body = Vec::with_capacity(4 + head.len() + save.len());
    body.extend_from_slice(&(head.len() as u32).to_le_bytes());
    body.extend_from_slice(&head);
    body.extend_from_slice(save);
    body
}

pub fn split_welcome(body: &[u8]) -> io::Result<(Welcome, WorldSim)> {
    let bad = || io::Error::new(io::ErrorKind::InvalidData, "a short welcome");
    let n = u32::from_le_bytes(body.get(..4).ok_or_else(bad)?.try_into().unwrap()) as usize;
    let w: Welcome = parse(body.get(4..4 + n).ok_or_else(bad)?)?;
    let world = sim::save::from_bytes(&body[4 + n..]).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok((w, world))
}

/// Rooms that changed: (index in `WorldSim::interiors`, what is live in it).
pub type Rooms = Vec<(usize, InteriorLive)>;
