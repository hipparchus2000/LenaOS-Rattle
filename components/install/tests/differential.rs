// Differential vectors for src/lib.rt. Proved as
// Rattle round 27; run against contract-stripped Rust
// with overflow-checks on. Sequential main: component
// globals are shared.
//   { echo 'pub mod install {'; grep -v -E '^\s*#\[(total|unconfined)\]|^//!|^#!\[targets' src/lib.rt | sed -E 's/^\s*ensures \{.*\};/;/; /^\s*(ensures|requires) \{/d; s/, Drop\)/)/g; s/#\[derive\(Drop\)\]//g; s/ \+ Drop//g; s/\.lock\(\)/.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-install && timeout 120 /tmp/diff-install
// Delete tests/lib.rs afterwards; it is generated.
// Round 27: Jeff boundary limit-1/limit/limit+1,
// seeded-random 3 good / 2 below, storage-type
// boundaries + halfway points (u64/usize MAX, MAX/2),
// GPT/exFAT/FAT32-spc minima, IndexedDisk offset
// overflow regression, up-case table decompression.
#[path = "lib.rs"]
mod lib;
pub use lib::install;
use lib::install::host;
use lib::install::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
use host::storage::BlockDevice;
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 { crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 }; }
    }
    !crc
}
fn reset_all() {
    host::storage::reset(); host::fs::boot_disk::reset();
    host::fs::fat32::reset(); host::fs::exfat::reset(); host::crypto::sha256::reset();
}
fn payload() {
    host::fs::boot_disk::set_file("/EFI/BOOT/BOOTX64.EFI", vec![0x4D, 0x5A, 1, 2, 3]);
    host::fs::boot_disk::set_file("/KERNEL.ELF", b"\x7fELF kernel bytes".to_vec());
    host::fs::boot_disk::set_file("/HELLO.HTM", b"<html>hi</html>".to_vec());
    host::fs::boot_disk::set_listing(Some(vec!["MODEL.GGUF".to_string(), "OTHER.TXT".to_string(), "SMALL.GGU".to_string()]));
}
fn main() {
    reset_all();
    check!("device 0 refused", install(0, false).is_err());
    check!("missing device refused", install(3, false).is_err());
    handle_command("");
    handle_command("1");
    handle_command("x confirm");
    check!("usage prints devices", host::storage::prints() == 2);
    check!("usage wrote nothing", host::storage::writes().is_empty());
    // Missing required payload: target untouched.
    host::storage::set_device(1, 131072);
    host::fs::boot_disk::set_file("/KERNEL.ELF", b"k".to_vec());
    let err = install(1, false).unwrap_err();
    check!("missing efi error", err.contains("BOOTX64.EFI"));
    check!("target untouched on missing payload", host::storage::writes().is_empty());
    // Full install, 64 MiB disk, no exFAT.
    reset_all();
    host::storage::set_device(1, 131072);
    payload();
    check!("install ok", install(1, false).is_ok());
    let mbr = host::storage::disk_bytes(1, 0, 512);
    check!("protective mbr sig", mbr[510] == 0x55 && mbr[511] == 0xAA && mbr[446+4] == 0xEE);
    let hdr = host::storage::disk_bytes(1, 512, 512);
    check!("gpt signature", &hdr[0..8] == b"EFI PART");
    let stored_crc = u32::from_le_bytes(hdr[16..20].try_into().unwrap());
    let mut hdr0 = hdr.clone(); hdr0[16..20].copy_from_slice(&[0;4]);
    check!("gpt header crc", crc32(&hdr0[..92]) == stored_crc);
    check!("disk guid fixed finding", &hdr[56..72] == b"LENAOS-DISK-GUID");
    let entries = host::storage::disk_bytes(1, 1024, 512);
    check!("esp type guid", &entries[0..16] == &[0x28,0x73,0x2A,0xC1,0x1F,0xF8,0xD2,0x11,0xBA,0x4B,0x00,0xA0,0xC9,0x3E,0xC9,0x3B]);
    check!("esp first lba 2048", u64::from_le_bytes(entries[32..40].try_into().unwrap()) == 2048);
    let backup_hdr = host::storage::disk_bytes(1, (131072-1)*512, 512);
    check!("backup gpt signature", &backup_hdr[0..8] == b"EFI PART");
    let bs = host::storage::disk_bytes(1, 2048*512, 512);
    check!("fat32 boot sig", bs[510] == 0x55 && bs[511] == 0xAA);
    check!("fat32 label", &bs[71..82] == b"LENAOS     ");
    check!("fat32 type", &bs[82..90] == b"FAT32   ");
    let files = host::fs::fat32::files();
    check!("kernel copied", files.get("/KERNEL.ELF").map(|v| v.as_slice()) == Some(&b"\x7fELF kernel bytes"[..]));
    check!("efi copied", files.contains_key("/EFI/BOOT/BOOTX64.EFI"));
    check!("hello copied", files.contains_key("/HELLO.HTM"));
    check!("apps absent skipped", !files.contains_key("/APPS.HTM"));
    check!("dirs created", host::fs::fat32::dirs() == vec!["/EFI".to_string(), "/EFI/BOOT".to_string()]);
    let manifest = String::from_utf8(files["/MANIFEST.TXT"].clone()).unwrap();
    check!("manifest lists kernel sha", manifest.contains("/KERNEL.ELF") && manifest.contains("sha256:"));
    check!("manifest lists models not copied", manifest.contains("/MODEL.GGUF") && manifest.contains("/SMALL.GGU") && !manifest.contains("OTHER.TXT"));
    check!("setup pending", files["/SETUP.TXT"] == b"state=pending\n");
    check!("flushed", host::storage::flushes() == vec![1]);
    // IndexedDisk bounds/offset.
    let disk = IndexedDisk { idx: 1, start_lba: 2048, sector_count: 10 };
    check!("indexed name/size", disk.name() == "indexed" && disk.block_size() == 512 && disk.block_count() == 10);
    let mut buf = [0u8; 512];
    check!("indexed read at offset", disk.read_blocks(0, 1, &mut buf).is_ok() && &buf[71..82] == b"LENAOS     ");
    check!("indexed read oob err", disk.read_blocks(10, 1, &mut buf).is_err());
    check!("indexed write oob err", disk.write_blocks(9, 2, &[0u8;1024]).is_err());
    // Corrupt read-back fails install.
    reset_all();
    host::storage::set_device(1, 131072);
    payload();
    host::fs::fat32::set_corrupt_read(true);
    let err = install(1, false).unwrap_err();
    check!("readback mismatch error", err.contains("SHA-256 mismatch"));
    // exFAT install on 200 MiB disk.
    reset_all();
    host::storage::set_device(2, 409600);
    payload();
    check!("exfat install ok", install(2, true).is_ok());
    let entries = host::storage::disk_bytes(2, 1024, 1024);
    let esp_first = u64::from_le_bytes(entries[32..40].try_into().unwrap());
    let esp_last = u64::from_le_bytes(entries[40..48].try_into().unwrap());
    let data_first = u64::from_le_bytes(entries[128+32..128+40].try_into().unwrap());
    check!("data partition after esp", data_first == esp_last + 1 && esp_first == 2048);
    let ex = host::storage::disk_bytes(2, data_first as usize * 512, 512);
    check!("exfat oem", &ex[3..11] == b"EXFAT   ");
    check!("exfat boot sig", ex[510] == 0x55 && ex[511] == 0xAA);
    let readme = host::fs::exfat::files()["/README.TXT"].clone();
    check!("exfat readme written", String::from_utf8_lossy(&readme).contains("data partition"));
    let manifest = String::from_utf8(host::fs::fat32::files()["/MANIFEST.TXT"].clone()).unwrap();
    check!("manifest data partition line", manifest.contains("data partition: exFAT"));
    // Command path, incl. ignored fourth word (finding).
    reset_all();
    host::storage::set_device(1, 409600);
    payload();
    handle_command("1 confirm exfat junk");
    check!("fourth word ignored finding", host::fs::fat32::files().contains_key("/KERNEL.ELF"));

    // ---- Round 27 Jeff method ----
    fn lcg(state: &mut u64) -> u64 {
        *state = state.wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *state >> 33
    }
    // IndexedDisk offset overflow: MAX-1/MAX/over,
    // halfway points; saturating, storage rejects.
    reset_all();
    host::storage::set_device(1, 131072);
    payload();
    check!("r27 setup install", install(1, false).is_ok());
    for (start_lba, start) in [
        (u64::MAX - 11, 10u64), (u64::MAX - 10, 10),
        (u64::MAX - 5, 10), (u64::MAX, 1),
        (u64::MAX / 2, 10), (u64::MAX / 2 + u64::MAX / 4, 10),
    ] {
        let d = IndexedDisk { idx: 1, start_lba, sector_count: 100 };
        let mut b = [0u8; 512];
        check!("r27 offset read err", d.read_blocks(start, 1, &mut b).is_err());
        check!("r27 offset write err", d.write_blocks(start, 1, &[0u8; 512]).is_err());
    }
    let d = IndexedDisk { idx: 1, start_lba: 2048, sector_count: 10 };
    let mut b = [0u8; 512];
    check!("r27 count MAX err", d.read_blocks(0, usize::MAX, &mut b).is_err());
    check!("r27 count MAX/2 err", d.read_blocks(0, usize::MAX / 2, &mut b).is_err());
    check!("r27 start MAX err", d.read_blocks(u64::MAX, 1, &mut b).is_err());
    // Host storage extremes: checked, no panic.
    check!("r27 host read lba MAX", host::storage::read(1, u64::MAX, 1, &mut b).is_err());
    check!("r27 host write count MAX", host::storage::write(1, 0, usize::MAX, &b).is_err());
    check!("r27 host disk_bytes oob", host::storage::disk_bytes(1, usize::MAX - 10, 100).is_empty());
    // GPT minimum 34849: -2/-1/limit/+1, 2 below.
    for (sectors, ok) in [(34847usize, false), (34848, false),
        (34849, true), (34850, true), (1000, false), (20000, false)] {
        reset_all();
        host::storage::set_device(1, sectors);
        payload();
        check!("r27 gpt min boundary", install(1, false).is_ok() == ok);
        if ok {
            let e = host::storage::disk_bytes(1, 1024, 512);
            check!("r27 esp name utf16", e[56] == b'L' && e[66] == b'S' && e[67] == 0);
        } else {
            check!("r27 too small no writes", host::storage::writes().is_empty());
        }
    }
    // exFAT minimum total 165921 (esp floor + 32768).
    for (sectors, ok) in [(165919usize, false), (165920, false),
        (165921, true), (165922, true)] {
        reset_all();
        host::storage::set_device(2, sectors);
        payload();
        check!("r27 exfat min boundary", install(2, true).is_ok() == ok);
        if ok {
            let e = host::storage::disk_bytes(2, 1024, 1024);
            check!("r27 data name utf16", e[128 + 56] == b'L' && e[128 + 56 + 20] == b'A');
        }
    }
    // FAT32 spc transition at esp 250000/250001.
    for (sectors, spc) in [(252081usize, 1u8), (252082, 2)] {
        reset_all();
        host::storage::set_device(1, sectors);
        payload();
        check!("r27 spc install", install(1, false).is_ok());
        check!("r27 spc value", host::storage::disk_bytes(1, 2048 * 512, 512)[13] == spc);
    }
    // Seeded random good sizes + payloads (3 + 3).
    let mut seed = 0x27_1A_57_A11u64;
    for _ in 0..3 {
        let sectors = 40000 + (lcg(&mut seed) % 160000) as usize;
        reset_all();
        host::storage::set_device(1, sectors);
        payload();
        let klen = 1 + (lcg(&mut seed) % 5000) as usize;
        let kernel: Vec<u8> = (0..klen).map(|_| (lcg(&mut seed) & 0xFF) as u8).collect();
        host::fs::boot_disk::set_file("/KERNEL.ELF", kernel.clone());
        check!("r27 random install", install(1, false).is_ok());
        check!("r27 random kernel", host::fs::fat32::files().get("/KERNEL.ELF") == Some(&kernel));
        check!("r27 random backup gpt",
            &host::storage::disk_bytes(1, (sectors - 1) * 512, 512)[0..8] == b"EFI PART");
    }
    for _ in 0..3 {
        let sectors = 170000 + (lcg(&mut seed) % 120000) as usize;
        reset_all();
        host::storage::set_device(3, sectors);
        payload();
        check!("r27 random exfat install", install(3, true).is_ok());
    }
    // Up-case table: decompress from the formatted
    // volume (root dir entry 0x82 -> first cluster/len)
    // and check identity + a-z / Latin-1 mappings.
    reset_all();
    host::storage::set_device(2, 409600);
    payload();
    check!("r27 upcase install", install(2, true).is_ok());
    {
        let e = host::storage::disk_bytes(2, 1024, 1024);
        let data_first = u64::from_le_bytes(e[128 + 32..128 + 40].try_into().unwrap()) as usize;
        let boot = host::storage::disk_bytes(2, data_first * 512, 512);
        let heap = u32::from_le_bytes(boot[88..92].try_into().unwrap()) as usize;
        let root_cluster = u32::from_le_bytes(boot[96..100].try_into().unwrap()) as usize;
        let spc = 1usize << boot[109];
        let root_off = (data_first + heap + (root_cluster - 2) * spc) * 512;
        let root = host::storage::disk_bytes(2, root_off, 512);
        check!("r27 root label entry", root[0] == 0x83 && root[32] == 0x81 && root[64] == 0x82);
        let up_first = u32::from_le_bytes(root[64 + 20..64 + 24].try_into().unwrap()) as usize;
        let up_len = u64::from_le_bytes(root[64 + 24..64 + 32].try_into().unwrap()) as usize;
        let up_off = (data_first + heap + (up_first - 2) * spc) * 512;
        let raw = host::storage::disk_bytes(2, up_off, up_len);
        let mut table: Vec<u16> = Vec::new();
        let mut j = 0usize;
        while j + 4 <= raw.len() && table.len() < 65536 {
            let v = u16::from_le_bytes(raw[j..j + 2].try_into().unwrap());
            if v == 0xFFFF {
                let run = u16::from_le_bytes(raw[j + 2..j + 4].try_into().unwrap()) as usize;
                for _ in 0..run { let n = table.len() as u16; table.push(n); }
                j += 4;
            } else {
                table.push(v);
                j += 2;
            }
        }
        check!("r27 upcase full", table.len() == 65536);
        check!("r27 upcase a-z", table[0x61] == 0x41 && table[0x7A] == 0x5A && table[0x41] == 0x41);
        check!("r27 upcase latin1", table[0xE0] == 0xC0 && table[0xFE] == 0xDE && table[0xF7] == 0xF7);
        check!("r27 upcase identity ends", table[0] == 0 && table[0xFFFF] == 0xFFFF);
    }
    // idx type extremes via command + direct.
    check!("r27 idx MAX err", install(usize::MAX, false).is_err());
    check!("r27 idx MAX/2 err", install(usize::MAX / 2, false).is_err());
    handle_command("18446744073709551615 confirm");
    handle_command("18446744073709551616 confirm");
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
