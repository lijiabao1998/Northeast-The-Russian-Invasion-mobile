//! This device's addresses on the local networks it is on.

use std::net::Ipv4Addr;

#[derive(Clone, Debug)]
pub struct LocalV4 {
    pub name: String,
    pub ip: Ipv4Addr,
    pub mask: Ipv4Addr,
    pub broadcast: Option<Ipv4Addr>,
}

/// A private (LAN or hotspot) address: 10/8, 172.16/12, 192.168/16.
pub fn is_private(ip: Ipv4Addr) -> bool {
    ip.is_private()
}

/// Mobile data, VPN tunnels, and the networks a computer makes for its own
/// virtual machines (WSL, Hyper-V, VMware, VirtualBox, Docker): not where the
/// other players are.
fn not_a_lan(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["rmnet", "ccmni", "pdp", "v4-rmnet", "dummy", "tun", "ppp", "clat", "ipsec", "docker", "br-", "veth", "virbr", "vmnet", "vboxnet"]
        .iter()
        .any(|p| n.starts_with(p))
        || ["vethernet", "hyper-v", "wsl", "vmware", "virtualbox", "host-only"].iter().any(|p| n.contains(p))
}

/// The address this device would reach the internet from, if it is a private
/// one: for when the interfaces cannot be listed. No packet is sent.
fn routed_v4() -> Option<Ipv4Addr> {
    let s = std::net::UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    s.connect(("8.8.8.8", 53)).ok()?;
    match s.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(ip) if is_private(ip) => Some(ip),
        _ => None,
    }
}

/// The private IPv4 addresses of this device, Wi-Fi and hotspot ones first.
pub fn local_v4() -> Vec<LocalV4> {
    let fallback = || {
        routed_v4()
            .map(|ip| vec![LocalV4 { name: "route".into(), ip, mask: Ipv4Addr::new(255, 255, 255, 0), broadcast: None }])
            .unwrap_or_default()
    };
    let Ok(list) = if_addrs::get_if_addrs() else { return fallback() };
    let mut out: Vec<LocalV4> = list
        .into_iter()
        .filter_map(|i| match i.addr {
            if_addrs::IfAddr::V4(v4) if !v4.ip.is_loopback() && !v4.ip.is_link_local() && is_private(v4.ip) && !not_a_lan(&i.name) => {
                Some(LocalV4 { name: i.name, ip: v4.ip, mask: v4.netmask, broadcast: v4.broadcast })
            }
            _ => None,
        })
        .collect();
    let rank = |n: &str| {
        let n = n.to_ascii_lowercase();
        if n.starts_with("wlan") || n.starts_with("ap") || n.starts_with("swlan") || n.contains("wi-fi") || n.contains("wlan") {
            0
        } else if n.starts_with("eth") || n.contains("ethernet") || n.contains("以太网") {
            1
        } else {
            2
        }
    };
    out.sort_by_key(|l| (rank(&l.name), l.ip));
    out.dedup_by_key(|l| l.ip);
    if out.is_empty() {
        return fallback();
    }
    out
}

/// This device's address to show to the others, or "" if it is on no local network.
pub fn shown() -> String {
    local_v4().iter().map(|l| l.ip.to_string()).collect::<Vec<_>>().join(" / ")
}

/// Where to send a beacon so every local network hears it.
pub fn broadcast_targets() -> Vec<Ipv4Addr> {
    let mut t: Vec<Ipv4Addr> = vec![Ipv4Addr::BROADCAST];
    for l in local_v4() {
        let b = l.broadcast.unwrap_or_else(|| {
            let ip = u32::from(l.ip);
            let mask = u32::from(l.mask);
            Ipv4Addr::from(ip | !mask)
        });
        if !t.contains(&b) {
            t.push(b);
        }
    }
    t
}

/// The addresses to ask, on each local network, when looking for hosts: the
/// /24 around each of this device's addresses (a larger network is too many to
/// ask in turn; hotspots and home routers are /24).
pub fn scan_targets() -> Vec<Ipv4Addr> {
    let mut t = vec![Ipv4Addr::LOCALHOST];
    for l in local_v4() {
        let o = l.ip.octets();
        for last in 1..=254u8 {
            let ip = Ipv4Addr::new(o[0], o[1], o[2], last);
            if ip != l.ip && !t.contains(&ip) {
                t.push(ip);
            }
        }
    }
    t
}

#[cfg(test)]
mod tests {
    #[test]
    fn virtual_machines_and_mobile_data_are_not_the_lan() {
        for n in ["vEthernet (WSL (Hyper-V firewall))", "vEthernet (Default Switch)", "rmnet_data0", "docker0", "VMware Network Adapter VMnet8", "tun0"] {
            assert!(super::not_a_lan(n), "{n}");
        }
        for n in ["WLAN", "Wi-Fi", "wlan0", "ap0", "swlan0", "eth0", "以太网", "Ethernet"] {
            assert!(!super::not_a_lan(n), "{n}");
        }
    }
}
