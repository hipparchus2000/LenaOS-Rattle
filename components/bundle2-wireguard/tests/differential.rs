// Differential vectors for src/lib.rt (proved round 31).
// Sequential main: global state shared, order matters.
//   { echo 'pub mod bundle2_wireguard {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^#!\[targets|^//!' src/lib.rt | sed -E 's/, Drop\)/)/g; s/Drop, //g; s/\b(BIND_OK|BOUND|CALLER|CALLS|DIRS|ESTABLISHED|FILES|INBOX|IP|LISTENING|NET_CALLS|NET_OK|NOW|PACKETS|PLAYS|POSTS|RESULT|SENT|STATES|WALL)\.lock\(\)/\1.lock().unwrap()/g; s/self\.0\.lock\(\)/self.0.lock().unwrap()/; s/let mut s = STATE\.lock\(\);/let mut s = STATE.lock().unwrap();/; s/\*STATE\.lock\(\) = 0x/\*STATE.lock().unwrap() = 0x/'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bundle2-wireguard && timeout 60 /tmp/diff-bundle2-wireguard
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_wireguard;
use lib::bundle2_wireguard::host;
use lib::bundle2_wireguard::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn main() {

    host::fs::boot_disk::reset(); host::net::reset_all(); host::drivers::timer::reset();
    init();
    check!("off by default", !enabled());
    check!("status line", status_line().contains("wg off") && status_line().contains("51820"));
    check!("tunnel ip default", host::bundle2::fmt_ipv4(tunnel_ip())=="10.99.0.1");
    let mut max=0; let mut window=[0u64;32];
    check!("replay window", replay_check(&mut max,&mut window,10,false) && replay_check(&mut max,&mut window,12,true) && replay_check(&mut max,&mut window,11,true) && !replay_check(&mut max,&mut window,11,true) && !replay_check(&mut max,&mut window,10,true));
    let key=[5u8;32];
    let packet=transport_encrypt(&key,0x1234,7,b"inner-ip-packet");
    check!("transport header", packet[0]==4 && u32::from_le_bytes(packet[4..8].try_into().unwrap())==0x1234 && u64::from_le_bytes(packet[8..16].try_into().unwrap())==7);
    check!("transport padded len", packet.len()==16+16+16);
    let decoded=transport_decrypt(&key,&packet);
    check!("transport roundtrip", matches!(decoded,Some((0x1234,7,ref p)) if p.starts_with(b"inner-ip-packet")));
    check!("transport wrong key none", transport_decrypt(&[6u8;32],&packet).is_none());
    check!("transport bad type none", {let mut p=packet.clone();p[0]=1;transport_decrypt(&key,&p).is_none()});
    check!("transport short none", transport_decrypt(&key,&packet[..20]).is_none());
    check!("handshake garbage none", {let mut ts=[0u8;12]; handshake_respond(&[1u8;32],&[2u8;32],&[3u8;32],&[0u8;32],&mut ts,b"junk").is_none()});
    check!("routes to tunnel default", routes_to_tunnel(host::net::Ipv4Address::new([10,99,0,1])) || !routes_to_tunnel(host::net::Ipv4Address::new([8,8,8,8])));
    check!("send inner no session false", !send_inner(b"\x45\x00\x00\x14\x00\x00\x00\x00\x40\x11\x00\x00\x0a\x63\x00\x02\x0a\x63\x00\x01"));
    handle_command("enable");
    check!("enable refused unready", !enabled());
    handle_command("genkey");
    let cfg=String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
    check!("private key persisted finding", cfg.contains("private_key="));
    handle_command("setpeer notbase64!!");
    handle_command(&format!("setpeer {} 10.99.0.2/32",host::bundle2::b64_encode(&[9u8;32])));
    handle_command("enable");
    check!("enabled after genkey+setpeer", enabled());
    check!("enable binds udp", host::net::udp::bound().contains(&DEFAULT_PORT));
    poll();
    handle_command("status");
    handle_command("disable");
    check!("disabled", !enabled());

    // Full Noise IKpsk2 initiator (adapted from selftest) against
    // handshake_respond, with consistent fake DH/AEAD boundary and
    // real BLAKE2s: protocol logic, not cryptography, is checked.
    {
        use host::crypto::{blake2s, x25519};
        fn wg_hmac(key:&[u8],data:&[u8])->[u8;32]{let mut k=[0u8;64];if key.len()>64{k[..32].copy_from_slice(&blake2s::hash(key));}else{k[..key.len()].copy_from_slice(key);}let mut ipad=[0u8;64];let mut opad=[0u8;64];for i in 0..64{ipad[i]=k[i]^0x36;opad[i]=k[i]^0x5C;}let inner=blake2s::hash_parts(&[&ipad,data]);blake2s::hash_parts(&[&opad,&inner])}
        fn wg_kdf(key:&[u8],data:&[u8],n:usize)->Vec<[u8;32]>{let prk=wg_hmac(key,data);let mut out=Vec::new();let mut prev:Vec<u8>=Vec::new();for i in 1..=n{let mut input=prev.clone();input.push(i as u8);let t=wg_hmac(&prk,&input);out.push(t);prev=t.to_vec();}out}
        fn wg_enc(key:&[u8;32],plain:&[u8],aad:&[u8])->Vec<u8>{let mut ct=plain.to_vec();let tag=host::crypto::chacha20::ChaCha20Poly1305::encrypt_in_place(key,&[0u8;12],aad,&mut ct);ct.extend_from_slice(&tag);ct}
        let (server_priv,server_pub)=x25519::generate_keypair();
        let (client_priv,client_pub)=x25519::generate_keypair();
        let make_init=|ts:[u8;12]|->Vec<u8>{
            let (eph_priv,eph_pub)=x25519::generate_keypair();
            let mut chaining=blake2s::hash(b"Noise_IKpsk2_25519_ChaChaPoly_BLAKE2s");
            let mut hash=blake2s::hash_parts(&[&chaining,b"WireGuard v1 zx2c4 Jason@zx2c4.com"]);
            hash=blake2s::hash_parts(&[&hash,&server_pub]);
            chaining=wg_kdf(&chaining,&eph_pub,1)[0];
            hash=blake2s::hash_parts(&[&hash,&eph_pub]);
            let keys=wg_kdf(&chaining,&x25519::shared_secret(&eph_priv,&server_pub),2);
            chaining=keys[0];
            let enc_static=wg_enc(&keys[1],&client_pub,&hash);
            hash=blake2s::hash_parts(&[&hash,&enc_static]);
            let keys=wg_kdf(&chaining,&x25519::shared_secret(&client_priv,&server_pub),2);
            chaining=keys[0];
            let enc_ts=wg_enc(&keys[1],&ts,&hash);
            let mut msg=Vec::new();
            msg.extend_from_slice(&1u32.to_le_bytes());
            msg.extend_from_slice(&0x11223344u32.to_le_bytes());
            msg.extend_from_slice(&eph_pub);
            msg.extend_from_slice(&enc_static);
            msg.extend_from_slice(&enc_ts);
            let mac_key=blake2s::hash_parts(&[b"mac1----",&server_pub]);
            msg.extend_from_slice(&wg_hmac(&mac_key,&msg)[..16]);
            msg.extend_from_slice(&[0u8;16]);
            msg
        };
        let mut ts=[0u8;12]; ts[0]=0x40; ts[7]=1;
        let initiation=make_init(ts);
        check!("handshake initiation len", initiation.len()==148);
        let mut last_ts=[0u8;12];
        let responded=handshake_respond(&server_priv,&server_pub,&client_pub,&[0u8;32],&mut last_ts,&initiation);
        check!("handshake responded", responded.is_some());
        if let Some((resp,session))=responded {
            check!("handshake response shape", resp.len()==92 && resp[0]==2 && session.peer_index==0x11223344);
            let pkt=transport_encrypt(&session.send_key,0x11223344,0,b"pong-inner");
            check!("session transport decrypt", matches!(transport_decrypt(&session.send_key,&pkt),Some((_,0,ref p)) if p.starts_with(b"pong-inner")));
        }
        let replay=make_init(ts);
        check!("handshake timestamp replay rejected", handshake_respond(&server_priv,&server_pub,&client_pub,&[0u8;32],&mut last_ts,&replay).is_none());
        let mut bad=make_init({let mut t=ts;t[7]=2;t}); bad[120]^=1;
        check!("handshake bad mac1 rejected", handshake_respond(&server_priv,&server_pub,&client_pub,&[0u8;32],&mut last_ts,&bad).is_none());
    }
    // Round 31 bug regressions (mirror LenaOS host test).
    {
        let key=[5u8;32];
        let pkt=transport_encrypt(&key,1,0,b"hello-inner-packet");
        for byte in 1..4 { let mut bad=pkt.clone(); bad[byte]=1;
            check!("transport reserved rejected", transport_decrypt(&key,&bad).is_none()); }
        let limit=u64::MAX-8191;
        for (counter,ok) in [(limit-1,true),(limit,false),(limit+1,false),(u64::MAX,false),(1u64<<63,true)] {
            let p=transport_encrypt(&key,1,counter,b"x");
            check!("transport counter limit", transport_decrypt(&key,&p).is_some()==ok);
        }
        // replay boundaries + seeded model
        let mut max=0u64; let mut window=[0u64;32];
        check!("replay diff boundaries", replay_check(&mut max,&mut window,4096,false)
            && replay_check(&mut max,&mut window,4096-2047,true)
            && !replay_check(&mut max,&mut window,4096-2048,true)
            && !replay_check(&mut max,&mut window,4096-2049,true)
            && replay_check(&mut max,&mut window,4096-1024,true));
        let mut seed=0x123456789abcdef0u64;
        let mut rng=move||{ seed^=seed<<13; seed^=seed>>7; seed^=seed<<17; seed };
        let mut max2=0u64; let mut win2=[0u64;32];
        let mut seen=std::collections::HashSet::new();
        let mut model_max:Option<u64>=None; let mut base=10000u64; let mut model_ok=true;
        for step in 0..4000 {
            if step%97==0 { base+=rng()%3000; }
            let counter=base+(rng()%5000);
            let got=replay_check(&mut max2,&mut win2,counter,model_max.is_some());
            let expect=match model_max{None=>true,Some(m)=>counter>m||(m-counter<2048&&!seen.contains(&counter))};
            if got!=expect { model_ok=false; break; }
            if expect { seen.insert(counter); model_max=Some(model_max.map_or(counter,|m|m.max(counter))); }
        }
        check!("replay seeded model", model_ok);
    }
    {
        // setpeer validation: /33, bad ip, invalid psk rejected whole
        let peer_a=host::bundle2::b64_encode(&[9u8;32]);
        handle_command(&format!("setpeer {} 10.99.0.2/31",peer_a));
        check!("setpeer /31 ok", status_line().contains("allowed=10.99.0.2/31"));
        handle_command(&format!("setpeer {} 10.99.0.2/33",peer_a));
        check!("setpeer /33 rejected", status_line().contains("allowed=10.99.0.2/31"));
        handle_command(&format!("setpeer {} not-an-ip/32",peer_a));
        check!("setpeer bad ip rejected", status_line().contains("allowed=10.99.0.2/31"));
        let peer_b=host::bundle2::b64_encode(&[7u8;32]);
        let cfg_before=String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
        handle_command(&format!("setpeer {} 10.99.0.2/32 notbase64!!",peer_b));
        let cfg_after=String::from_utf8_lossy(&host::fs::boot_disk::snapshot(CONFIG).unwrap()).into_owned();
        check!("setpeer invalid psk rejected whole", cfg_after==cfg_before && !cfg_after.contains(&peer_b));
        check!("setpeer resets last_timestamp", !cfg_after.contains("last_timestamp="));
    }
    {
        // bind failure: enable does not mark listening, retry binds
        handle_command("genkey");
        let peer=host::bundle2::b64_encode(&[9u8;32]);
        handle_command(&format!("setpeer {} 10.99.0.2/32",peer));
        host::net::udp::reset();
        host::net::udp::set_bind_ok(false);
        handle_command("enable");
        check!("bind failure unbound", host::net::udp::bound().is_empty());
        host::net::udp::set_bind_ok(true);
        handle_command("enable");
        check!("enable retries bind", host::net::udp::bound().contains(&DEFAULT_PORT));
        handle_command("disable");
    }
    handle_command("bogus");

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
