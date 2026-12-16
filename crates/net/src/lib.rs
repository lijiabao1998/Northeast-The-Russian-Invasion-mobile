//! Co-op over a local network: the same Wi-Fi, a phone's hotspot, or a cable.
//! One game is the host: the world runs there, as in a game played alone, with
//! the other players in it as mates (`sim::survival::Mate`). The others join: they
//! send what they press, and draw the world the host sends back, from their own
//! place in it (`WorldSim::view_as`).
//!
//! - `host::Host`: takes players in (TCP, `GAME_PORT`), says it is there (UDP
//!   beacons on `BEACON_PORT`), sends the world twenty times a second, and the
//!   rooms that changed.
//! - `guest::Guest`: joins a host, sends input, takes in the world.
//! - `find::Finder`: lists the hosts near: from their beacons, and by asking every
//!   address on each local network in turn (a phone's hotspot may not pass the
//!   beacons; a computer's firewall may stop them coming in).
//! - `wire`: the messages and how they are framed.
//!
//! Nothing here knows about the screen: the game (`crates/game/src/coop.rs`) and
//! the test player `net_bot` both use it.

pub mod addrs;
pub mod find;
pub mod guest;
pub mod host;
pub mod input;
pub mod wire;

/// The host takes players in on this TCP port.
pub const GAME_PORT: u16 = 47431;
/// Hosts say they are there with UDP broadcasts to this port.
pub const BEACON_PORT: u16 = 47432;
/// Bumped when the messages change; a host and a guest must agree.
pub const NET_VERSION: u32 = 3; // D3: rounds in flight, broken vehicles, the height aimed at.
/// How often the host sends the world.
pub const FRAMES_PER_SECOND: f64 = 20.0;

/// Which build this is: CI sets `NORTHEAST_BUILD` (the run number and commit),
/// a build here is "dev". Two builds from different commits may not agree on the
/// world's shape, so a host refuses a guest from another build.
pub fn build_id() -> &'static str {
    option_env!("NORTHEAST_BUILD").unwrap_or("dev")
}

/// Whether a guest of build `theirs` may join a host of build `ours`.
pub fn builds_agree(ours: &str, theirs: &str) -> bool {
    ours == theirs || ours == "dev" || theirs == "dev"
}

#[cfg(test)]
mod tests {
    fn sync_and_send<T: Send + Sync>() {}

    #[test]
    fn a_room_and_a_guest_can_live_in_the_game_resources() {
        sync_and_send::<crate::host::Host>();
        sync_and_send::<crate::guest::Guest>();
        sync_and_send::<crate::find::Finder>();
    }
}
