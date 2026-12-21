// Differential vectors for src/lib.rt (round 31).
// Synthetic FAT32 image built below; expected values
// encode current LenaOS behaviour incl. round-31
// fixes (huge INode refused, offset skip bounded,
// LFN segment order fixed in LenaOS Beta 1.01,
// read_file allocation cap, block_size 0 refused).
// Strip recipe (clauses are multi-line here, so the
// grep recipe siblings use is not enough): python3
// dropping each ensures/requires brace block, the
// targets attr and Drop derives, src/lib.rt ->
// tests/lib.rs; then
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on tests/differential.rs \
//     -o /tmp/diff-fat && timeout 60 /tmp/diff-fat
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::*;

fn wr16(img: &mut [u8], off: usize, v: u16) { img[off..off + 2].copy_from_slice(&v.to_le_bytes()); }
fn wr32(img: &mut [u8], off: usize, v: u32) { img[off..off + 4].copy_from_slice(&v.to_le_bytes()); }
fn coff(c: u32) -> usize { (3 + (c as usize - 2)) * 512 }
fn fat_set(img: &mut [u8], cluster: u32, v: u32) { wr32(img, 512 + cluster as usize * 4, v); }
fn dir_entry(img: &mut [u8], off: usize, name: &[u8; 11], attrs: u8, cluster: u32, size: u32) {
    img[off..off + 11].copy_from_slice(name);
    img[off + 11] = attrs;
    wr16(img, off + 20, (cluster >> 16) as u16);
    wr16(img, off + 26, (cluster & 0xFFFF) as u16);
    wr32(img, off + 28, size);
}
fn lfn_entry(img: &mut [u8], off: usize, order: u8, units: &[u16; 13]) {
    img[off] = order;
    for j in 0..5 { wr16(img, off + 1 + j * 2, units[j]); }
    img[off + 11] = 0x0F;
    for j in 0..6 { wr16(img, off + 14 + j * 2, units[5 + j]); }
    for j in 0..2 { wr16(img, off + 28 + j * 2, units[11 + j]); }
}
fn base_image() -> Vec<u8> {
    let mut img = vec![0u8; 64 * 512];
    wr16(&mut img, 11, 512);
    img[13] = 1;
    wr16(&mut img, 14, 1);
    img[16] = 2;
    wr32(&mut img, 32, 64);
    wr32(&mut img, 36, 1);
    wr32(&mut img, 44, 2);
    img[66] = 0x29;
    fat_set(&mut img, 0, 0x0FFFFFF8);
    fat_set(&mut img, 1, 0x0FFFFFFF);
    fat_set(&mut img, 2, 0x0FFFFFFF);
    fat_set(&mut img, 3, 4);
    fat_set(&mut img, 4, 0x0FFFFFFF);
    fat_set(&mut img, 5, 0x0FFFFFFF);
    fat_set(&mut img, 6, 0x0FFFFFFF);
    fat_set(&mut img, 7, 0x0FFFFFFF);
    let root = coff(2);
    dir_entry(&mut img, root, b"HELLO   HTM", 0x20, 3, 600);
    dir_entry(&mut img, root + 32, b"DOCS       ", 0x10, 5, 0);
    let mut u2 = [0xFFFFu16; 13];
    for (j, c) in "me.txt".chars().enumerate() { u2[j] = c as u16; }
    u2[6] = 0;
    lfn_entry(&mut img, root + 64, 0x42, &u2);
    let mut u1 = [0xFFFFu16; 13];
    for (j, c) in "long file na".chars().enumerate() { u1[j] = c as u16; }
    lfn_entry(&mut img, root + 96, 0x01, &u1);
    dir_entry(&mut img, root + 128, b"LONGFI~1TXT", 0x20, 7, 3);
    dir_entry(&mut img, coff(5), b"INNER   TXT", 0x20, 6, 3);
    for b in &mut img[coff(3)..coff(3) + 512] { *b = b'A'; }
    for b in &mut img[coff(4)..coff(4) + 512] { *b = b'B'; }
    img[coff(6)..coff(6) + 3].copy_from_slice(b"xyz");
    img[coff(7)..coff(7) + 3].copy_from_slice(b"lfn");
    img
}
fn mount(img: Vec<u8>) -> Fat32Fs { Fat32Fs::new(img, 512, 1 << 30).unwrap() }
fn mount_err(img: Vec<u8>, bs: usize) -> Option<FsError> {
    Fat32Fs::new(img, bs, 1 << 30).err()
}

fn main() {
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        if !ok { println!("FAIL {name}"); } assert!(ok); pass += 1; println!("PASS {name}");
    };
    let fs = mount(base_image());
    check("list-read-lfn", fs.list_dir("/").unwrap()
            == vec!["hello.htm", "docs", "long file name.txt"]
        && fs.list_dir("docs").unwrap() == vec!["inner.txt"]
        && fs.read_file("/hello.htm").unwrap().len() == 600
        && fs.read_file("/hello.html").unwrap().len() == 600
        && fs.read_file("docs/inner.txt").unwrap() == b"xyz"
        && fs.read_file("/long file name.txt").unwrap() == b"lfn"
        && fs.read_file("/docs") == Err(FsError::IsDirectory)
        && fs.read_file("/nope.txt") == Err(FsError::NotFound)
        && fs.read_file("/docs/../hello.htm") == Err(FsError::NotFound)
        && fs.list_dir("/hello.htm") == Err(FsError::NotDirectory));
    let mut img = base_image(); img[66] = 0x28;
    let mut img2 = base_image(); wr16(&mut img2, 11, 256);
    let mut img3 = base_image(); img3[13] = 3;
    let mut img4 = base_image(); img4[13] = 0;
    let mut img5 = base_image(); wr32(&mut img5, 36, 32769);
    let mut img6 = base_image(); wr32(&mut img6, 44, 1);
    let mut img7 = base_image(); wr16(&mut img7, 11, 0);
    check("mount-refusals",
        mount_err(img, 512) == Some(FsError::InvalidFilesystem)
        && mount_err(img2, 512) == Some(FsError::InvalidFilesystem)
        && mount_err(img3, 512) == Some(FsError::InvalidFilesystem)
        && mount_err(img4, 512) == Some(FsError::InvalidFilesystem)
        && mount_err(img5, 512) == Some(FsError::InvalidFilesystem)
        && mount_err(img6, 512) == Some(FsError::InvalidFilesystem)
        && mount_err(img7, 0) == Some(FsError::InvalidFilesystem)
        && mount_err(base_image(), 4096) == Some(FsError::IoError)
        && Fat32Fs::new(base_image(), 512, 1024).err()
            == Some(FsError::InvalidFilesystem));
    let mut buf = [0u8; 16];
    check("huge-inode-refused",
        fs.fs_read(INode::new(4294967296), 0, &mut buf) == Err(FsError::InvalidArgument)
        && fs.fs_read(INode::new(4294967299), 0, &mut buf) == Err(FsError::InvalidArgument)
        && fs.fs_lookup(INode::new(4294967298), "hello.htm") == Err(FsError::InvalidArgument)
        && fs.fs_read_dir(INode::new(4294967298)) == Err(FsError::InvalidArgument)
        && fs.fs_read(INode::new(u64::MAX), 0, &mut buf) == Err(FsError::InvalidArgument)
        && fs.fs_read_dir(INode::new(1u64 << 63)) == Err(FsError::InvalidArgument)
        && fs.fs_lookup(fs.fs_root(), &"a".repeat(1025)) == Err(FsError::InvalidArgument));
    check("inode-boundaries",
        fs.fs_read(INode::new(3), 0, &mut buf) == Ok(16) && buf[0] == b'A'
        && fs.fs_read(INode::new(4294967294), 0, &mut buf) == Err(FsError::IoError)
        && fs.fs_read(INode::new(4294967295), 0, &mut buf) == Err(FsError::IoError)
        && fs.fs_lookup(fs.fs_root(), "hello.htm") == Ok(INode::new(3))
        && fs.fs_read_dir(fs.fs_root()).unwrap().len() == 3
        && fs.fs_name() == "fat32"
        && fs.fs_read_metadata(fs.fs_root()).unwrap().file_type == FileType::Directory);
    check("offset-skip-boundaries",
        fs.fs_read(INode::new(3), 512, &mut buf) == Ok(16) && buf[0] == b'B'
        && fs.fs_read(INode::new(3), 1024, &mut buf) == Ok(0)
        && fs.fs_read(INode::new(3), 129 * 512, &mut buf) == Ok(0)
        && fs.fs_read(INode::new(3), 131 * 512, &mut buf) == Ok(0)
        && fs.fs_read(INode::new(3), 1u64 << 41, &mut buf) == Ok(0)
        && fs.fs_read(INode::new(3), u64::MAX, &mut buf) == Ok(0));
    let mut img = base_image(); fat_set(&mut img, 3, 3);
    let cyc = mount(img);
    let mut big = vec![0u8; 2000];
    check("cyclic-bounded",
        cyc.fs_read(INode::new(3), 0, &mut big) == Ok(2000)
        && cyc.fs_read(INode::new(3), 1u64 << 41, &mut buf) == Ok(0)
        && cyc.list_dir("/").unwrap().len() == 3);
    let mut img = base_image();
    wr32(&mut img, coff(2) + 28, u32::MAX);
    check("huge-size-capped",
        mount(img).read_file("/hello.htm").unwrap().len() == 1024);
    // Deleted / end marker / volume label / dot entries.
    let mut img = base_image();
    img[coff(2)] = 0xE5;
    check("deleted-skipped", mount(img).list_dir("/").unwrap()
        == vec!["docs", "long file name.txt"]);
    let mut pf = fs.open_paged("/hello.htm").unwrap();
    let mut pbuf = [0u8; 700];
    let n = pf.read(&mut pbuf).unwrap();
    pf.seek(u64::MAX);
    check("paged", n == 600 && pbuf[599] == b'B' && pf.pos() == 600
        && pf.read(&mut pbuf) == Ok(0) && pf.size() == 600);
    let mut pf = fs.open_paged("/hello.htm").unwrap();
    let mut exact = [0u8; 600];
    check("paged-exact-at", pf.read_exact(&mut exact).is_ok()
        && pf.read_at(512, &mut buf) == Ok(16) && buf[0] == b'B'
        && pf.read_at(600, &mut buf) == Ok(0));
    check("path-cap",
        fs.read_file(&format!("/{}", "a".repeat(4095))) == Err(FsError::NotFound)
        && fs.read_file(&format!("/{}", "a".repeat(4096))) == Err(FsError::InvalidArgument));
    check("seeded-random", {
        let mut s = 0x9E3779B9u32; let mut ok = true;
        for _ in 0..128 {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let inode = (s >> 8) as u64 % 16;
            let off = ((s >> 16) as u64) * 37 % 4096;
            let _ = fs.fs_read(INode::new(inode), off, &mut buf);
            let huge = (1u64 << 32) + (s as u64);
            ok &= fs.fs_read(INode::new(huge), 0, &mut buf)
                == Err(FsError::InvalidArgument);
            ok &= fs.fs_read_dir(INode::new(huge)) == Err(FsError::InvalidArgument);
            // Mutated images never panic on mount/list.
            let mut img = base_image();
            let pos = ((s >> 4) as usize) % (64 * 512);
            img[pos] = (s >> 24) as u8;
            if let Ok(m) = Fat32Fs::new(img, 512, 1 << 30) {
                let _ = m.list_dir("/");
                let _ = m.read_file("/hello.htm");
            }
        }
        ok
    });
    println!("ALL {pass} CHECKS PASS");
}
