//! Privacy: the programs that see your questions, code and pictures may only talk
//! to this computer. A connection to another one ends the program at once.
//!
//! It looks at the open connections about once a second. That finds a program that
//! stays in contact with a server, and can miss a connection of a few milliseconds.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub const NAME: &str = "network";

/// One TCP connection: this side, and the other side unless it only waits for calls.
pub type Connection = (IpAddr, Option<IpAddr>);

fn local(a: &IpAddr) -> bool { match a { IpAddr::V4(a) => a.is_loopback(), IpAddr::V6(a) => a.is_loopback() || a.to_ipv4_mapped().is_some_and(|a| a.is_loopback()) } }

/// True when a program talks to another computer, or lets other computers call it.
pub fn leaves(all: &[Connection]) -> bool { all.iter().any(|(here, there)| !local(there.as_ref().unwrap_or(here))) }

/// Reads `/proc/net/tcp` and `/proc/net/tcp6`, for the sockets of one program.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn from_proc(table: &str, sockets: &[String]) -> Vec<Connection> {
    let ip = |s: &str| -> Option<IpAddr> {
        let hex = s.split(':').next()?;
        let words: Vec<u32> = (0..hex.len() / 8).map(|i| u32::from_str_radix(&hex[i * 8..i * 8 + 8], 16).ok()).collect::<Option<_>>()?;
        // Every group of four bytes is written in the order of the processor.
        let b: Vec<u8> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
        match b.len() { 4 => Some(Ipv4Addr::new(b[0], b[1], b[2], b[3]).into()), 16 => Some(Ipv6Addr::from(<[u8; 16]>::try_from(b).ok()?).into()), _ => None }
    };
    table.lines().skip(1).filter_map(|l| {
        let f: Vec<&str> = l.split_whitespace().collect();
        if !sockets.iter().any(|s| s == f.get(9).unwrap_or(&"")) { return None; }
        Some((ip(f[1])?, if f[3] == "0A" { None } else { Some(ip(f[2])?) }))
    }).collect()
}

/// Reads what `lsof -nP -iTCP -Fn` prints: `n127.0.0.1:80` or `n10.0.0.2:5->1.2.3.4:443`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn from_lsof(text: &str) -> Vec<Connection> {
    let ip = |s: &str| -> Option<IpAddr> {
        let host = s.rsplit_once(':')?.0.trim_matches(['[', ']']);
        if host == "*" { Some(Ipv4Addr::UNSPECIFIED.into()) } else { host.parse().ok() }
    };
    text.lines().filter_map(|l| l.strip_prefix('n')).filter_map(|l| match l.split_once("->") { Some((a, b)) => Some((ip(a)?, Some(ip(b)?))), None => Some((ip(l)?, None)) }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c(here: &str, there: Option<&str>) -> Connection { (here.parse().unwrap(), there.map(|t| t.parse().unwrap())) }

    #[test] fn only_this_computer_is_allowed() {
        assert!(!leaves(&[]));
        assert!(!leaves(&[c("127.0.0.1", None), c("127.0.0.1", Some("127.0.0.1")), c("::1", Some("::1")), c("::ffff:127.0.0.1", None)]));
        assert!(leaves(&[c("127.0.0.1", None), c("192.168.1.5", Some("93.184.216.34"))]));
        assert!(leaves(&[c("192.168.1.5", Some("192.168.1.9"))]));
        assert!(leaves(&[c("0.0.0.0", None)]));
        assert!(leaves(&[c("::", None)]));
    }
    #[test] fn linux_tables_are_read() {
        let t = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 111 1\n   1: 0501A8C0:D2F0 22D8B85D:01BB 01 00000000:00000000 00:00000000 00000000  1000        0 222 1\n";
        assert!(!leaves(&from_proc(t, &["111".into()])));
        assert_eq!(from_proc(t, &["222".into()]), [c("192.168.1.5", Some("93.184.216.34"))]);
        assert!(from_proc(t, &["333".into()]).is_empty());
        let six = "head\n 0: 00000000000000000000000001000000:1F90 00000000000000000000000000000000:0000 0A 0:0 0:0 0 0 0 7 1\n";
        assert_eq!(from_proc(six, &["7".into()]), [c("::1", None)]);
    }
    #[test] fn mac_lists_are_read() {
        assert!(!leaves(&from_lsof("p12\nf3\nn127.0.0.1:8080\nn127.0.0.1:8080->127.0.0.1:5000\nn[::1]:80\n")));
        assert!(leaves(&from_lsof("p12\nn10.0.0.2:5000->1.2.3.4:443\n")));
        assert!(leaves(&from_lsof("p12\nn*:8080\n")));
    }
}
