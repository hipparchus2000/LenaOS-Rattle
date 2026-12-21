// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// adapted strip (round 22): also drop #[unconfined],
// ', Drop)'/' + Drop'/' + Unconditional', and unwrap
// std Mutex lock() where the host stub uses it directly.
// Sequential main: component globals are shared.
//   { echo 'pub mod ota {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-ota && timeout 60 /tmp/diff-ota
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::ota;
use lib::ota::host;
use lib::ota::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn pkg(version: u32, entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut p = Vec::new();
    p.extend_from_slice(b"LENAOTA1");
    p.extend_from_slice(&version.to_le_bytes());
    p.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (path, data) in entries {
        p.extend_from_slice(&(path.len() as u16).to_le_bytes());
        p.extend_from_slice(path.as_bytes());
        p.extend_from_slice(&(data.len() as u64).to_le_bytes());
        p.extend_from_slice(&host::crypto::sha256::hash(data));
        p.extend_from_slice(data);
    }
    p.extend_from_slice(&[0xAB; 64]); // signature (boundary verdict)
    p
}
fn reset_all() {
    host::fs::boot_disk::reset(); host::crypto::ecdsa::reset(); host::storage::reset();
    host::fs::boot_disk::set_file(KEY_FILE, vec![b'a'; 128]);
    host::crypto::ecdsa::set_verdict(true);
}
fn main() {
    reset_all();
    check!("key/state consts", KEY_FILE == "/OTAKEY.TXT" && STATE_FILE == "/OTASTATE.TXT");
    let st = load_state();
    check!("default state none", st.state == "none" && st.version == 0 && st.files.is_empty());
    host::fs::boot_disk::set_file(STATE_FILE, b"state=pending\nversion=7\nattempts=1\nfiles=/KERNEL.ELF,/HELLO.HTM\n".to_vec());
    let st = load_state();
    check!("state parsed", st.state == "pending" && st.version == 7 && st.attempts == 1 && st.files.len() == 2);
    mark_boot_good();
    let st = load_state();
    check!("mark good", st.state == "good" && st.attempts == 0 && st.version == 7);
    host::fs::boot_disk::set_file(STATE_FILE, b"state=good\nversion=banana\n".to_vec());
    check!("malformed version zero finding", load_state().version == 0);
    // Verify happy path.
    reset_all();
    host::fs::boot_disk::set_file("/UPDATE.PKG", pkg(3, &[("/KERNEL.ELF", b"\x7fELFnewkernel"), ("/HELLO.HTM", b"<html>v3</html>")]));
    let meta = verify_package_streaming("/UPDATE.PKG").unwrap();
    check!("verify version", meta.version == 3);
    check!("verify entries", meta.entries.len() == 2 && meta.entries[0].path == "/KERNEL.ELF" && meta.entries[0].size == 13);
    check!("verify offset after header", meta.entries[0].offset > 16);
    check!("ecdsa consulted", host::crypto::ecdsa::calls().len() == 1);
    // Signature verdict false.
    host::crypto::ecdsa::set_verdict(false);
    check!("bad signature rejected", verify_package_streaming("/UPDATE.PKG").err().unwrap().contains("signature"));
    host::crypto::ecdsa::set_verdict(true);
    // No key provisioned.
    host::fs::boot_disk::remove(KEY_FILE);
    check!("no key refused", verify_package_streaming("/UPDATE.PKG").err().unwrap().contains("no update key"));
    host::fs::boot_disk::set_file(KEY_FILE, vec![b'a'; 128]);
    // Structural rejections.
    let mut bad = pkg(3, &[("/HELLO.HTM", b"x")]); bad[0] = b'X';
    host::fs::boot_disk::set_file("/BAD.PKG", bad);
    check!("bad magic", verify_package_streaming("/BAD.PKG").err().unwrap().contains("magic"));
    host::fs::boot_disk::set_file("/BAD.PKG", pkg(3, &[]));
    check!("zero entries", verify_package_streaming("/BAD.PKG").err().unwrap().contains("entry count"));
    host::fs::boot_disk::set_file("/BAD.PKG", pkg(3, &[("/USERS.TXT", b"pwned")]));
    check!("protected path refused", verify_package_streaming("/BAD.PKG").err().unwrap().contains("refusing update path"));
    host::fs::boot_disk::set_file("/BAD.PKG", pkg(3, &[("/kernel.elf", b"\x7fELF")]));
    check!("lowercase path refused", verify_package_streaming("/BAD.PKG").err().unwrap().contains("refusing update path"));
    host::fs::boot_disk::set_file("/BAD.PKG", pkg(3, &[("/KERNEL.ELF", b"notelf!!")]));
    check!("non-elf kernel refused", verify_package_streaming("/BAD.PKG").err().unwrap().contains("not an ELF"));
    let mut trail = pkg(3, &[("/HELLO.HTM", b"x")]);
    trail.insert(trail.len() - 64, 0xFF);
    host::fs::boot_disk::set_file("/BAD.PKG", trail);
    check!("trailing bytes refused", verify_package_streaming("/BAD.PKG").err().unwrap().contains("trailing"));
    let mut corrupt = pkg(3, &[("/HELLO.HTM", b"hello")]);
    let n = corrupt.len(); corrupt[n - 65] ^= 0xFF;
    host::fs::boot_disk::set_file("/BAD.PKG", corrupt);
    check!("file sha mismatch", verify_package_streaming("/BAD.PKG").err().unwrap().contains("SHA-256 mismatch"));
    check!("missing package", verify_package_streaming("/NOPE.PKG").is_err());
    // Unprotected non-system path allowed (finding).
    host::fs::boot_disk::set_file("/COOKIES.PKG", pkg(3, &[("/COOKIES.TXT", b"jar")]));
    check!("cookies path allowed finding", verify_package_streaming("/COOKIES.PKG").is_ok());
    // Apply: backup, write, pending state.
    reset_all();
    host::fs::boot_disk::set_file("/KERNEL.ELF", b"\x7fELFoldkernel".to_vec());
    host::fs::boot_disk::set_file(STATE_FILE, b"state=good\nversion=2\nattempts=0\nfiles=\n".to_vec());
    host::fs::boot_disk::set_file("/UPDATE.PKG", pkg(3, &[("/KERNEL.ELF", b"\x7fELFnewkernel"), ("/NEWFILE.TXT", b"brand new")]));
    check!("apply ok", apply("/UPDATE.PKG", false).is_ok());
    let files = host::fs::boot_disk::files();
    check!("kernel replaced", files["/KERNEL.ELF"] == b"\x7fELFnewkernel");
    check!("backup kept", files["/KERNEL.BAK"] == b"\x7fELFoldkernel");
    check!("new file written", files["/NEWFILE.TXT"] == b"brand new");
    let st = load_state();
    check!("state pending v3", st.state == "pending" && st.version == 3);
    check!("state files only backed up finding", st.files == vec!["/KERNEL.ELF".to_string()]);
    check!("system caller", host::fs::boot_disk::callers() == vec!["System".to_string()]);
    check!("flushed device 0", host::storage::flushes() == vec![0]);
    // Pending blocks another apply.
    check!("pending blocks apply", apply("/UPDATE.PKG", true).err().unwrap().contains("pending"));
    // Rollback restores kernel, leaves new file (finding).
    check!("rollback ok", rollback().is_ok());
    let files = host::fs::boot_disk::files();
    check!("kernel restored", files["/KERNEL.ELF"] == b"\x7fELFoldkernel");
    check!("new file survives rollback finding", files.contains_key("/NEWFILE.TXT"));
    check!("state rolled back", load_state().state == "rolled-back");
    // Downgrade: good state blocks, rolled-back state allows (finding).
    host::fs::boot_disk::set_file(STATE_FILE, b"state=good\nversion=9\nattempts=0\nfiles=\n".to_vec());
    check!("downgrade blocked when good", apply("/UPDATE.PKG", false).err().unwrap().contains("not newer"));
    check!("force overrides", apply("/UPDATE.PKG", true).is_ok());
    host::fs::boot_disk::set_file(STATE_FILE, b"state=rolled-back\nversion=9\nattempts=0\nfiles=\n".to_vec());
    check!("downgrade allowed rolled-back finding", apply("/UPDATE.PKG", false).is_ok());
    // Rollback with nothing recorded.
    reset_all();
    check!("rollback empty err", rollback().is_err());
    handle_command("status");
    handle_command("verify");
    handle_command("bogus");
    // ---- round 20 boundaries (limit-1/limit/limit+1) ----
    reset_all();
    // entry count 15/16 ok, 17 rejected (0 pinned earlier)
    for n in [15usize, 16] {
        let names: Vec<String> = (0..n).map(|i| format!("/F{:02}.TXT", i)).collect();
        let entries: Vec<(&str, &[u8])> = names.iter().map(|p| (p.as_str(), &b"x"[..])).collect();
        host::fs::boot_disk::set_file("/N.PKG", pkg(3, &entries));
        check!("r20 entry count 15/16 ok",
            verify_package_streaming("/N.PKG").map(|m| m.entries.len()) == Ok(n));
    }
    let names: Vec<String> = (0..17).map(|i| format!("/F{:02}.TXT", i)).collect();
    let entries: Vec<(&str, &[u8])> = names.iter().map(|p| (p.as_str(), &b"x"[..])).collect();
    host::fs::boot_disk::set_file("/N.PKG", pkg(3, &entries));
    check!("r20 entry count 17 rejected",
        verify_package_streaming("/N.PKG").err().unwrap().contains("entry count"));
    // path_len 127/128 reach path validation, 129 implausible
    for (plen, needle) in [(127usize, "refusing update path"),
                           (128, "refusing update path"),
                           (129, "implausible")] {
        let path = format!("/{}", "A".repeat(plen - 1));
        host::fs::boot_disk::set_file("/P.PKG", pkg(3, &[(&path, b"x")]));
        check!("r20 path_len boundary",
            verify_package_streaming("/P.PKG").err().unwrap().contains(needle));
    }
    // per-file size cap: cap-1/cap truncated, cap+1 over cap
    // (size field crafted, no payload follows)
    for (size, needle) in [(1024u64*1024*1024 - 1, "truncated"),
                           (1024*1024*1024, "truncated"),
                           (1024*1024*1024 + 1, "per-file cap")] {
        let mut p = Vec::new();
        p.extend_from_slice(b"LENAOTA1");
        p.extend_from_slice(&3u32.to_le_bytes());
        p.extend_from_slice(&1u32.to_le_bytes());
        p.extend_from_slice(&8u16.to_le_bytes());
        p.extend_from_slice(b"/HELLO.TXT"[..8].as_ref());
        // path is 10 chars; rebuild properly below
        p.truncate(16);
        p.extend_from_slice(&10u16.to_le_bytes());
        p.extend_from_slice(b"/HELLO.TXT");
        p.extend_from_slice(&size.to_le_bytes());
        p.extend_from_slice(&[0u8; 32]);
        p.extend_from_slice(&[0xAB; 64]);
        host::fs::boot_disk::set_file("/S.PKG", p);
        check!("r20 size cap boundary",
            verify_package_streaming("/S.PKG").err().unwrap().contains(needle));
    }
    // key hex length 126/128/130 chars: only 128 accepted
    host::fs::boot_disk::set_file("/UPDATE.PKG", pkg(3, &[("/HELLO.HTM", b"x")]));
    for (n, ok) in [(126usize, false), (128, true), (130, false), (127, false)] {
        host::fs::boot_disk::set_file(KEY_FILE, vec![b'a'; n]);
        check!("r20 key hex length boundary",
            verify_package_streaming("/UPDATE.PKG").is_ok() == ok);
    }
    reset_all();
    // chunk boundaries: CHUNK-1/CHUNK/CHUNK+1 apply + read-back
    for n in [64*1024usize - 1, 64*1024, 64*1024 + 1] {
        reset_all();
        let data = vec![0x5Au8; n];
        host::fs::boot_disk::set_file(STATE_FILE, b"state=good\nversion=1\nattempts=0\nfiles=\n".to_vec());
        host::fs::boot_disk::set_file("/BIG.PKG", pkg(3, &[("/BIG.TXT", &data)]));
        check!("r20 chunk boundary apply", apply("/BIG.PKG", false).is_ok()
            && host::fs::boot_disk::files()["/BIG.TXT"].len() == n);
    }
    
    // r22 seeded/boundary: entry-count cap 16 (15/16/17),
    // seeded payload sizes in the good range, and sizes
    // either side of the 64 KiB chunk boundary.
    {
        let mut seed = 0x9E3779B9u32;
        let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed };
        for count in [15usize, 16, 17] {
            reset_all();
            let entries: Vec<(String, Vec<u8>)> = (0..count)
                .map(|i| (format!("/F{:02}.TXT", i), vec![i as u8; 3])).collect();
            let refs: Vec<(&str, &[u8])> = entries.iter().map(|(p, d)| (p.as_str(), &d[..])).collect();
            host::fs::boot_disk::set_file("/C.PKG", pkg(3, &refs));
            check!("r22 entry count boundary",
                verify_package_streaming("/C.PKG").is_ok() == (count <= 16));
        }
        for _ in 0..3 {
            reset_all();
            let n = (rnd() % 5000) as usize;
            let data = vec![0xA5u8; n];
            host::fs::boot_disk::set_file("/R.PKG", pkg(3, &[("/R.TXT", &data)]));
            check!("r22 seeded payload verify",
                verify_package_streaming("/R.PKG").map(|m| m.entries[0].size) == Ok(n as u64));
        }
        for n in [64 * 1024usize - 2, 64 * 1024 + 2] {
            reset_all();
            let data = vec![0x3Cu8; n];
            host::fs::boot_disk::set_file("/R.PKG", pkg(3, &[("/R.TXT", &data)]));
            check!("r22 chunk boundary +-2", verify_package_streaming("/R.PKG").is_ok());
        }
    }


    // r23 boundary: entry sizes either side of the
    // 64 KiB chunk (the chunk-loop init invariant).
    for n in [0usize, 1, 64 * 1024 - 1, 64 * 1024, 64 * 1024 + 1] {
        reset_all();
        let data = vec![0x5Au8; n];
        host::fs::boot_disk::set_file("/R.PKG", pkg(3, &[("/R.TXT", &data)]));
        check!("r23 chunk-size boundary verify",
            verify_package_streaming("/R.PKG").map(|m| m.entries[0].size) == Ok(n as u64));
    }

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
