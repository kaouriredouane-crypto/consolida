//! Addresses of this computer on the local network.

use std::net::{IpAddr, Ipv4Addr};

/// Rank of a private IPv4 address: home and office networks (192.168/16)
/// first, then 10/8, then 172.16/12 (often virtual adapters).
fn rank(ip: Ipv4Addr) -> Option<u8> {
    let [a, b, ..] = ip.octets();
    match (a, b) {
        (192, 168) => Some(0),
        (10, _) => Some(1),
        (172, 16..=31) => Some(2),
        _ => None,
    }
}

/// Private IPv4 addresses of the network interfaces, the most likely
/// first. Public, loopback and link-local addresses are never offered.
pub fn lan_addresses() -> Vec<IpAddr> {
    let Ok(interfaces) = if_addrs::get_if_addrs() else {
        return Vec::new();
    };
    let mut found: Vec<(u8, Ipv4Addr)> = interfaces
        .into_iter()
        .filter_map(|i| match i.ip() {
            IpAddr::V4(v4) if !v4.is_loopback() => rank(v4).map(|r| (r, v4)),
            _ => None,
        })
        .collect();
    found.sort();
    found.dedup();
    found.into_iter().map(|(_, ip)| IpAddr::V4(ip)).collect()
}

/// Whether an address may be listened on: one of [`lan_addresses`].
pub fn is_lan_address(ip: IpAddr) -> bool {
    lan_addresses().contains(&ip)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_private_addresses_are_ranked() {
        assert_eq!(rank(Ipv4Addr::new(192, 168, 1, 20)), Some(0));
        assert_eq!(rank(Ipv4Addr::new(10, 0, 0, 5)), Some(1));
        assert_eq!(rank(Ipv4Addr::new(172, 20, 0, 1)), Some(2));
        assert_eq!(rank(Ipv4Addr::new(172, 32, 0, 1)), None);
        assert_eq!(rank(Ipv4Addr::new(8, 8, 8, 8)), None);
        assert_eq!(rank(Ipv4Addr::new(169, 254, 1, 1)), None);
        for ip in lan_addresses() {
            assert!(matches!(ip, IpAddr::V4(v4) if rank(v4).is_some()));
        }
    }
}
