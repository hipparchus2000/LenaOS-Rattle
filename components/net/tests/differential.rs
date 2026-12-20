// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global interface registry/config shared.
//   { echo 'pub mod net {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-net && timeout 60 /tmp/diff-net
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::net;
use lib::net::host;
use lib::net::*;
use std::sync::Mutex;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }

struct FakeIface {
    name: &'static str, mac: [u8; 6], up: bool,
    rx: Mutex<Vec<Vec<u8>>>, tx: Mutex<Vec<Vec<u8>>>,
}
impl NetworkInterface for FakeIface {
    fn name(&self) -> &str { self.name }
    fn mac_address(&self) -> MacAddress { MacAddress::new(self.mac) }
    fn mtu(&self) -> usize { 1500 }
    fn send(&self, data: &[u8]) -> Result<usize, NetError> {
        self.tx.lock().unwrap().push(data.to_vec());
        Ok(data.len())
    }
    fn receive(&self, buf: &mut [u8]) -> Result<usize, NetError> {
        let mut rx = self.rx.lock().unwrap();
        if rx.is_empty() { return Err(NetError::Timeout); }
        let frame = rx.remove(0);
        let n = buf.len().min(frame.len());
        buf[..n].copy_from_slice(&frame[..n]);
        Ok(n)
    }
    fn is_link_up(&self) -> bool { self.up }
}
fn frame(ethertype: u16, payload: &[u8]) -> Vec<u8> {
    let mut f = vec![0xAA; 6];
    f.extend_from_slice(&[0x11, 0x22, 0x33, 0x44, 0x55, 0x66]);
    f.extend_from_slice(&ethertype.to_be_bytes());
    f.extend_from_slice(payload);
    f
}

fn main() {
    let mac = MacAddress::new([0xDE, 0xAD, 0xBE, 0xEF, 0x00, 0x01]);
    check!("mac format", &mac.format() == b"DE:AD:BE:EF:00:01");
    check!("mac broadcast", MacAddress::broadcast().is_broadcast() && !mac.is_broadcast());
    let ip = Ipv4Address::from_octets(192, 168, 1, 20);
    check!("ipv4 u32", ip.as_u32() == 0xC0A80114);
    check!("ipv4 bytes", ip.as_bytes() == &[192, 168, 1, 20]);
    // Finding: format zero-pads with NUL bytes to 15.
    let f = Ipv4Address::from_octets(1, 2, 3, 4).format();
    check!("ipv4 format nul pad finding", &f[..7] == b"1.2.3.4" && f[7..].iter().all(|&b| b == 0));
    let f2 = Ipv4Address::from_octets(255, 255, 255, 255).format();
    check!("ipv4 format full", &f2 == b"255.255.255.255");
    check!("subnet", ip.in_same_subnet(
        Ipv4Address::from_octets(192, 168, 1, 99),
        Ipv4Address::from_octets(255, 255, 255, 0)));
    check!("not subnet", !ip.in_same_subnet(
        Ipv4Address::from_octets(192, 168, 2, 20),
        Ipv4Address::from_octets(255, 255, 255, 0)));
    check!("loopback/broadcast/unspec",
        Ipv4Address::loopback().as_bytes() == &[127, 0, 0, 1]
        && Ipv4Address::broadcast().as_bytes() == &[255; 4]
        && Ipv4Address::unspecified().as_u32() == 0);
    check!("port", Port::new(443).as_u16() == 443);
    let sa = SocketAddr::new_v4(ip, Port::new(80));
    check!("sockaddr", sa.port.as_u16() == 80 && sa.ip == IpAddress::V4(ip));
    check!("ethertype", EtherType::from_u16(0x0800) == Some(EtherType::Ipv4)
        && EtherType::from_u16(0x86DD) == Some(EtherType::Ipv6)
        && EtherType::from_u16(0x1234).is_none());
    check!("ipprotocol", IpProtocol::from_u8(6) == Some(IpProtocol::Tcp)
        && IpProtocol::from_u8(17) == Some(IpProtocol::Udp)
        && IpProtocol::from_u8(1) == Some(IpProtocol::Icmp)
        && IpProtocol::from_u8(99).is_none());

    host::drivers::reset(); host::dhcp::reset();
    host::ip::reset(); host::arp::reset();
    host::tcp::reset(); host::udp::reset();
    check!("no interfaces", interface_count() == 0 && default_interface().is_none()
        && default_mac().is_none());
    init();
    check!("init drivers", host::drivers::inits() == 1);
    check!("send no device", send_packet(0, b"x").err() == Some(NetError::NoDevice));
    let mut buf = [0u8; 64];
    check!("recv no device", receive_packet(0, &mut buf).err() == Some(NetError::NoDevice));

    register_interface(Box::new(FakeIface {
        name: "eth0", mac: [0x52, 0x54, 0, 0x12, 0x34, 0x56], up: true,
        rx: Mutex::new(vec![
            frame(0x0800, b"ipv4-payload"),
            frame(0x0806, b"arp-payload"),
            frame(0x86DD, b"ipv6-dropped"),
            frame(0x1234, b"unknown-dropped"),
            vec![1, 2, 3],
        ]),
        tx: Mutex::new(Vec::new()),
    }));
    check!("one interface default", interface_count() == 1
        && default_interface() == Some(0));
    check!("default mac", default_mac().map(|m| *m.as_bytes())
        == Some([0x52, 0x54, 0, 0x12, 0x34, 0x56]));
    register_interface(Box::new(FakeIface {
        name: "eth1", mac: [1, 2, 3, 4, 5, 6], up: false,
        rx: Mutex::new(Vec::new()), tx: Mutex::new(Vec::new()),
    }));
    check!("second not default", interface_count() == 2
        && default_interface() == Some(0));
    print_interfaces();
    debug_interfaces();

    check!("send ok", send_packet(1, b"hello") == Ok(5));
    let processed = poll();
    check!("poll processed 5", processed == 5);
    check!("dhcp ticked", host::dhcp::ticks() == 1);
    check!("ipv4 dispatched", host::ip::packets() == vec![b"ipv4-payload".to_vec()]);
    check!("arp dispatched src mac", host::arp::packets()
        == vec![([0x11, 0x22, 0x33, 0x44, 0x55, 0x66], b"arp-payload".to_vec())]);
    check!("poll empty", poll() == 0);
    check!("in_packet flag cleared",
        !IN_PACKET_PROCESSING.load(std::sync::atomic::Ordering::SeqCst));

    // Direct dispatch: short frame ignored, dst MAC ignored (finding:
    // frame addressed to AA:AA:... was accepted above).
    process_packet(&[0u8; 13]);
    check!("short frame ignored", host::ip::packets().len() == 1);
    process_packet(&frame(0x0800, b"second"));
    check!("direct ipv4", host::ip::packets().len() == 2);

    check!("config empty", !get_config().is_configured());
    set_config(NetworkConfig {
        ip, netmask: Ipv4Address::from_octets(255, 255, 255, 0),
        gateway: Ipv4Address::from_octets(192, 168, 1, 1),
        dns: Ipv4Address::from_octets(8, 8, 8, 8),
        dns2: Ipv4Address::from_octets(8, 8, 4, 4),
    });
    let cfg = get_config();
    check!("config set", cfg.is_configured() && cfg.ip == ip
        && cfg.dns.as_bytes() == &[8, 8, 8, 8]);
    // Finding: is_configured looks only at ip.
    set_config(NetworkConfig { ip, ..NetworkConfig::empty() });
    check!("configured ip only finding", get_config().is_configured());
    print_stats();
    check!("stats edges", host::tcp::prints() == 1 && host::udp::prints() == 1);

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
