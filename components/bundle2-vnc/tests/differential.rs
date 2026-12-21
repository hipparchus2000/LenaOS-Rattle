// Differential vectors for src/lib.rt. Round 35 local prep
// (21 Dec 2026), not yet proved on the VM. Sequential
// main: global state + host edges shared, order matters.
// Pre-fix this suite's LenaOS twin
// (tests/rattle_round35_vnc_host_test.rs in lenaos-bugfix)
// ran 87 pass / 24 fail; every failure was a bug fixed
// this round on both sides (lockout/config revalidation,
// session revocation, modifier aliasing, version parse,
// pixel-format depth, tile/build/commit overflow+short
// slices, framebuffer cap, empty-rect update).
//   { echo 'pub mod bundle2_vnc {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' | sed -E -e 's/(self\.0|FILES|CALLER|IP|ESTABLISHED|INBOX|SENT|STATES|LISTENING|NET_OK|NET_CALLS|RNG_STATE|CLIPBOARD|NOW|MOUSE|KEYS|WHEELS)\.lock\(\)/\1.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-bundle2-vnc && timeout 60 /tmp/diff-bundle2-vnc
// Delete tests/lib.rs afterwards.
// Boundary method (Jeff): limit-1/limit/limit+1, ~3
// seeded-random in range, 2 above, 2 below, storage-type
// extremes + halfway (u8 bpp/depth/shift, u16 coords/
// counts, u32 keysym/rect/length, u64 timer).
#[path = "lib.rs"]
mod lib;
pub use lib::bundle2_vnc;
use lib::bundle2_vnc::host;
use lib::bundle2_vnc::*;
use host::drivers::input;
use host::net::tcp;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
}

fn reset_all(now: u64) {
    handle_command("disable");
    handle_command("password clear");
    handle_command("none off");
    handle_command("kick");
    host::fs::boot_disk::reset();
    host::net::reset_all();
    host::drivers::timer::set_ms(now);
    host::drivers::vesa::set_size(128, 64);
    host::platform::reset_clipboard();
    input::reset();
    host::desktop::ui::reset();
    host::crypto::rng::reset();
}

fn to_auth(seq: u32) -> Vec<u8> {
    tcp::inject(PORT, seq, b"RFB 003.008\n");
    poll();
    tcp::feed(seq, &[19]);
    poll();
    tcp::feed(seq, &[0, 2]);
    poll();
    tcp::clear_sent();
    tcp::feed(seq, &261u32.to_be_bytes());
    poll();
    let sent = tcp::sent_to(seq);
    sent.get(1..17).map(|s| s.to_vec()).unwrap_or_default()
}

fn auth_reply(challenge: &[u8], password: &[u8]) -> Vec<u8> {
    let key = vnc_key(password);
    let mut out = Vec::new();
    for half in 0..2 {
        let block: [u8; 8] = challenge[half * 8..half * 8 + 8].try_into().unwrap();
        out.extend_from_slice(&des_encrypt_block(&key, &block));
    }
    out
}

fn to_active_none(seq: u32) {
    tcp::inject(PORT, seq, b"RFB 003.008\n");
    poll();
    tcp::feed(seq, &[19]);
    poll();
    tcp::feed(seq, &[0, 2]);
    poll();
    tcp::feed(seq, &260u32.to_be_bytes());
    poll();
    tcp::feed(seq, &[1]);
    poll();
}

fn key_event(down: bool, keysym: u32) -> Vec<u8> {
    let mut m = vec![4u8, down as u8, 0, 0];
    m.extend_from_slice(&keysym.to_be_bytes());
    m
}

fn fmt_bytes(bpp: u8, depth: u8, true_colour: u8,
             rmax: u16, gmax: u16, bmax: u16,
             rs: u8, gs: u8, bs: u8) -> Vec<u8> {
    let mut b = vec![bpp, depth, 0, true_colour];
    b.extend_from_slice(&rmax.to_be_bytes());
    b.extend_from_slice(&gmax.to_be_bytes());
    b.extend_from_slice(&bmax.to_be_bytes());
    b.extend_from_slice(&[rs, gs, bs, 0, 0, 0]);
    b
}

fn main() {
    let mut rng = Rng(0x35_564e_4300_0001);

    // ---- original slice-B checks ----
    reset_all(0);
    check!("off by default", !enabled());
    check!("status line", status_line().contains("5900"));
    init();
    check!("init stays off no auth", !enabled());
    handle_command("enable");
    check!("enable refused no auth", !enabled());
    handle_command("password hunter2x");
    handle_command("enable");
    check!("enable with password", enabled());
    check!("enable listens 5900", tcp::listening().contains(&PORT));
    handle_command("status");
    handle_command("fingerprint");
    handle_command("kick");
    handle_command("disable");
    check!("disable", !enabled());
    handle_command("password clear");
    handle_command("none on");
    handle_command("enable");
    check!("enable none-auth explicit", enabled());
    handle_command("disable");
    handle_command("none off");
    handle_command("gencert");
    poll();
    handle_command("bogus");

    // ---- pure functions ----
    let cipher = des_encrypt_block(
        &[0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF], b"Now is t");
    check!("des fips vector", host::bundle2::hex_encode(&cipher) == "3fa40e8a984d4815");
    check!("vnc_key empty", vnc_key(b"") == [0; 8]);
    check!("vnc_key 7", vnc_key(b"1234567")[7] == 0);
    check!("vnc_key 8", vnc_key(b"12345678")[7] == b'8'.reverse_bits());
    check!("vnc_key 9 truncates", vnc_key(b"123456789") == vnc_key(b"12345678"));
    check!("vnc key truncates finding", vnc_key(b"password123") == vnc_key(b"passwordXYZ"));
    for _ in 0..3 {
        let len = 1 + rng.below(24) as usize;
        let pw: Vec<u8> = (0..len).map(|_| rng.below(256) as u8).collect();
        let key = vnc_key(&pw);
        check!("vnc_key seeded random",
            (0..8).all(|i| key[i] == pw.get(i).copied().unwrap_or(0).reverse_bits()));
    }
    check!("server format", { let f = server_format();
        f.bpp == 32 && f.depth == 24 && f.red_shift == 16 && f.bytes_per_pixel() == 4 });
    let mut out = Vec::new();
    convert_pixels(&[0xFFFF0000], &server_format(), &mut out);
    check!("convert server format", out == vec![0, 0, 255, 255]);
    let fmt565 = PixelFormat { bpp: 16, depth: 16, big_endian: true, true_colour: true,
        red_max: 31, green_max: 63, blue_max: 31, red_shift: 11, green_shift: 5, blue_shift: 0 };
    let mut out565 = Vec::new();
    convert_pixels(&[0xFFFF0000, 0xFF00FF00, 0xFF0000FF, 0, 0xFFFFFFFF], &fmt565, &mut out565);
    check!("convert 565 extremes",
        out565 == vec![0xF8, 0x00, 0x07, 0xE0, 0x00, 0x1F, 0, 0, 0xFF, 0xFF]);
    for _ in 0..3 {
        let px: Vec<u32> = (0..37).map(|_| rng.next() as u32).collect();
        let mut got = Vec::new();
        convert_pixels(&px, &fmt565, &mut got);
        let mut want = Vec::new();
        for &p in &px {
            let r = ((p >> 16) & 0xFF) * 31 / 255;
            let g = ((p >> 8) & 0xFF) * 63 / 255;
            let b = (p & 0xFF) * 31 / 255;
            want.extend_from_slice(&(((r << 11) | (g << 5) | b) as u16).to_be_bytes());
        }
        check!("convert 565 seeded random", got == want);
    }
    for shift in [31u8, 32, 128, 255] {
        let bad = PixelFormat { red_shift: shift, ..server_format() };
        let r = std::panic::catch_unwind(|| {
            let mut o = Vec::new();
            convert_pixels(&[0xFF804020], &bad, &mut o);
            o
        });
        check!("convert shift no panic", r.map(|o| o.len() == 4).unwrap_or(false));
    }

    // PixelFormat::from_bytes matrix
    check!("fmt short 15", PixelFormat::from_bytes(&fmt_bytes(32, 24, 1, 255, 255, 255, 16, 8, 0)[..15]).is_none());
    check!("fmt ok 16", PixelFormat::from_bytes(&fmt_bytes(32, 24, 1, 255, 255, 255, 16, 8, 0)).is_some());
    for (bpp, depth, want) in [(7u8, 7u8, false), (8, 8, true), (9, 8, false),
                               (16, 16, true), (24, 24, false), (32, 24, true),
                               (33, 24, false), (32, 0, false), (32, 1, true),
                               (32, 32, true), (32, 33, false), (32, 255, false),
                               (16, 15, true), (16, 17, false)] {
        let (rmax, rs) = if bpp >= 32 { (255, 16) } else if bpp >= 16 { (31, 11) } else { (7, 5) };
        let (gmax, gs) = if bpp >= 32 { (255, 8) } else if bpp >= 16 { (63, 5) } else { (7, 2) };
        let (bmax, bs) = if bpp >= 32 { (255, 0) } else if bpp >= 16 { (31, 0) } else { (3, 0) };
        check!("fmt bpp/depth matrix",
            PixelFormat::from_bytes(&fmt_bytes(bpp, depth, 1, rmax, gmax, bmax, rs, gs, bs)).is_some() == want);
    }
    check!("fmt colour-map refused",
        PixelFormat::from_bytes(&fmt_bytes(32, 24, 0, 255, 255, 255, 16, 8, 0)).is_none());
    check!("fmt zero max refused",
        PixelFormat::from_bytes(&fmt_bytes(32, 24, 1, 0, 255, 255, 16, 8, 0)).is_none());
    // shift fit: red_max 255 (8 bits) at shift 23/24/25 with bpp 32
    for (rs, want) in [(23u8, true), (24, true), (25, false), (255, false)] {
        check!("fmt shift fit boundary",
            PixelFormat::from_bytes(&fmt_bytes(32, 24, 1, 255, 255, 255, rs, 8, 0)).is_some() == want);
    }

    // framebuffer_pixels boundaries
    for (w, h, want) in [(0u32, 64u32, None), (128, 0, None), (1, 1, Some(1)),
                         (128, 64, Some(8192)), (4096, 4096, Some(16_777_216)),
                         (4097, 4096, None), (16384, 1024, Some(16_777_216)),
                         (16385, 16, None), (16, 16385, None),
                         (65535, 65535, None), (u32::MAX, u32::MAX, None),
                         (u32::MAX, 1, None), (1, u32::MAX, None)] {
        check!("framebuffer_pixels boundary", framebuffer_pixels(w, h) == want);
    }
    for _ in 0..3 {
        let w = 1 + rng.below(16384) as u32;
        let h = 1 + rng.below(16384) as u32;
        let want = if (w as u64) * (h as u64) <= 16_777_216 {
            Some((w as usize) * (h as usize))
        } else { None };
        check!("framebuffer_pixels random", framebuffer_pixels(w, h) == want);
    }

    // keysym boundaries
    check!("keysym a", keysym_to_event(b'a' as u32, true, 0).unwrap().ascii == b'a');
    check!("keysym ctrl-c", keysym_to_event(b'c' as u32, true, input::MOD_CTRL).unwrap().ascii == 3);
    check!("keysym up", keysym_to_event(0xFF52, true, 0).unwrap().ascii == input::KEY_UP);
    check!("keysym pound", keysym_to_event(0xA3, true, 0).unwrap().unicode == 0xA3);
    check!("keysym dead none", keysym_to_event(0xFE50, true, 0).is_none());
    check!("keysym release ascii 0", keysym_to_event(b'a' as u32, false, 0).unwrap().ascii == 0);
    for (ks, want) in [(0x1Fu32, false), (0x20, true), (0x7E, true), (0x7F, false),
                       (0xA0, true), (0xFF, true), (0x100, false),
                       (0xFFBE, true), (0xFFC9, true), (0xFFCA, false),
                       (0xFFB0, true), (0xFFB9, true),
                       (0x0100_001F, false), (0x0100_0020, true),
                       (0x0100_D800, false), (0x0110_FFFF, true),
                       (0x0111_0000, false), (u32::MAX, false), (0, false)] {
        check!("keysym boundary", keysym_to_event(ks, true, 0).is_some() == want);
    }
    for _ in 0..3 {
        let ks = 0x20 + rng.below(0x5F) as u32;
        check!("keysym ascii random", keysym_to_event(ks, true, 0).unwrap().ascii == ks as u8);
    }
    // modifier mask derivation, all 512 combos vs reference
    let mut mods_ok = true;
    for mask in 0..512u16 {
        let mut want = 0u8;
        if mask & 0b11 != 0 { want |= input::MOD_SHIFT; }
        if mask & 0b1100 != 0 { want |= input::MOD_CTRL; }
        if mask & 0b1111_0000 != 0 { want |= input::MOD_ALT; }
        if mask & (1 << 8) != 0 { want |= input::MOD_ALTGR; }
        if modifiers_from_keys(mask) != want { mods_ok = false; }
    }
    check!("modifiers_from_keys all combos", mods_ok);
    check!("modifier_key_index distinct",
        [0xFFE1u32, 0xFFE2, 0xFFE3, 0xFFE4, 0xFFE9, 0xFFEA, 0xFFEB, 0xFFEC, 0xFE03]
            .iter().map(|&k| modifier_key_index(k)).collect::<Vec<_>>()
            == vec![1, 2, 4, 8, 16, 32, 64, 128, 256]);
    check!("modifier_key_index none", modifier_key_index(b'a' as u32) == 0);

    // changed_tiles / build_update / commit_prev
    let prev = vec![0u32; 128 * 64];
    let mut cur = prev.clone();
    cur[0] = 1; cur[10 * 128 + 100] = 2; cur[63 * 128 + 127] = 3;
    check!("tiles two", changed_tiles(&prev, &cur, 128, 64, (0, 0, 128, 64)).len() == 2);
    check!("tiles none", changed_tiles(&prev, &prev, 128, 64, (0, 0, 128, 64)).is_empty());
    check!("tiles rect clip", changed_tiles(&prev, &cur, 128, 64, (120, 60, 64, 64))
        == vec![(120, 60, 8, 4)]);
    for rect in [(u32::MAX, 0, 2, 64), (0, u32::MAX, 64, 2),
                 (u32::MAX - 1, u32::MAX - 1, u32::MAX, u32::MAX),
                 (128, 0, 64, 64), (0, 64, 64, 64), (0, 0, 0, 64), (0, 0, 64, 0)] {
        let r = std::panic::catch_unwind(|| changed_tiles(&prev, &cur, 128, 64, rect));
        check!("tiles extreme rect empty", r.map(|t| t.is_empty()).unwrap_or(false));
    }
    for (p, c) in [(vec![0u32; 10], vec![0u32; 10]), (vec![], vec![0u32; 10]),
                   (vec![0u32; 128 * 64 - 1], vec![0u32; 128 * 64 - 1])] {
        let r = std::panic::catch_unwind(|| changed_tiles(&p, &c, 128, 64, (0, 0, 128, 64)));
        check!("tiles short slices empty", r.map(|t| t.is_empty()).unwrap_or(false));
    }
    for _ in 0..3 {
        let (w, h) = (130u32, 70u32);
        let p: Vec<u32> = (0..w * h).map(|_| rng.below(3) as u32).collect();
        let mut c = p.clone();
        for _ in 0..20 { let i = rng.below((w * h) as u64) as usize; c[i] ^= 1; }
        let tiles = changed_tiles(&p, &c, w, h, (0, 0, w, h));
        let mut ok = true;
        for y in 0..h { for x in 0..w {
            if p[(y * w + x) as usize] != c[(y * w + x) as usize]
                && !tiles.iter().any(|&(tx, ty, tw, th)| x >= tx && x < tx + tw && y >= ty && y < ty + th) {
                ok = false;
            }
        } }
        for &(tx, ty, tw, th) in &tiles {
            if !(ty..ty + th).any(|y| (tx..tx + tw).any(|x| p[(y * w + x) as usize] != c[(y * w + x) as usize])) {
                ok = false;
            }
        }
        check!("tiles seeded random brute force", ok);
    }
    check!("build_update empty", build_update(&server_format(), &[], &cur, 128) == vec![0, 0, 0, 0]);
    let msg = build_update(&server_format(), &[(0, 0, 128, 64)], &cur, 128);
    check!("build_update full", msg.len() == 4 + 12 + 128 * 64 * 4 && msg[2..4] == [0, 1]);
    for rects in [vec![(u32::MAX, 0, 64, 64)], vec![(0, 0, 129, 64)],
                  vec![(0, 63, 128, 2)], vec![(0, 0, 65536, 1)],
                  vec![(0, 0, 1, 1), (500, 500, 10, 10)]] {
        let r = std::panic::catch_unwind(|| build_update(&server_format(), &rects, &cur, 128));
        check!("build_update invalid rect filtered",
            r.map(|m| m.len() >= 4).unwrap_or(false));
    }
    let many: Vec<(u32, u32, u32, u32)> = (0..65537).map(|_| (0, 0, 0, 0)).collect();
    let msg = build_update(&server_format(), &many, &cur, 128);
    check!("build_update count capped u16", msg[2..4] == [0xFF, 0xFF]);
    let mut prev2 = vec![0u32; 128 * 64];
    commit_prev(&mut prev2, &cur, 128, &[(0, 0, 128, 64), (u32::MAX, 0, 64, 64), (0, 0, 999, 999)]);
    check!("commit_prev guarded", prev2 == cur);

    // ---- protocol: version parse ----
    reset_all(1_000_000);
    handle_command("none on");
    handle_command("enable");
    for (seq, ver, want_list) in [
        (1u32, &b"RFB 003.008\n"[..], true),
        (2, &b"RFB 003.003\n"[..], false),
        (3, &b"RFB 003.007\n"[..], true),
        (4, &b"RFB 003.00x\n"[..], false),
        (5, &b"RFB 00x.008\n"[..], false),
        (6, &b"RFB 002.008\n"[..], false),
        (7, &b"RFB 004.008\n"[..], false),
        (8, &b"RFB 003.999\n"[..], true),
        (9, &b"RFB 003.000\n"[..], false),
    ] {
        tcp::clear_sent();
        tcp::inject(PORT, seq, ver);
        poll();
        let got_list = tcp::sent_to(seq).windows(2).any(|w| w == [1, 19]);
        check!("version parse", got_list == want_list);
        if seq == 4 || seq == 5 || seq == 6 || seq == 7 {
            check!("version garbage dropped", tcp::is_closed(seq));
        }
        handle_command("kick");
        tcp::reset();
    }

    // ---- lockout: held connections cannot bypass ----
    reset_all(2_000_000);
    handle_command("password hunter2x");
    handle_command("enable");
    let mut challenges = Vec::new();
    for seq in 11..15 { challenges.push(to_auth(seq)); }
    check!("challenges issued", challenges.iter().all(|c| c.len() == 16));
    for seq in 11..14 {
        tcp::feed(seq, &[0u8; 16]);
        poll();
    }
    tcp::clear_sent();
    tcp::feed(14, &auth_reply(&challenges[3], b"hunter2x"));
    poll();
    check!("lockout held conn correct pw rejected",
        tcp::sent_to(14).starts_with(&1u32.to_be_bytes()) && tcp::is_closed(14));
    tcp::clear_sent();
    tcp::inject(PORT, 15, b"RFB 003.008\n");
    poll();
    check!("lockout new conn refused",
        !tcp::sent_to(15).windows(2).any(|w| w == [1, 19]));
    host::drivers::timer::advance_ms(29_999);
    tcp::clear_sent();
    tcp::inject(PORT, 16, b"RFB 003.008\n");
    poll();
    check!("lockout limit-1 still locked",
        !tcp::sent_to(16).windows(2).any(|w| w == [1, 19]));
    host::drivers::timer::advance_ms(1);
    tcp::clear_sent();
    tcp::inject(PORT, 17, b"RFB 003.008\n");
    poll();
    check!("lockout limit expired allowed",
        tcp::sent_to(17).windows(2).any(|w| w == [1, 19]));
    handle_command("kick");

    reset_all(3_000_000);
    handle_command("password hunter2x");
    handle_command("enable");
    for seq in 21..23 {
        let _ = to_auth(seq);
        tcp::feed(seq, &[0u8; 16]);
        poll();
    }
    let ch = to_auth(23);
    tcp::clear_sent();
    tcp::feed(23, &auth_reply(&ch, b"hunter2x"));
    poll();
    check!("two fails then correct ok", tcp::sent_to(23).starts_with(&0u32.to_be_bytes()));

    // ---- config change: mid-handshake + active viewer ----
    reset_all(4_000_000);
    handle_command("none on");
    handle_command("enable");
    tcp::inject(PORT, 31, b"RFB 003.008\n");
    poll();
    tcp::feed(31, &[19]); poll();
    tcp::feed(31, &[0, 2]); poll();
    tcp::feed(31, &260u32.to_be_bytes());
    poll();
    handle_command("password hunter2x");
    tcp::clear_sent();
    tcp::feed(31, &[1]);
    poll();
    check!("password set mid-handshake blocks none-auth",
        !tcp::sent_to(31).windows(6).any(|w| w == b"LenaOS") && tcp::is_closed(31));

    reset_all(5_000_000);
    handle_command("none on");
    handle_command("enable");
    to_active_none(32);
    check!("none viewer active", status_line().contains("viewers=1"));
    handle_command("password hunter2x");
    check!("password set kicks active viewer",
        status_line().contains("viewers=0") && tcp::is_closed(32));

    reset_all(6_000_000);
    handle_command("password hunter2x");
    handle_command("enable");
    let ch = to_auth(33);
    tcp::feed(33, &auth_reply(&ch, b"hunter2x"));
    poll();
    tcp::feed(33, &[1]);
    poll();
    check!("password viewer active", status_line().contains("viewers=1"));
    handle_command("password different");
    check!("password rotation kicks viewer", status_line().contains("viewers=0"));

    // ---- modifier aliasing ----
    reset_all(7_000_000);
    handle_command("none on");
    handle_command("enable");
    to_active_none(41);
    input::reset();
    tcp::feed(41, &key_event(true, 0xFFE1));
    tcp::feed(41, &key_event(true, 0xFFE2));
    tcp::feed(41, &key_event(false, 0xFFE1));
    tcp::feed(41, &key_event(true, b'A' as u32));
    poll();
    check!("shift still held via other side",
        input::keys().last().map(|k| k.modifiers & input::MOD_SHIFT != 0).unwrap_or(false));
    tcp::feed(41, &key_event(false, 0xFFE2));
    tcp::feed(41, &key_event(true, b'a' as u32));
    poll();
    check!("shift cleared after both released",
        input::keys().last().map(|k| k.modifiers & input::MOD_SHIFT == 0).unwrap_or(false));
    input::reset();
    tcp::feed(41, &key_event(true, 0xFFE9));
    tcp::feed(41, &key_event(true, 0xFFEB));
    tcp::feed(41, &key_event(false, 0xFFEB));
    tcp::feed(41, &key_event(true, b'x' as u32));
    poll();
    check!("alt still held after super release",
        input::keys().last().map(|k| k.modifiers & input::MOD_ALT != 0).unwrap_or(false));

    // ---- empty / off-screen update request ----
    tcp::clear_sent();
    let mut req = vec![3u8, 0];
    for v in [0u16, 0, 0, 64] { req.extend_from_slice(&v.to_be_bytes()); }
    tcp::feed(41, &req);
    poll();
    check!("empty rect gets empty update", tcp::sent_to(41) == vec![0, 0, 0, 0]);
    tcp::clear_sent();
    let mut req = vec![3u8, 0];
    for v in [500u16, 500, 10, 10] { req.extend_from_slice(&v.to_be_bytes()); }
    tcp::feed(41, &req);
    poll();
    check!("off-screen rect gets empty update", tcp::sent_to(41) == vec![0, 0, 0, 0]);
    tcp::clear_sent();
    let mut req = vec![3u8, 0];
    for v in [0u16, 0, 128, 64] { req.extend_from_slice(&v.to_be_bytes()); }
    tcp::feed(41, &req);
    poll();
    let sent = tcp::sent_to(41);
    check!("full update after empty", sent.len() == 4 + 12 + 128 * 64 * 4 && sent[2..4] == [0, 1]);

    // ---- SetPixelFormat depth / encodings / cut text ----
    for (seq, depth, want_alive) in [(51u32, 24u8, true), (52, 32, true),
                                     (53, 33, false), (54, 0, false), (55, 255, false)] {
        reset_all(8_000_000 + seq as u64 * 1000);
        handle_command("none on");
        handle_command("enable");
        to_active_none(seq);
        let m = vec![0u8, 0, 0, 0, 32, depth, 0, 1, 0, 255, 0, 255, 0, 255, 16, 8, 0, 0, 0, 0];
        tcp::feed(seq, &m);
        poll();
        check!("pixel format depth gate", tcp::is_closed(seq) != want_alive);
    }
    reset_all(9_000_000);
    handle_command("none on");
    handle_command("enable");
    to_active_none(61);
    for count in [255u16, 256] {
        let mut m = vec![2u8, 0];
        m.extend_from_slice(&count.to_be_bytes());
        m.extend(std::iter::repeat(0u8).take(count as usize * 4));
        tcp::feed(61, &m);
        poll();
        check!("encodings count in range alive", !tcp::is_closed(61));
    }
    let mut m = vec![2u8, 0];
    m.extend_from_slice(&257u16.to_be_bytes());
    m.extend(std::iter::repeat(0u8).take(257 * 4));
    tcp::feed(61, &m);
    poll();
    check!("encodings 257 dropped", tcp::is_closed(61));

    for (seq, len, want_alive) in [(62u32, 59_999usize, true), (63, 60_000, true),
                                   (64, 60_001, false), (65, u32::MAX as usize, false)] {
        reset_all(10_000_000 + seq as u64 * 1000);
        handle_command("none on");
        handle_command("enable");
        to_active_none(seq);
        let mut m = vec![6u8, 0, 0, 0];
        m.extend_from_slice(&(len as u32).to_be_bytes());
        if len <= 60_000 { m.extend(std::iter::repeat(b'x').take(len)); }
        tcp::feed(seq, &m);
        poll();
        check!("cut text length gate", tcp::is_closed(seq) != want_alive);
        if want_alive {
            check!("cut text clipboard stored", host::platform::clipboard_get().len() == len);
        }
    }
    for i in 0..3 {
        let seq = 70 + i;
        let len = rng.below(60_001) as usize;
        reset_all(11_000_000 + seq as u64 * 1000);
        handle_command("none on");
        handle_command("enable");
        to_active_none(seq);
        let mut m = vec![6u8, 0, 0, 0];
        m.extend_from_slice(&(len as u32).to_be_bytes());
        m.extend(std::iter::repeat(b'y').take(len));
        tcp::feed(seq, &m);
        poll();
        check!("cut text random in range", !tcp::is_closed(seq)
            && host::platform::clipboard_get().len() == len);
    }

    // ---- framebuffer dimension cap ----
    for (seq, w, h, want_active) in [
        (81u32, 4096u32, 4096u32, true),
        (82, 4097, 4096, false),
        (83, 16384, 1024, true),
        (84, 16385, 16, false),
        (85, 65536, 16, false),
        (86, 128, 64, true),
    ] {
        reset_all(12_000_000 + seq as u64 * 1000);
        host::drivers::vesa::set_size(w, h);
        handle_command("none on");
        handle_command("enable");
        to_active_none(seq);
        check!("framebuffer dims gate", status_line().contains("viewers=1") == want_active);
    }

    // ---- shared / non-shared pin ----
    reset_all(13_000_000);
    handle_command("none on");
    handle_command("enable");
    to_active_none(91);
    to_active_none(92);
    check!("shared refused while busy", tcp::is_closed(92)
        && status_line().contains("viewers=1"));
    tcp::inject(PORT, 93, b"RFB 003.008\n");
    poll();
    tcp::feed(93, &[19]); poll();
    tcp::feed(93, &[0, 2]); poll();
    tcp::feed(93, &260u32.to_be_bytes()); poll();
    tcp::feed(93, &[0]);
    poll();
    check!("non-shared kicks previous", tcp::is_closed(91)
        && status_line().contains("viewers=1"));

    println!("PASS {} FAIL {}", unsafe { PASS }, unsafe { FAIL });
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
