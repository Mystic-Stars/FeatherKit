//! IPv4 and IPv6 CIDR subnet calculator, containment tester, and subnet splitter.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::{CoreError, CoreResult};

/// Maximum number of child subnets returned by [`split_subnets`] to keep UI tables responsive.
pub const MAX_SPLIT_SUBNETS: usize = 64;

/// High-level IP address classification tag (localized by the UI).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpClass {
    Loopback,
    Private,
    LinkLocal,
    Cgnat,
    Documentation,
    Multicast,
    Broadcast,
    Unspecified,
    UniqueLocal,
    Public,
}

/// Complete subnet calculation result for an IPv4 or IPv6 CIDR block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CidrInfo {
    pub is_ipv6: bool,
    pub input_ip: IpAddr,
    pub prefix: u8,
    pub max_prefix: u8,
    pub canonical_cidr: String,
    pub network: IpAddr,
    pub broadcast: Option<Ipv4Addr>,
    pub first_usable: IpAddr,
    pub last_usable: IpAddr,
    pub netmask: String,
    pub wildcard: Option<String>,
    pub total_addresses: String,
    pub usable_hosts: String,
    pub binary_ip: Option<String>,
    pub binary_mask: Option<String>,
    pub ip_integer: String,
    pub class: IpClass,
}

/// One row generated when splitting a CIDR block into smaller subnets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubnetRow {
    pub index: usize,
    pub cidr: String,
    pub network: String,
    pub range: String,
    pub broadcast: String,
}

/// Parses an IPv4/IPv6 CIDR, `IP MASK`, or bare IP address into [`CidrInfo`].
pub fn parse_cidr(input: &str) -> CoreResult<CidrInfo> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(CoreError::invalid_input("CIDR or IP address is empty"));
    }

    if let Some((ip_part, prefix_part)) = trimmed.split_once('/') {
        let ip: IpAddr = ip_part
            .trim()
            .parse()
            .map_err(|_| CoreError::invalid_input(format!("Invalid IP address: {ip_part}")))?;
        let prefix: u8 = prefix_part.trim().parse().map_err(|_| {
            CoreError::invalid_input(format!("Invalid prefix length: {prefix_part}"))
        })?;
        return build_cidr_info(ip, prefix);
    }

    // Support space-separated IPv4 + dotted subnet mask (e.g. `192.168.1.10 255.255.255.0`).
    let mut parts = trimmed.split_whitespace();
    if let (Some(first), Some(second), None) = (parts.next(), parts.next(), parts.next()) {
        let ip: Ipv4Addr = first
            .parse()
            .map_err(|_| CoreError::invalid_input(format!("Invalid IPv4 address: {first}")))?;
        let mask: Ipv4Addr = second
            .parse()
            .map_err(|_| CoreError::invalid_input(format!("Invalid subnet mask: {second}")))?;
        let prefix = ipv4_mask_to_prefix(mask)?;
        return build_cidr_info(IpAddr::V4(ip), prefix);
    }

    let ip: IpAddr = trimmed
        .parse()
        .map_err(|_| CoreError::invalid_input(format!("Invalid IP or CIDR: {trimmed}")))?;
    let default_prefix = match ip {
        IpAddr::V4(_) => 32,
        IpAddr::V6(_) => 128,
    };
    build_cidr_info(ip, default_prefix)
}

/// Checks whether `candidate_ip` falls inside the subnet described by `cidr`.
pub fn cidr_contains(cidr: &CidrInfo, candidate_ip: &str) -> CoreResult<bool> {
    let ip: IpAddr = candidate_ip
        .trim()
        .parse()
        .map_err(|_| CoreError::invalid_input("Invalid test IP address"))?;
    match (cidr.network, ip) {
        (IpAddr::V4(net), IpAddr::V4(test)) => {
            let mask = ipv4_mask_u32(cidr.prefix);
            Ok((u32::from(test) & mask) == u32::from(net))
        }
        (IpAddr::V6(net), IpAddr::V6(test)) => {
            let mask = ipv6_mask_u128(cidr.prefix);
            Ok((u128::from(test) & mask) == u128::from(net))
        }
        _ => Ok(false),
    }
}

/// Splits `cidr` into smaller subnets of `new_prefix`, returning `(rows, total_subnet_count)`.
pub fn split_subnets(cidr: &CidrInfo, new_prefix: u8) -> CoreResult<(Vec<SubnetRow>, String)> {
    if new_prefix <= cidr.prefix || new_prefix > cidr.max_prefix {
        return Err(CoreError::invalid_input(format!(
            "Target prefix must be between /{} and /{}",
            cidr.prefix + 1,
            cidr.max_prefix
        )));
    }

    let bits = u32::from(new_prefix - cidr.prefix);
    let total_str = format_power_of_two(bits);
    let count = if bits >= 64 {
        MAX_SPLIT_SUBNETS
    } else {
        (1u64 << bits).min(MAX_SPLIT_SUBNETS as u64) as usize
    };

    let mut rows = Vec::with_capacity(count);
    match cidr.network {
        IpAddr::V4(base) => {
            let base_u32 = u32::from(base);
            let step: u64 = 1u64 << (32 - new_prefix);
            for i in 0..count {
                let net_u32 = (u64::from(base_u32) + (i as u64) * step) as u32;
                let sub = build_ipv4_info(Ipv4Addr::from(net_u32), new_prefix);
                let broadcast = sub
                    .broadcast
                    .map(|b| b.to_string())
                    .unwrap_or_else(|| "—".to_owned());
                rows.push(SubnetRow {
                    index: i + 1,
                    cidr: sub.canonical_cidr,
                    network: sub.network.to_string(),
                    range: format!("{} – {}", sub.first_usable, sub.last_usable),
                    broadcast,
                });
            }
        }
        IpAddr::V6(base) => {
            let base_u128 = u128::from(base);
            let shift = 128 - new_prefix;
            let step: u128 = if shift == 128 { 0 } else { 1u128 << shift };
            for i in 0..count {
                let net_u128 = base_u128.wrapping_add((i as u128).wrapping_mul(step));
                let sub = build_ipv6_info(Ipv6Addr::from(net_u128), new_prefix);
                rows.push(SubnetRow {
                    index: i + 1,
                    cidr: sub.canonical_cidr,
                    network: sub.network.to_string(),
                    range: format!("{} – {}", sub.first_usable, sub.last_usable),
                    broadcast: "—".to_owned(),
                });
            }
        }
    }

    Ok((rows, total_str))
}

fn build_cidr_info(ip: IpAddr, prefix: u8) -> CoreResult<CidrInfo> {
    match ip {
        IpAddr::V4(v4) => {
            if prefix > 32 {
                return Err(CoreError::invalid_input(
                    "IPv4 prefix length must be between 0 and 32",
                ));
            }
            Ok(build_ipv4_info(v4, prefix))
        }
        IpAddr::V6(v6) => {
            if prefix > 128 {
                return Err(CoreError::invalid_input(
                    "IPv6 prefix length must be between 0 and 128",
                ));
            }
            Ok(build_ipv6_info(v6, prefix))
        }
    }
}

fn build_ipv4_info(ip: Ipv4Addr, prefix: u8) -> CidrInfo {
    let ip_u32 = u32::from(ip);
    let mask_u32 = ipv4_mask_u32(prefix);
    let wild_u32 = !mask_u32;
    let net_u32 = ip_u32 & mask_u32;
    let bcast_u32 = net_u32 | wild_u32;

    let total: u64 = 1u64 << (32 - prefix);
    let (first_u32, last_u32, usable) = match prefix {
        32 => (net_u32, net_u32, 1u64),
        31 => (net_u32, bcast_u32, 2u64), // RFC 3021 point-to-point
        _ => (net_u32 + 1, bcast_u32 - 1, total - 2),
    };

    let network = Ipv4Addr::from(net_u32);
    let broadcast = Ipv4Addr::from(bcast_u32);
    let mask = Ipv4Addr::from(mask_u32);
    let wildcard = Ipv4Addr::from(wild_u32);

    CidrInfo {
        is_ipv6: false,
        input_ip: IpAddr::V4(ip),
        prefix,
        max_prefix: 32,
        canonical_cidr: format!("{network}/{prefix}"),
        network: IpAddr::V4(network),
        broadcast: Some(broadcast),
        first_usable: IpAddr::V4(Ipv4Addr::from(first_u32)),
        last_usable: IpAddr::V4(Ipv4Addr::from(last_u32)),
        netmask: mask.to_string(),
        wildcard: Some(wildcard.to_string()),
        total_addresses: format_u128_grouped(u128::from(total)),
        usable_hosts: format_u128_grouped(u128::from(usable)),
        binary_ip: Some(format_ipv4_binary(ip)),
        binary_mask: Some(format_ipv4_binary(mask)),
        ip_integer: ip_u32.to_string(),
        class: classify_ipv4(ip),
    }
}

fn build_ipv6_info(ip: Ipv6Addr, prefix: u8) -> CidrInfo {
    let ip_u128 = u128::from(ip);
    let mask_u128 = ipv6_mask_u128(prefix);
    let net_u128 = ip_u128 & mask_u128;
    let last_u128 = net_u128 | !mask_u128;
    let host_bits = u32::from(128 - prefix);

    let network = Ipv6Addr::from(net_u128);
    let last = Ipv6Addr::from(last_u128);
    let total_str = format_power_of_two(host_bits);

    CidrInfo {
        is_ipv6: true,
        input_ip: IpAddr::V6(ip),
        prefix,
        max_prefix: 128,
        canonical_cidr: format!("{network}/{prefix}"),
        network: IpAddr::V6(network),
        broadcast: None,
        first_usable: IpAddr::V6(network),
        last_usable: IpAddr::V6(last),
        netmask: Ipv6Addr::from(mask_u128).to_string(),
        wildcard: Some(Ipv6Addr::from(!mask_u128).to_string()),
        total_addresses: total_str.clone(),
        usable_hosts: total_str,
        binary_ip: None,
        binary_mask: None,
        ip_integer: ip_u128.to_string(),
        class: classify_ipv6(ip),
    }
}

fn ipv4_mask_u32(prefix: u8) -> u32 {
    if prefix == 0 {
        0
    } else {
        !0u32 << (32 - prefix)
    }
}

fn ipv6_mask_u128(prefix: u8) -> u128 {
    if prefix == 0 {
        0
    } else {
        !0u128 << (128 - prefix)
    }
}

fn ipv4_mask_to_prefix(mask: Ipv4Addr) -> CoreResult<u8> {
    let bits = u32::from(mask);
    let ones = bits.leading_ones() as u8;
    if bits != ipv4_mask_u32(ones) {
        return Err(CoreError::invalid_input(format!(
            "Non-contiguous subnet mask: {mask}"
        )));
    }
    Ok(ones)
}

fn format_ipv4_binary(ip: Ipv4Addr) -> String {
    let [a, b, c, d] = ip.octets();
    format!("{a:08b}.{b:08b}.{c:08b}.{d:08b}")
}

fn format_u128_grouped(n: u128) -> String {
    let digits = n.to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn format_power_of_two(exp: u32) -> String {
    if exp < 64 {
        format_u128_grouped(1u128 << exp)
    } else if exp < 128 {
        format!("2^{exp} ({})", format_u128_grouped(1u128 << exp))
    } else {
        "2^128".to_owned()
    }
}

fn classify_ipv4(ip: Ipv4Addr) -> IpClass {
    let [a, b, c, _] = ip.octets();
    if ip.is_unspecified() {
        IpClass::Unspecified
    } else if ip.is_loopback() {
        IpClass::Loopback
    } else if ip.is_private() {
        IpClass::Private
    } else if ip.is_link_local() {
        IpClass::LinkLocal
    } else if a == 100 && (64..=127).contains(&b) {
        IpClass::Cgnat
    } else if (a == 192 && b == 0 && c == 2)
        || (a == 198 && b == 51 && c == 100)
        || (a == 203 && b == 0 && c == 113)
    {
        IpClass::Documentation
    } else if ip.is_broadcast() {
        IpClass::Broadcast
    } else if ip.is_multicast() {
        IpClass::Multicast
    } else {
        IpClass::Public
    }
}

fn classify_ipv6(ip: Ipv6Addr) -> IpClass {
    let segs = ip.segments();
    if ip.is_unspecified() {
        IpClass::Unspecified
    } else if ip.is_loopback() {
        IpClass::Loopback
    } else if ip.is_multicast() {
        IpClass::Multicast
    } else if (segs[0] & 0xfe00) == 0xfc00 {
        IpClass::UniqueLocal
    } else if (segs[0] & 0xffc0) == 0xfe80 {
        IpClass::LinkLocal
    } else if segs[0] == 0x2001 && segs[1] == 0x0db8 {
        IpClass::Documentation
    } else {
        IpClass::Public
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv4_slash_24_and_mask_notation() {
        let info = parse_cidr("192.168.10.42/24").unwrap();
        assert!(!info.is_ipv6);
        assert_eq!(info.canonical_cidr, "192.168.10.0/24");
        assert_eq!(info.netmask, "255.255.255.0");
        assert_eq!(info.wildcard.as_deref(), Some("0.0.0.255"));
        assert_eq!(info.broadcast, Some(Ipv4Addr::new(192, 168, 10, 255)));
        assert_eq!(
            info.first_usable,
            IpAddr::V4(Ipv4Addr::new(192, 168, 10, 1))
        );
        assert_eq!(
            info.last_usable,
            IpAddr::V4(Ipv4Addr::new(192, 168, 10, 254))
        );
        assert_eq!(info.usable_hosts, "254");
        assert_eq!(info.class, IpClass::Private);

        let by_mask = parse_cidr("192.168.10.42 255.255.255.0").unwrap();
        assert_eq!(by_mask.canonical_cidr, info.canonical_cidr);

        assert!(cidr_contains(&info, "192.168.10.199").unwrap());
        assert!(!cidr_contains(&info, "192.168.11.1").unwrap());
    }

    #[test]
    fn ipv4_edge_prefixes_and_split() {
        let p31 = parse_cidr("10.0.0.1/31").unwrap();
        assert_eq!(p31.usable_hosts, "2");
        assert_eq!(p31.first_usable, IpAddr::V4(Ipv4Addr::new(10, 0, 0, 0)));
        assert_eq!(p31.last_usable, IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)));

        let p32 = parse_cidr("8.8.8.8").unwrap();
        assert_eq!(p32.prefix, 32);
        assert_eq!(p32.class, IpClass::Public);

        let p24 = parse_cidr("10.1.0.0/24").unwrap();
        let (rows, total) = split_subnets(&p24, 26).unwrap();
        assert_eq!(total, "4");
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].cidr, "10.1.0.0/26");
        assert_eq!(rows[3].cidr, "10.1.0.192/26");
    }

    #[test]
    fn ipv6_cidr_and_invalid_inputs() {
        let v6 = parse_cidr("2001:db8::abcd/64").unwrap();
        assert!(v6.is_ipv6);
        assert_eq!(v6.canonical_cidr, "2001:db8::/64");
        assert_eq!(v6.class, IpClass::Documentation);
        assert!(cidr_contains(&v6, "2001:db8::1").unwrap());
        assert!(!cidr_contains(&v6, "2001:db8:1::1").unwrap());

        assert!(parse_cidr("192.168.1.1/33").is_err());
        assert!(parse_cidr("192.168.1.1 255.0.255.0").is_err());
        assert!(parse_cidr("not-an-ip").is_err());
    }
}
