//! Le porte TCP su cui qualche programma di questo computer è in ascolto, lette dal sistema senza fare tentativi.
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

/// Indirizzi da provare. Restano fuori le porte di sistema (sotto la 1024, tranne la 80) e quelle che Windows assegna a caso.
pub fn aperte() -> Vec<SocketAddr> {
    da_provare(ascolti())
}
fn da_provare(v: Vec<SocketAddr>) -> Vec<SocketAddr> {
    let mut r: Vec<SocketAddr> = vec![];
    for a in v.into_iter().filter(|a| a.port() == 80 || (1024..49152).contains(&a.port())) {
        // Chi ascolta ovunque risponde anche a 127.0.0.1; chi ascolta su un solo indirizzo, solo a quello
        let ip: &[IpAddr] = match a.ip() {
            i if i == IpAddr::V6(Ipv6Addr::UNSPECIFIED) => &[IpAddr::V4(Ipv4Addr::LOCALHOST), IpAddr::V6(Ipv6Addr::LOCALHOST)],
            i if i.is_unspecified() || (i.is_ipv4() && i.is_loopback()) => &[IpAddr::V4(Ipv4Addr::LOCALHOST)],
            IpAddr::V6(i) if i.is_unicast_link_local() => continue,
            i => &[i],
        };
        for i in ip {
            let s = SocketAddr::new(*i, a.port());
            if !r.contains(&s) {
                r.push(s);
            }
        }
    }
    r
}

#[cfg(windows)]
fn ascolti() -> Vec<SocketAddr> {
    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetExtendedTcpTable(tabella: *mut u32, byte: *mut u32, ordine: i32, famiglia: u32, classe: i32, riservato: u32) -> u32;
    }
    const SOLO_ASCOLTI: i32 = 3; // TCP_TABLE_OWNER_PID_LISTENER
    let leggi = |famiglia: u32| -> Vec<u32> {
        let mut n = 0u32;
        unsafe { GetExtendedTcpTable(std::ptr::null_mut(), &mut n, 0, famiglia, SOLO_ASCOLTI, 0) };
        for _ in 0..4 {
            n += 4096; // tra una chiamata e l'altra la tabella può crescere
            let mut b = vec![0u32; n as usize / 4 + 1];
            // SAFETY: b è allineato a u32 e lungo almeno n byte
            if unsafe { GetExtendedTcpTable(b.as_mut_ptr(), &mut n, 0, famiglia, SOLO_ASCOLTI, 0) } == 0 {
                return b;
            }
        }
        vec![0]
    };
    let porta = |x: u32| u16::from_be(x as u16);
    // Righe da 6 parole: stato, indirizzo, porta, altro indirizzo, altra porta, processo
    let v4 = leggi(2);
    let mut r: Vec<SocketAddr> = v4[1..].chunks_exact(6).take(v4[0] as usize).map(|c| SocketAddr::new(Ipv4Addr::from(c[1].to_ne_bytes()).into(), porta(c[2]))).collect();
    // Righe da 14 parole: indirizzo (4), zona, porta, altro indirizzo (4), zona, porta, stato, processo
    let v6 = leggi(23);
    r.extend(v6[1..].chunks_exact(14).take(v6[0] as usize).map(|c| {
        let mut b = [0u8; 16];
        c[..4].iter().enumerate().for_each(|(i, x)| b[i * 4..i * 4 + 4].copy_from_slice(&x.to_ne_bytes()));
        SocketAddr::new(Ipv6Addr::from(b).into(), porta(c[5]))
    }));
    r
}

#[cfg(not(windows))]
fn ascolti() -> Vec<SocketAddr> {
    let mut r = vec![];
    for f in ["/proc/net/tcp", "/proc/net/tcp6"] {
        for l in std::fs::read_to_string(f).unwrap_or_default().lines().skip(1) {
            let c: Vec<&str> = l.split_whitespace().collect();
            let Some((ip, p)) = c.get(1).and_then(|a| a.split_once(':')).filter(|_| c.get(3) == Some(&"0A")) else { continue };
            let b: Vec<u8> = (0..ip.len() / 8).filter_map(|i| u32::from_str_radix(&ip[i * 8..i * 8 + 8], 16).ok()).flat_map(u32::to_ne_bytes).collect();
            let ip = match b.len() {
                4 => IpAddr::from(<[u8; 4]>::try_from(b).unwrap()),
                16 => IpAddr::from(<[u8; 16]>::try_from(b).unwrap()),
                _ => continue,
            };
            r.extend(u16::from_str_radix(p, 16).ok().map(|p| SocketAddr::new(ip, p)));
        }
    }
    r
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn vede_una_porta_aperta() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        assert!(ascolti().contains(&l.local_addr().unwrap()));
    }
    #[test]
    fn indirizzi_da_provare() {
        let v = ["0.0.0.0:8095", "127.0.0.1:8095", "[::]:9000", "192.168.1.5:7000", "0.0.0.0:445", "127.0.0.1:50123", "[fe80::1]:7001"].map(|x| x.parse().unwrap()).to_vec();
        let r: Vec<String> = da_provare(v).iter().map(|x| x.to_string()).collect();
        assert_eq!(r, ["127.0.0.1:8095", "127.0.0.1:9000", "[::1]:9000", "192.168.1.5:7000"]);
    }
}
