// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// the synthetic image is hand-built below from the exFAT
// on-disk layout (Microsoft exFAT specification rev 1.00:
// boot sector geometry at 64..112, 32-byte directory entry
// sets file 0x85 + stream 0xC0 + name 0xC1, bitmap 0x81 /
// upcase 0x82 / label 0x83 system entries with FirstCluster
// at +20 and DataLength at +24). Expected values encode
// as-is behaviour, findings included: every checksum field
// in the base image is deliberately garbage (set checksum
// 0xBEEF, NameHash 0x1234, upcase TableChecksum 0xDEADBEEF)
// and the volume still mounts and reads, because the source
// verifies none of them. NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[(targets|total)' \
//     src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/#\[derive(Drop)\]//' > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on tests/differential.rs \
//     -o /tmp/diff-exfat && timeout 60 /tmp/diff-exfat
// (Delete tests/lib.rs afterwards; it is generated.)
//
// Layout: 512-byte sectors, 1 sector/cluster, FAT at sector
// 24 (8 sectors, 2 FATs; the second is 0xFF garbage and is
// never read), cluster heap at sector 40, 128 clusters,
// volume 168 sectors. Root directory chain clusters
// 2 -> 16 -> 17. Root entry stream offsets: bitmap 0,
// upcase 32, label 64, hello.txt 96 (cluster 5, 17 bytes),
// sub 192 (dir, cluster 6; nested.txt cluster 7 inside),
// contig.bin 288 (clusters 8-9 contiguous/NoFatChain, 700
// bytes, FAT[8] = EOF), chain.bin 384 (10 -> 11, 700),
// empty.txt 480 (cluster 0, 0 bytes), valid.bin 576
// (cluster 13, data 10 / valid 3), deleted ghost.txt 672,
// a-very-long-file-name.txt 768 (cluster 14), café.txt 896
// (cluster 15). Append area for crafted sets starts at root
// stream offset 992; root capacity is 1536.
#[path = "lib.rs"]
mod lib;
use lib::*;
use std::rc::Rc;

const HEAP: usize = 40;
fn coff(c: u32) -> usize { (HEAP + (c as usize - 2)) * 512 }
fn wr16(img: &mut [u8], off: usize, v: u16) { img[off..off + 2].copy_from_slice(&v.to_le_bytes()); }
fn wr32(img: &mut [u8], off: usize, v: u32) { img[off..off + 4].copy_from_slice(&v.to_le_bytes()); }
fn wr64(img: &mut [u8], off: usize, v: u64) { img[off..off + 8].copy_from_slice(&v.to_le_bytes()); }
fn units(s: &str) -> Vec<u16> { s.encode_utf16().collect() }

fn fat_set(img: &mut [u8], cluster: u32, v: u32) {
    wr32(img, 24 * 512 + cluster as usize * 4, v);
}
fn write_root(img: &mut [u8], mut off: usize, bytes: &[u8]) {
    for &b in bytes {
        let c = [2u32, 16, 17][off / 512];
        img[coff(c) + off % 512] = b;
        off += 1;
    }
}
fn append_root(img: &mut [u8], bytes: &[u8]) { write_root(img, 992, bytes); }

fn upcase_bytes(custom: &[(u16, u16)], zero_run_prefix: bool) -> Vec<u8> {
    let mut table: Vec<u16> = (0..65536u32).map(|c| {
        if (0x61..=0x7A).contains(&c) { (c - 32) as u16 } else { c as u16 }
    }).collect();
    for &(cp, up) in custom { table[cp as usize] = up; }
    let mut words: Vec<u16> = Vec::new();
    if zero_run_prefix { words.extend([0xFFFF, 0]); }
    let mut i = 0usize;
    while i < 65536 {
        if table[i] as usize == i {
            let start = i;
            while i < 65536 && table[i] as usize == i { i += 1; }
            let run = i - start;
            if run >= 3 { words.extend([0xFFFF, run as u16]); }
            else { for k in start..i { words.push(table[k]); } }
        } else { words.push(table[i]); i += 1; }
    }
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn sys_entry(t: u8, first: u32, len: u64) -> Vec<u8> {
    let mut e = vec![0u8; 32];
    e[0] = t;
    e[4..8].copy_from_slice(&0xDEADBEEFu32.to_le_bytes()); // TableChecksum garbage
    e[20..24].copy_from_slice(&first.to_le_bytes());
    e[24..32].copy_from_slice(&len.to_le_bytes());
    e
}
fn label_entry(units: &[u16], count: u8) -> Vec<u8> {
    let mut e = vec![0u8; 32];
    e[0] = 0x83;
    e[1] = count;
    for (k, u) in units.iter().take(11).enumerate() {
        e[2 + k * 2..4 + k * 2].copy_from_slice(&u.to_le_bytes());
    }
    e
}
fn file_set(name: &[u16], attrs: u16, flags: u8, first: u32, data_len: u64, valid_len: u64) -> Vec<u8> {
    let name_entries = name.len().div_ceil(15);
    let mut out = vec![0u8; (2 + name_entries) * 32];
    out[0] = 0x85;
    out[1] = (1 + name_entries) as u8;
    out[2..4].copy_from_slice(&0xBEEFu16.to_le_bytes()); // SetChecksum garbage
    out[4..6].copy_from_slice(&attrs.to_le_bytes());
    out[8..12].copy_from_slice(&0xFFFFFFFFu32.to_le_bytes()); // timestamps garbage
    let s = 32;
    out[s] = 0xC0;
    out[s + 1] = flags;
    out[s + 3] = name.len() as u8;
    out[s + 4..s + 6].copy_from_slice(&0x1234u16.to_le_bytes()); // NameHash garbage
    out[s + 8..s + 16].copy_from_slice(&valid_len.to_le_bytes());
    out[s + 20..s + 24].copy_from_slice(&first.to_le_bytes());
    out[s + 24..s + 32].copy_from_slice(&data_len.to_le_bytes());
    for (k, chunk) in name.chunks(15).enumerate() {
        let e = 64 + k * 32;
        out[e] = 0xC1;
        for (j, u) in chunk.iter().enumerate() {
            out[e + 2 + j * 2..e + 4 + j * 2].copy_from_slice(&u.to_le_bytes());
        }
    }
    out
}

fn base_image() -> Vec<u8> {
    let mut img = vec![0u8; 168 * 512];
    img[0..3].copy_from_slice(&[0xEB, 0x76, 0x90]);
    img[3..11].copy_from_slice(b"EXFAT   ");
    wr64(&mut img, 72, 168); // volume_length
    wr32(&mut img, 80, 24); // fat_offset
    wr32(&mut img, 84, 8); // fat_length
    wr32(&mut img, 88, HEAP as u32); // heap_offset
    wr32(&mut img, 92, 128); // cluster_count
    wr32(&mut img, 96, 2); // root_cluster
    img[108] = 9; // bytes_per_sector_shift
    img[109] = 0; // sectors_per_cluster_shift
    img[110] = 2; // number_of_fats
    img[112] = 50; // percent_in_use
    img[510] = 0x55;
    img[511] = 0xAA;
    for b in &mut img[32 * 512..40 * 512] { *b = 0xFF; } // second FAT garbage
    for (c, v) in [(0, 0xFFFFFFF8), (1, 0xFFFFFFFF), (2, 16), (3, 0xFFFFFFFF),
                   (4, 0xFFFFFFFF), (5, 0xFFFFFFFF), (6, 0xFFFFFFFF), (7, 0xFFFFFFFF),
                   (8, 0xFFFFFFFF), (9, 0xFFFFFFFF), (10, 11), (11, 0xFFFFFFFF),
                   (13, 0xFFFFFFFF), (14, 0xFFFFFFFF), (15, 0xFFFFFFFF), (16, 17),
                   (17, 0xFFFFFFFF), (128, 129), (129, 0xFFFFFFFF)] {
        fat_set(&mut img, c, v);
    }
    // Root directory stream.
    let mut root = Vec::new();
    root.extend(sys_entry(0x81, 3, 16)); // bitmap
    let up = upcase_bytes(&[], false);
    root.extend(sys_entry(0x82, 4, up.len() as u64)); // upcase
    root.extend(label_entry(&units("LENA"), 4));
    root.extend(file_set(&units("hello.txt"), 0x20, 1, 5, 17, 17));
    root.extend(file_set(&units("sub"), 0x10, 1, 6, 512, 512));
    root.extend(file_set(&units("contig.bin"), 0x20, 3, 8, 700, 700)); // NoFatChain
    root.extend(file_set(&units("chain.bin"), 0x20, 1, 10, 700, 700));
    root.extend(file_set(&units("empty.txt"), 0x20, 0, 0, 0, 0));
    root.extend(file_set(&units("valid.bin"), 0x20, 1, 13, 10, 3));
    let mut ghost = file_set(&units("ghost.txt"), 0x20, 1, 5, 17, 17);
    ghost[0] = 0x05; ghost[32] = 0x40; ghost[64] = 0x41;
    root.extend(ghost);
    root.extend(file_set(&units("a-very-long-file-name.txt"), 0x20, 1, 14, 4, 4));
    root.extend(file_set(&units("caf\u{e9}.txt"), 0x20, 1, 15, 4, 4));
    assert_eq!(root.len(), 992);
    write_root(&mut img, 0, &root);
    // Bitmap + upcase data.
    img[coff(3)..coff(3) + 16].copy_from_slice(&[0xFF; 16]);
    img[coff(4)..coff(4) + up.len()].copy_from_slice(&up);
    // Subdirectory + file data.
    let sub = file_set(&units("nested.txt"), 0x20, 1, 7, 5, 5);
    img[coff(6)..coff(6) + sub.len()].copy_from_slice(&sub);
    img[coff(5)..coff(5) + 17].copy_from_slice(b"hello exfat world");
    img[coff(7)..coff(7) + 5].copy_from_slice(b"nest\n");
    for (c, b) in [(8, b'A'), (9, b'B'), (10, b'C'), (11, b'D'), (128, b'E'), (129, b'F')] {
        for x in &mut img[coff(c)..coff(c) + 512] { *x = b; }
    }
    img[coff(13)..coff(13) + 10].copy_from_slice(b"0123456789");
    img[coff(14)..coff(14) + 4].copy_from_slice(b"long");
    img[coff(15)..coff(15) + 4].copy_from_slice(b"cafe");
    img
}
fn mount(img: Vec<u8>) -> ExFatFs { ExFatFs::new(img, 512, 1 << 30).unwrap() }
fn mount_err(img: Vec<u8>) -> Option<FsError> { ExFatFs::new(img, 512, 1 << 30).err() }

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        if !ok { println!("FAIL {name}"); } assert!(ok); pass += 1; println!("PASS {name}");
    };
    let fs = mount(base_image());

    check("name-root-label", fs.fs_name() == "exfat" && fs.fs_root().as_u64() == 2
        && fs.volume_label == "LENA");
    check("root-listing", fs.list_dir("").unwrap() == ["hello.txt", "sub", "contig.bin",
        "chain.bin", "empty.txt", "valid.bin", "a-very-long-file-name.txt", "caf\u{e9}.txt"]
        && fs.list_dir("/").unwrap().len() == 8
        && fs.list_dir("/sub").unwrap() == ["nested.txt"]);
    check("read-basic", fs.read_file("/hello.txt").unwrap() == b"hello exfat world"
        && fs.read_file("HELLO.TXT").unwrap() == b"hello exfat world"
        && fs.read_file("/sub/nested.txt").unwrap() == b"nest\n"
        && fs.read_file("/A-VERY-LONG-FILE-NAME.TXT").unwrap() == b"long"
        && fs.read_file("/empty.txt").unwrap().is_empty());
    check("checksums-not-verified", fs.read_file("/hello.txt").is_ok()
        && name_hash(&[0x41, 0x42]) == 0x8062
        && set_checksum(&[0x85, 2, 0xFF, 0xFF, 0x10]) == 0x4032);
    let mut img = base_image();
    for b in &mut img[11..64] { *b = 0xAA; } // must-be-zero field
    wr16(&mut img, 104, 0xFFFF); // revision
    img[112] = 255; // percent_in_use
    for b in &mut img[11 * 512..12 * 512] { *b = 0xAA; } // boot checksum sector
    check("boot-region-garbage-ignored",
        mount(img).read_file("/hello.txt").unwrap() == b"hello exfat world");
    check("contig-vs-chain", fs.read_file("/contig.bin").unwrap()
            == [vec![b'A'; 512], vec![b'B'; 188]].concat()
        && fs.read_file("/chain.bin").unwrap()
            == [vec![b'C'; 512], vec![b'D'; 188]].concat());
    check("valid-len-ignored", fs.read_file("/valid.bin").unwrap() == b"0123456789");
    check("upcase-table-is-the-volume's", fs.read_file("/CAF\u{e9}.TXT").unwrap() == b"cafe"
        && fs.read_file("/CAF\u{c9}.TXT") == Err(FsError::NotFound));
    check("resolve-quirks", fs.read_file("//hello.txt/").is_ok()
        && fs.read_file("/hello.txt/nested") == Err(FsError::NotDirectory)
        && fs.read_file("/.") == Err(FsError::NotFound)
        && fs.read_file("/sub\\nested.txt") == Err(FsError::NotFound)
        && fs.read_file("") == Err(FsError::IsDirectory)
        && fs.read_file("/sub") == Err(FsError::IsDirectory)
        && fs.list_dir("/hello.txt") == Err(FsError::NotDirectory)
        && fs.read_file("/ghost.txt") == Err(FsError::NotFound));
    // Trait fs_read: one cluster, no size, no NoFatChain.
    let mut buf = vec![0u8; 700];
    let n = fs.fs_read(INode::new(10), 0, &mut buf).unwrap();
    check("fs-read-one-cluster", n == 512 && buf[..512] == vec![b'C'; 512]
        && fs.fs_read(INode::new(8), 512, &mut buf).unwrap() == 0 // contig: FAT says EOF
        && fs.fs_read(INode::new(10), 600, &mut buf[..200]).unwrap() == 200
        && buf[..200] == vec![b'D'; 200]);
    let mut buf = vec![0u8; 64];
    check("fs-read-past-eof-slack", fs.fs_read(INode::new(5), 100, &mut buf).unwrap() == 64
        && fs.fs_read(INode::new(5), 512, &mut buf).unwrap() == 0
        && fs.fs_read(INode::new(5), 100000, &mut buf).unwrap() == 0
        && fs.fs_read(INode::new(2), 0, &mut buf).unwrap() == 64 && buf[0] == 0x81
        && fs.fs_read(INode::new(0), 0, &mut buf) == Err(FsError::InvalidArgument)
        && fs.fs_read(INode::new(1), 0, &mut buf) == Err(FsError::InvalidArgument)
        && fs.fs_read(INode::new(999), 0, &mut buf) == Err(FsError::IoError)
        && fs.fs_read(INode::new(999), 512, &mut buf).unwrap() == 0);
    // (INode 2^32+5 truncating to cluster 5 was pinned
    // here; fixed round 30 prove, see huge-inode-refused.)
    let md_root = fs.fs_read_metadata(INode::new(2)).unwrap();
    let md_sub = fs.fs_read_metadata(INode::new(6)).unwrap();
    let md_none = fs.fs_read_metadata(INode::new(999)).unwrap();
    check("metadata-fabricated", md_root.file_type == FileType::Directory && md_root.size == 0
        && md_sub.file_type == FileType::Regular && md_sub.size == 512
        && md_none.file_type == FileType::Regular && md_none.size == 512 && md_none.blocks == 1
        && md_none.permissions.owner_write && md_none.created == 0 && md_none.uid == 0);
    check("trait-lookup-readdir", fs.fs_lookup(INode::new(2), "HELLO.TXT").unwrap().as_u64() == 5
        && fs.fs_lookup(INode::new(2), "empty.txt").unwrap().as_u64() == 0
        && fs.fs_lookup(INode::new(0), "hello.txt") == Err(FsError::NotFound)
        && fs.fs_read_dir(INode::new(0)).unwrap().is_empty()
        && fs.fs_read_dir(INode::new(999)).unwrap().is_empty()
        && fs.fs_read_dir(INode::new(2)).unwrap().len() == 8);
    check("read-only-stubs", fs.fs_write(INode::new(5), 0, b"x") == Err(FsError::ReadOnly)
        && fs.fs_create(INode::new(2), "x", FileType::Regular) == Err(FsError::ReadOnly)
        && fs.fs_remove(INode::new(2), "hello.txt") == Err(FsError::ReadOnly)
        && fs.fs_write_metadata(INode::new(5), &md_root) == Err(FsError::ReadOnly));
    // Paged reader.
    let fsr = Rc::new(mount(base_image()));
    let mut pf = fsr.open_paged("/contig.bin").unwrap();
    let mut buf = vec![0u8; 700];
    pf.read_exact(&mut buf).unwrap();
    check("paged-contig-seek", pf.size() == 700
        && buf == [vec![b'A'; 512], vec![b'B'; 188]].concat()
        && pf.read(&mut buf).unwrap() == 0);
    pf.seek(600);
    let mut small = [0u8; 10];
    check("paged-seek-back", pf.read(&mut small).unwrap() == 10 && small == [b'B'; 10]
        && matches!(fsr.open_paged("/sub"), Err(FsError::IsDirectory))
        && matches!(fsr.open_paged("/"), Err(FsError::IsDirectory)));
    let mut img = base_image();
    fat_set(&mut img, 10, 0xFFFFFFFF); // chain.bin truncated to one cluster
    let fsr2 = Rc::new(mount(img));
    let mut pf2 = fsr2.open_paged("/chain.bin").unwrap();
    let mut buf = vec![0u8; 700];
    check("paged-truncated-short-read", pf2.read(&mut buf).unwrap() == 512
        && pf2.read(&mut buf).unwrap() == 0
        && pf2.read_exact(&mut [0u8; 1]) == Err(FsError::IoError)
        && fsr2.read_file("/chain.bin") == Err(FsError::IoError));

    // --- crafted directory sets (append area) ---
    let mut img = base_image();
    append_root(&mut img, &file_set(&units("hello.txt"), 0x20, 1, 14, 4, 4));
    let f = mount(img);
    check("duplicate-name-first-wins", f.read_file("/hello.txt").unwrap() == b"hello exfat world"
        && f.list_dir("").unwrap().iter().filter(|n| *n == "hello.txt").count() == 2);
    let mut img = base_image();
    append_root(&mut img, &file_set(&units("."), 0x20, 1, 5, 17, 17));
    let f = mount(img);
    check("crafted-dot-resolves", f.read_file("/.").unwrap() == b"hello exfat world"
        && f.read_file("/./hello.txt") == Err(FsError::NotDirectory));
    let mut img = base_image();
    append_root(&mut img, &file_set(&[0x61, 0x2F, 0x62], 0x20, 1, 5, 17, 17));
    let f = mount(img);
    check("slash-in-name", f.list_dir("").unwrap().contains(&"a/b".to_string())
        && f.read_file("/a/b") == Err(FsError::NotFound));
    let mut img = base_image();
    append_root(&mut img, &file_set(&[0xD800, 0x2E, 0x74, 0x78, 0x74], 0x20, 1, 5, 17, 17));
    let f = mount(img);
    check("lone-surrogate-name", f.list_dir("").unwrap().contains(&"\u{fffd}.txt".to_string())
        && f.read_file("/\u{fffd}.txt") == Err(FsError::NotFound));
    let mut img = base_image();
    append_root(&mut img, &file_set(&units("\u{1f600}.txt"), 0x20, 1, 5, 17, 17));
    check("surrogate-pair-name", mount(img).read_file("/\u{1f600}.txt").is_ok());
    let mut img = base_image();
    let mut sets = file_set(&[], 0x20, 1, 5, 17, 17);
    sets.extend(file_set(&units("hidden.txt"), 0x26, 1, 5, 17, 17)); // hidden+system+archive
    append_root(&mut img, &sets);
    let f = mount(img);
    check("empty-and-hidden-names", f.list_dir("").unwrap().contains(&String::new())
        && f.read_file("/hidden.txt").is_ok());
    let mut img = base_image();
    let mut bad = file_set(&units("nostream.txt"), 0x20, 1, 5, 17, 17);
    bad[32] = 0xC1; // first secondary is not the stream extension
    let mut short = file_set(&units("shortname.txt"), 0x20, 1, 5, 17, 17);
    short[32 + 3] = 20; // NameLength past the name entries present
    bad.extend(short);
    append_root(&mut img, &bad);
    let f = mount(img);
    check("malformed-sets-skipped", f.read_file("/nostream.txt") == Err(FsError::NotFound)
        && f.read_file("/shortname.txt") == Err(FsError::NotFound)
        && f.list_dir("").unwrap().len() == 8);
    let mut img = base_image();
    let mut swallow = file_set(&units("swallow.txt"), 0x20, 1, 5, 17, 17);
    swallow[1] = 5; // SecondaryCount larger than the set
    swallow.extend(vec![0u8; 64]);
    swallow.extend(file_set(&units("after.txt"), 0x20, 1, 5, 17, 17));
    append_root(&mut img, &swallow);
    let f = mount(img);
    check("secondary-count-swallows", f.read_file("/swallow.txt").is_ok()
        && f.read_file("/after.txt") == Err(FsError::NotFound));
    let mut img = base_image();
    let mut sets = vec![0u8; 32]; // end marker
    sets.extend(file_set(&units("afterend.txt"), 0x20, 1, 5, 17, 17));
    append_root(&mut img, &sets);
    check("end-marker-stops-scan",
        mount(img).read_file("/afterend.txt") == Err(FsError::NotFound));
    let mut img = base_image();
    let mut trunc = vec![0u8; 32];
    trunc[0] = 0x85; trunc[1] = 2;
    write_root(&mut img, 1504, &trunc); // truncated set at end of root chain
    check("truncated-set-at-end", mount(img).list_dir("").unwrap().len() == 8);
    let mut img = base_image();
    let mut sets = file_set(&units("nowhere"), 0x10, 1, 999, 512, 512);
    sets.extend(file_set(&units("lost.bin"), 0x20, 1, 999, 10, 10));
    sets.extend(file_set(&units("nocluster.bin"), 0x20, 0, 0, 10, 10));
    append_root(&mut img, &sets);
    let f = mount(img);
    check("nowhere-clusters", f.list_dir("/nowhere").unwrap().is_empty()
        && f.read_file("/lost.bin") == Err(FsError::IoError)
        && f.read_file("/nocluster.bin") == Err(FsError::IoError));
    // Chain corruption.
    let mut img = base_image();
    fat_set(&mut img, 11, 10); // cycle
    write_root(&mut img, 384 + 32 + 24, &100000u64.to_le_bytes());
    check("file-chain-cycle", mount(img).read_file("/chain.bin") == Err(FsError::IoError));
    let mut img = base_image();
    fat_set(&mut img, 6, 6); // subdir cycle
    check("dir-chain-cycle",
        mount(img).list_dir("/sub") == Err(FsError::InvalidFilesystem));
    let mut img = base_image();
    fat_set(&mut img, 17, 2); // root cycle
    check("root-chain-cycle-mount", mount_err(img) == Some(FsError::InvalidFilesystem));
    let mut img = base_image();
    fat_set(&mut img, 2, 0xFFFFFFF7); // bad-cluster marker ends root chain
    check("bad-marker-truncates-dir", mount(img).list_dir("").unwrap()
        == ["hello.txt", "sub", "contig.bin", "chain.bin"]);
    let mut img = base_image();
    write_root(&mut img, 96 + 32 + 24, &(64 * 1024 * 1024 + 1u64).to_le_bytes());
    check("read-file-cap", mount(img).read_file("/hello.txt") == Err(FsError::OutOfMemory));
    let mut img = base_image();
    write_root(&mut img, 96 + 32 + 24, &(64 * 1024 * 1024u64).to_le_bytes());
    check("read-file-at-cap", mount(img).read_file("/hello.txt") == Err(FsError::IoError));

    // --- mount validation ---
    let mut img = base_image(); img[3] = b'X';
    check("bad-signature", mount_err(img) == Some(FsError::InvalidFilesystem));
    let mut img = base_image(); img[511] = 0;
    check("bad-boot-signature", mount_err(img) == Some(FsError::InvalidFilesystem));
    let mut img = base_image(); img[108] = 8;
    let mut img2 = base_image(); img2[108] = 13;
    let mut img3 = base_image(); img3[108] = 10; // 1024-byte sectors, 512 device
    check("sector-shift-validation", mount_err(img) == Some(FsError::InvalidFilesystem)
        && mount_err(img2) == Some(FsError::InvalidFilesystem)
        && mount_err(img3) == Some(FsError::InvalidFilesystem)
        && ExFatFs::new(base_image(), 4096, 1 << 30).err() == Some(FsError::IoError));
    let mut img = base_image(); img[109] = 17;
    let mut img2 = base_image(); img2[110] = 0;
    let mut img3 = base_image(); img3[110] = 3;
    check("cluster-and-fat-count-validation",
        mount_err(img) == Some(FsError::InvalidFilesystem)
        && mount_err(img2) == Some(FsError::InvalidFilesystem)
        && mount_err(img3) == Some(FsError::InvalidFilesystem));
    let mut img = base_image(); wr64(&mut img, 72, 0);
    let mut img2 = base_image(); wr32(&mut img2, 80, 23);
    let mut img3 = base_image(); wr32(&mut img3, 84, 0);
    let mut img4 = base_image(); wr32(&mut img4, 88, 39); // heap overlaps FATs
    check("geometry-validation", mount_err(img) == Some(FsError::InvalidFilesystem)
        && mount_err(img2) == Some(FsError::InvalidFilesystem)
        && mount_err(img3) == Some(FsError::InvalidFilesystem)
        && mount_err(img4) == Some(FsError::InvalidFilesystem));
    let mut img = base_image(); wr32(&mut img, 92, 0);
    let mut img2 = base_image(); wr32(&mut img2, 92, 0xFFFFFFF6);
    let mut img3 = base_image(); wr32(&mut img3, 96, 1);
    let mut img4 = base_image(); wr32(&mut img4, 96, 130);
    let mut img5 = base_image(); wr64(&mut img5, 72, 100); // heap ends past volume
    check("cluster-count-and-root-validation",
        mount_err(img) == Some(FsError::InvalidFilesystem)
        && mount_err(img2) == Some(FsError::InvalidFilesystem)
        && mount_err(img3) == Some(FsError::InvalidFilesystem)
        && mount_err(img4) == Some(FsError::InvalidFilesystem)
        && mount_err(img5) == Some(FsError::InvalidFilesystem));
    let mut img = base_image();
    wr32(&mut img, 84, 32769); wr32(&mut img, 88, 40000); wr64(&mut img, 72, 50000);
    check("fat-cache-cap", mount_err(img) == Some(FsError::InvalidFilesystem)
        && ExFatFs::new(base_image(), 512, 16 * 1024 * 1024).err()
            == Some(FsError::InvalidFilesystem)
        && ExFatFs::new(base_image(), 512, 16 * 1024 * 1024 + 4096).is_ok());
    check("truncated-image", mount_err(vec![0u8; 0]) == Some(FsError::IoError)
        && mount_err(base_image()[..512].to_vec()) == Some(FsError::IoError));
    let mut img = base_image(); wr64(&mut img, 72, 10_000_000); // volume >> image
    check("volume-length-not-checked-against-device",
        mount(img).read_file("/hello.txt").is_ok());
    let mut img = base_image(); img[109] = 16; wr64(&mut img, 72, 100_000_000);
    check("huge-cluster-geometry-then-io", mount_err(img) == Some(FsError::IoError));
    // Short FAT: mounts; chains past the cached FAT truncate.
    let mut img = base_image();
    append_root(&mut img, &file_set(&units("bigcl.bin"), 0x20, 1, 128, 700, 700));
    let ok = mount(img.clone()).read_file("/bigcl.bin").unwrap().len() == 700;
    wr32(&mut img, 84, 1); // fat_length 1 sector = 128 entries
    check("short-fat-mounts", ok
        && mount(img).read_file("/bigcl.bin") == Err(FsError::IoError));
    // Bitmap / upcase presence, size, duplicates, hiding.
    let mut img = base_image(); write_root(&mut img, 0, &[0xA0]);
    let mut img2 = base_image(); write_root(&mut img2, 32, &[0xA0]);
    let mut img3 = base_image(); write_root(&mut img3, 24, &15u64.to_le_bytes());
    check("system-entries-mandatory", mount_err(img) == Some(FsError::InvalidFilesystem)
        && mount_err(img2) == Some(FsError::InvalidFilesystem)
        && mount_err(img3) == Some(FsError::InvalidFilesystem));
    let mut img = base_image();
    append_root(&mut img, &sys_entry(0x81, 3, 1)); // duplicate bitmap, last wins
    let mut img2 = base_image();
    write_root(&mut img2, 24, &1u64.to_le_bytes());
    append_root(&mut img2, &sys_entry(0x81, 3, 16));
    check("duplicate-system-entry-last-wins",
        mount_err(img) == Some(FsError::InvalidFilesystem)
        && mount(img2).read_file("/hello.txt").is_ok());
    let mut img = base_image();
    write_root(&mut img, 0, &[0xA0]); // hide the real bitmap entry
    let mut hidden = vec![0u8; 32];
    hidden[0] = 0x05; hidden[1] = 2; // deleted set header
    hidden.extend(sys_entry(0x81, 3, 16)); // its "secondary" is a bitmap entry
    hidden.extend(vec![0u8; 32]);
    append_root(&mut img, &hidden);
    check("bitmap-inside-deleted-set-found", mount(img).read_file("/hello.txt").is_ok());
    let mut img = base_image();
    append_root(&mut img, &label_entry(&units("ABCDEFGHIJK"), 20));
    check("label-count-truncated", mount(img).volume_label == "ABCDEFGHIJK");
    // System tables are read FAT-chained, never contiguous.
    let mut padded = upcase_bytes(&[], false);
    while padded.len() < 600 { padded.extend([0xFF, 0xFF, 0, 0]); }
    let mut img = base_image();
    write_root(&mut img, 32 + 20, &18u32.to_le_bytes());
    write_root(&mut img, 32 + 24, &600u64.to_le_bytes());
    img[coff(18)..coff(18) + 512].copy_from_slice(&padded[..512]);
    img[coff(19)..coff(19) + 88].copy_from_slice(&padded[512..600]);
    fat_set(&mut img, 18, 0xFFFFFFFF); // contiguous on disk, not chained
    let unchained = mount_err(img.clone());
    fat_set(&mut img, 18, 19);
    check("upcase-read-fat-chained", unchained == Some(FsError::IoError)
        && mount(img).read_file("/hello.txt").is_ok());
    // Upcase decompression validation.
    let up_len = upcase_bytes(&[], false).len() as u64;
    let mut img = base_image();
    write_root(&mut img, 32 + 24, &(up_len + 1).to_le_bytes()); // odd length
    let mut img2 = base_image();
    write_root(&mut img2, 32 + 24, &(up_len - 2).to_le_bytes()); // dangling run
    check("upcase-odd-and-dangling", mount_err(img) == Some(FsError::InvalidFilesystem)
        && mount_err(img2) == Some(FsError::InvalidFilesystem));
    let mut img = base_image();
    let words: Vec<u8> = [0xFFFFu16, 65535, 0xFFFF, 2].iter()
        .flat_map(|w| w.to_le_bytes()).collect();
    img[coff(4)..coff(4) + words.len()].copy_from_slice(&words);
    write_root(&mut img, 32 + 24, &(words.len() as u64).to_le_bytes());
    check("upcase-run-overflow", mount_err(img) == Some(FsError::InvalidFilesystem));
    let mut img = base_image();
    let bad = upcase_bytes(&[(0x61, 0x61)], false); // 'a' not mapped to 'A'
    img[coff(4)..coff(4) + bad.len()].copy_from_slice(&bad);
    write_root(&mut img, 32 + 24, &(bad.len() as u64).to_le_bytes());
    let mut img2 = base_image();
    let zr = upcase_bytes(&[], true); // identity run of length 0 up front
    img2[coff(4)..coff(4) + zr.len()].copy_from_slice(&zr);
    write_root(&mut img2, 32 + 24, &(zr.len() as u64).to_le_bytes());
    let mut img3 = base_image();
    let custom = upcase_bytes(&[(0xE9, 0xC9)], false); // é -> É
    img3[coff(4)..coff(4) + custom.len()].copy_from_slice(&custom);
    write_root(&mut img3, 32 + 24, &(custom.len() as u64).to_le_bytes());
    check("upcase-mandatory-and-custom", mount_err(img) == Some(FsError::InvalidFilesystem)
        && mount(img2).read_file("/hello.txt").is_ok()
        && mount(img3).read_file("/CAF\u{c9}.TXT").unwrap() == b"cafe");
    // Round 30: absurd bitmap/upcase DataLength was a
    // process abort (Vec::with_capacity(len) before any
    // chain check); now refused before allocating.
    // Jeff boundary: bitmap need 16, cap 16+512=528;
    // upcase cap 262144; type extremes 2^62/u64::MAX.
    let mut img = base_image();
    write_root(&mut img, 24, &(1u64 << 62).to_le_bytes());
    let mut img2 = base_image();
    write_root(&mut img2, 24, &529u64.to_le_bytes());
    let mut img3 = base_image();
    write_root(&mut img3, 32 + 24, &u64::MAX.to_le_bytes());
    let mut img4 = base_image();
    write_root(&mut img4, 32 + 24, &262145u64.to_le_bytes());
    check("absurd-system-length-refused",
        mount_err(img) == Some(FsError::InvalidFilesystem)
        && mount_err(img2) == Some(FsError::InvalidFilesystem)
        && mount_err(img3) == Some(FsError::InvalidFilesystem)
        && mount_err(img4) == Some(FsError::InvalidFilesystem));
    // Path/component caps and huge fs_read offset (was a
    // cyclic-chain walk): boundary 4096/4097, 128/129
    // components, offset u64::MAX, halfway 2^63.
    let fs = mount(base_image());
    let long_path = format!("/{}", "a".repeat(4095));
    let long_path2 = format!("/{}", "a".repeat(4096));
    let deep_ok = "/a".repeat(128);
    let deep_bad = "/a".repeat(129);
    let mut buf = [0u8; 16];
    check("path-and-offset-caps",
        fs.read_file(&long_path) == Err(FsError::NotFound)
        && fs.read_file(&long_path2) == Err(FsError::InvalidArgument)
        && fs.read_file(&deep_ok) == Err(FsError::NotFound)
        && fs.read_file(&deep_bad) == Err(FsError::InvalidArgument)
        && fs.fs_read(INode::new(5), u64::MAX, &mut buf) == Ok(0)
        && fs.fs_read(INode::new(5), 1u64 << 63, &mut buf) == Ok(0)
        && fs.fs_lookup(fs.fs_root(), &"a".repeat(1025))
            == Err(FsError::InvalidArgument));
    // Round 30 prove: INode above u32::MAX must not
    // truncate to a low cluster (2^32+5 was cluster 5,
    // hello.txt; 2^32+2 was the root). Jeff boundary:
    // u32::MAX itself is a (nonexistent) cluster, not
    // InvalidArgument from the width guard.
    let fs = mount(base_image());
    let mut buf = [0u8; 16];
    check("huge-inode-refused",
        fs.fs_read(INode::new(4294967301), 0, &mut buf)
            == Err(FsError::InvalidArgument)
        && fs.fs_read(INode::new(u64::MAX), 0, &mut buf)
            == Err(FsError::InvalidArgument)
        && fs.fs_lookup(INode::new(4294967298), "hello.txt")
            == Err(FsError::InvalidArgument)
        && fs.fs_read_dir(INode::new(4294967298))
            == Err(FsError::InvalidArgument));
    // Seeded-random malformed geometry: mount must error
    // or mount, never panic (overflow-checks on).
    check("seeded-random-geometry-no-panic", {
        let mut s = 0x9E3779B9u32;
        let mut ok = true;
        for _ in 0..128 {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut img = base_image();
            let field = 72 + ((s >> 16) % 40) as usize;
            img[field] = (s >> 24) as u8;
            let _ = ExFatFs::new(img, 512, 1 << 30);
            ok = true;
        }
        ok
    });

    println!("{pass}/{} passed", pass);
}
