// Differential vectors for src/lib.rt. Round 31: pins
// inverted to the fixed behaviour (128-byte metadata no
// panic, no INode truncation, no logical wrap, group/table
// range checks, geometry rejects) plus Jeff's testing
// method (boundary limit-1/limit/limit+1, seeded random
// in/above/below, storage-type extremes + halfway).
// the synthetic image is hand-built below from the ext4
// on-disk layout (superblock at byte 1024, 1024-byte blocks,
// 256-byte inodes, 32-byte descriptors, one group, GDT at
// block 2, inode table at block 5) and cross-checked
// 20 Dec 2026 against real mkfs.ext4 images (default 4K,
// -b 1024, -b 1024 -I 128; populated with debugfs): unlike
// ext2, group descriptors are read in byte units, so the
// spec-correct images mount and read (see lib.rt header and
// README). Expected values encode as-is behaviour, findings
// included. NOT run against Rattle.
//   { grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on \
//     tests/differential.rs -o /tmp/diff-ext4 && timeout 60 /tmp/diff-ext4
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

const BS: usize = 1024;
const EXTENTS_FL: u32 = 0x0008_0000;
fn wr16(img: &mut [u8], off: usize, v: u16) { img[off..off + 2].copy_from_slice(&v.to_le_bytes()); }
fn wr32(img: &mut [u8], off: usize, v: u32) { img[off..off + 4].copy_from_slice(&v.to_le_bytes()); }
fn sb32(img: &mut [u8], off: usize, v: u32) { wr32(img, 1024 + off, v); }
fn sb16(img: &mut [u8], off: usize, v: u16) { wr16(img, 1024 + off, v); }
fn ioff(num: u32) -> usize { 5 * BS + (num as usize - 1) * 256 }
fn put(img: &mut [u8], blk: usize, data: &[u8]) {
    img[blk * BS..blk * BS + data.len()].copy_from_slice(data);
}

/// Inode with an extent header (depth 0) in i_block.
fn inode_ext(img: &mut [u8], num: u32, mode: u16, size: u64, exts: &[(u32, u16, u32)]) {
    let o = ioff(num);
    wr16(img, o, mode);
    wr32(img, o + 4, size as u32);
    wr32(img, o + 108, (size >> 32) as u32); // size high (regular only)
    wr16(img, o + 26, 1); // links
    wr32(img, o + 32, EXTENTS_FL);
    wr16(img, o + 40, 0xF30A);
    wr16(img, o + 42, exts.len() as u16);
    wr16(img, o + 44, 4); // eh_max
    wr16(img, o + 46, 0); // depth
    for (i, (logical, len, phys)) in exts.iter().enumerate() {
        let e = o + 52 + i * 12;
        wr32(img, e, *logical);
        wr16(img, e + 4, *len);
        wr16(img, e + 6, 0); // phys hi
        wr32(img, e + 8, *phys);
    }
}
/// Inode whose extent tree is depth 1, index -> leaf block.
fn inode_ext1(img: &mut [u8], num: u32, mode: u16, size: u64, leaf: u32) {
    inode_ext(img, num, mode, size, &[]);
    let o = ioff(num);
    wr16(img, o + 42, 1);
    wr16(img, o + 46, 1);
    wr32(img, o + 52, 0); // ei_block
    wr32(img, o + 56, leaf); // ei_leaf_lo
    wr16(img, o + 60, 0); // ei_leaf_hi
}
fn leaf_block(img: &mut [u8], blk: usize, exts: &[(u32, u16, u32)]) {
    let o = blk * BS;
    wr16(img, o, 0xF30A);
    wr16(img, o + 2, exts.len() as u16);
    wr16(img, o + 4, 84);
    for (i, (logical, len, phys)) in exts.iter().enumerate() {
        let e = o + 12 + i * 12;
        wr32(img, e, *logical);
        wr16(img, e + 4, *len);
        wr32(img, e + 8, *phys);
    }
}
fn fast_link(img: &mut [u8], num: u32, target: &[u8]) {
    let o = ioff(num);
    wr16(img, o, 0o120777);
    wr32(img, o + 4, target.len() as u32);
    wr16(img, o + 26, 1);
    img[o + 40..o + 40 + target.len()].copy_from_slice(target);
}
fn dir_block(img: &mut [u8], blk: usize, entries: &[(u32, &[u8], u8)]) {
    let mut off = blk * BS;
    let n = entries.len();
    for (i, (ino, name, ft)) in entries.iter().enumerate() {
        let rec = if i + 1 == n { BS - (off - blk * BS) } else { (8 + name.len() + 3) & !3 };
        wr32(img, off, *ino);
        wr16(img, off + 4, rec as u16);
        img[off + 6] = name.len() as u8;
        img[off + 7] = *ft;
        img[off + 8..off + 8 + name.len()].copy_from_slice(name);
        off += rec;
    }
}

fn base_image() -> Vec<u8> {
    let mut img = vec![0u8; 160 * BS];
    put(&mut img, 0, b"BOOTBLK!");
    // Superblock.
    sb32(&mut img, 0, 64); // inodes_count
    sb32(&mut img, 4, 160); // blocks_count
    sb32(&mut img, 12, 50); // free_blocks lo
    sb32(&mut img, 16, 10); // free_inodes
    sb32(&mut img, 20, 1); // first_data_block
    sb32(&mut img, 24, 0); // log_block_size (1024)
    sb32(&mut img, 28, 0); // log_cluster
    sb32(&mut img, 32, 8192); // blocks_per_group
    sb32(&mut img, 40, 64); // inodes_per_group
    sb16(&mut img, 56, 0xEF53); // magic
    sb16(&mut img, 58, 1); // state: clean
    sb32(&mut img, 76, 1); // rev_level
    sb16(&mut img, 88, 256); // inode_size
    sb32(&mut img, 92, 0x0004 | 0x0020); // compat: journal, dir_index
    sb32(&mut img, 96, 0x0002 | 0x0040 | 0x0080); // incompat: filetype, extents, 64bit
    sb32(&mut img, 100, 0x0400); // ro_compat: metadata_csum
    for i in 0..16 { img[1024 + 104 + i] = (i + 1) as u8; } // uuid
    img[1024 + 120..1024 + 128].copy_from_slice(b"LENAEXT4");
    sb16(&mut img, 254, 32); // desc_size
    // Group descriptor 0 at block 2: bitmaps 3/4, inode table 5.
    wr32(&mut img, 2 * BS, 3);
    wr32(&mut img, 2 * BS + 4, 4);
    wr32(&mut img, 2 * BS + 8, 5);

    inode_ext(&mut img, 2, 0o40755, 1024, &[(0, 1, 21)]);
    inode_ext(&mut img, 11, 0o100644, 17, &[(0, 1, 22)]);
    let o = ioff(11);
    wr16(&mut img, o + 2, 1000); wr16(&mut img, o + 120, 1); // uid lo/hi
    wr16(&mut img, o + 24, 100); wr16(&mut img, o + 122, 2); // gid lo/hi
    wr16(&mut img, o + 26, 3); // links
    wr32(&mut img, o + 28, 999); // i_blocks (ignored by metadata)
    wr32(&mut img, o + 8, 111); // atime
    wr32(&mut img, o + 16, 333); // mtime
    wr32(&mut img, o + 144, 444); // crtime
    inode_ext(&mut img, 12, 0o40755, 1024, &[(0, 1, 23)]);
    inode_ext1(&mut img, 13, 0o100644, 3077, 24);
    leaf_block(&mut img, 24, &[(0, 2, 30), (2, 1, 40)]);
    inode_ext(&mut img, 14, 0o100644, 2048, &[(1, 1, 107)]); // sparse
    inode_ext(&mut img, 15, 0o100644, 2048, &[(0, 32768 + 2, 108)]); // uninit
    inode_ext(&mut img, 16, 0o100644, 5, &[(0, 1, 109)]);
    inode_ext(&mut img, 17, 0o120777, 9, &[(0, 1, 25)]); // slow symlink
    fast_link(&mut img, 18, b"hello.txt");
    inode_ext(&mut img, 19, 0o020644, 4, &[(0, 1, 26)]); // chardev
    inode_ext(&mut img, 20, 0o010644, 4, &[(0, 1, 27)]); // fifo
    // 21: indirect-block file (no extents flag).
    let o = ioff(21);
    wr16(&mut img, o, 0o100644);
    wr32(&mut img, o + 4, 269 * 1024);
    wr16(&mut img, o + 26, 1);
    for i in 0..12u32 { wr32(&mut img, o + 40 + i as usize * 4, 60 + i); }
    wr32(&mut img, o + 88, 72); // single indirect
    wr32(&mut img, o + 92, 74); // double indirect
    // 22: triple-indirect range only beyond double.
    let o = ioff(22);
    wr16(&mut img, o, 0o100644);
    wr32(&mut img, o + 4, (12 + 256 + 65536 + 1) * 1024);
    wr16(&mut img, o + 26, 1);
    wr32(&mut img, o + 40, 77);
    inode_ext(&mut img, 23, 0o100644, 5, &[(0, 1, 22)]);
    wr32(&mut img, ioff(23) + 32, EXTENTS_FL | 0x1000_0000); // inline data
    inode_ext(&mut img, 24, 0o100644, 1024, &[(0, 1, 0)]); // extent to block 0
    inode_ext(&mut img, 25, 0o100644, 600 * 1024 * 1024, &[(0, 1, 78)]); // huge
    inode_ext(&mut img, 26, 0o40755, 1024, &[(0, 1, 87)]); // bad dir
    inode_ext(&mut img, 27, 0o40755, 2048, &[(0, 1, 80), (1, 1, 81)]); // indexed
    wr32(&mut img, ioff(27) + 32, EXTENTS_FL | 0x1000); // INDEX_FL
    fast_link(&mut img, 28, b"loop");
    fast_link(&mut img, 29, b"/hello.txt");
    fast_link(&mut img, 30, b"../hello.txt"); // in sub
    for n in 32..41u32 { fast_link(&mut img, n, format!("c{}", n + 1).as_bytes()); }
    fast_link(&mut img, 41, b"hello.txt");
    fast_link(&mut img, 42, b"s43");
    fast_link(&mut img, 43, b"hello.txt");
    inode_ext1(&mut img, 44, 0o100644, 1024, 500); // corrupt leaf
    inode_ext(&mut img, 45, 0o100644, 1024, &[(0, 1, 83), (0, 1, 84)]); // overlap
    inode_ext(&mut img, 46, 0o100644, 2048, &[(0, 1, 95), (1, 1, 96)]);
    wr16(&mut img, ioff(46) + 44, 1); // eh_max = 1 < entries = 2
    inode_ext(&mut img, 47, 0o100644, 6, &[(0, 1, 89)]);
    wr32(&mut img, ioff(47) + 32, EXTENTS_FL | 0x800); // ENCRYPT_FL
    fast_link(&mut img, 48, b"hello.txt");
    wr32(&mut img, ioff(48) + 28, 8); // i_blocks != 0: not fast after all
    inode_ext(&mut img, 49, 0o140755, 4, &[(0, 1, 90)]); // socket
    inode_ext(&mut img, 50, 0o100644, (1u64 << 42) + 4, &[(0, 1, 85)]); // wrap
    inode_ext(&mut img, 51, 0o100600, 1024, &[(0, 1, 86)]); // journal
    inode_ext(&mut img, 52, 0o40755, 1024, &[(0, 1, 99)]); // tail-shaped entry
    inode_ext(&mut img, 53, 0o40755, 512, &[(0, 1, 82)]); // size < block
    fast_link(&mut img, 54, b""); // empty symlink
    inode_ext(&mut img, 56, 0o100644, 1024, &[(0, 1, 500)]); // phys beyond fs
    inode_ext(&mut img, 57, 0o40755, 1536, &[(0, 1, 93), (1, 1, 94)]); // partial
    inode_ext(&mut img, 58, 0o100644, (1u64 << 32) + 5, &[(0, 1, 105)]); // size hi
    inode_ext1(&mut img, 59, 0o100644, 1024, 97); // extent cycle
    inode_ext(&mut img, 60, 0o100644, 1024, &[(0, 1, 106)]);
    wr16(&mut img, ioff(60) + 40, 0x1234); // bad extent magic
    inode_ext(&mut img, 61, 0o100644, 1024, &[(0, 1, 106)]);
    wr16(&mut img, ioff(61) + 42, 5); // entries overflow the inode node
    inode_ext(&mut img, 62, 0o40755, 1024, &[(0, 1, 98)]);
    wr32(&mut img, ioff(62) + 108, 1); // dir size high bits (ignored)
    // 63: slow symlink, target > 4096 bytes (valid if whole).
    let target = "sub/../".repeat(600) + "hello.txt";
    inode_ext(&mut img, 63, 0o120777, target.len() as u64, &[(0, 5, 100)]);
    put(&mut img, 100, target.as_bytes());
    fast_link(&mut img, 64, b"sub");

    // Data blocks.
    put(&mut img, 22, b"hello ext4 world\n");
    put(&mut img, 25, b"hello.txt");
    put(&mut img, 26, b"char");
    put(&mut img, 27, b"fifo");
    put(&mut img, 30, &vec![b'a'; BS]);
    put(&mut img, 31, &vec![b'b'; BS]);
    put(&mut img, 40, &vec![b'c'; BS]);
    for b in 60..72 { put(&mut img, b, &vec![b as u8; BS]); }
    wr32(&mut img, 72 * BS, 73);
    put(&mut img, 73, &vec![b'S'; BS]);
    wr32(&mut img, 74 * BS, 75);
    wr32(&mut img, 75 * BS, 76);
    put(&mut img, 76, &vec![b'D'; BS]);
    put(&mut img, 77, b"TRIPLE");
    put(&mut img, 78, b"HUGE");
    put(&mut img, 83, b"AAAA");
    put(&mut img, 84, b"BBBB");
    put(&mut img, 85, b"WRAP");
    // Journal superblock: BE magic, BE s_start = 5 (non-empty).
    img[86 * BS..86 * BS + 4].copy_from_slice(&0xC03B_3998u32.to_be_bytes());
    img[86 * BS + 28..86 * BS + 32].copy_from_slice(&5u32.to_be_bytes());
    put(&mut img, 89, b"secret");
    put(&mut img, 90, b"sock");
    put(&mut img, 95, &vec![b'A'; BS]);
    put(&mut img, 96, &vec![b'B'; BS]);
    // Block 97: extent index node pointing at itself.
    wr16(&mut img, 97 * BS, 0xF30A);
    wr16(&mut img, 97 * BS + 2, 1);
    wr16(&mut img, 97 * BS + 6, 1); // depth 1
    wr32(&mut img, 97 * BS + 16, 97); // ei_leaf_lo
    put(&mut img, 105, b"FIVE!");
    put(&mut img, 106, b"data");
    put(&mut img, 107, &vec![b'S'; BS]);
    put(&mut img, 108, &vec![b'U'; BS]);
    put(&mut img, 109, b"nest\n");

    let mut root: Vec<(u32, &[u8], u8)> = vec![
        (2, b".", 2), (2, b"..", 2), (11, b"hello.txt", 1),
        (12, b"sub", 2), (13, b"big.bin", 1), (14, b"sparse", 1),
        (15, b"uninit", 1), (17, b"link", 7), (18, b"fastlink", 7),
        (19, b"chardev", 3), (20, b"fifo", 5), (21, b"indirect", 1),
        (22, b"triple", 1), (23, b"inline", 1), (24, b"phys0", 1),
        (25, b"huge", 1), (26, b"baddir", 2), (27, b"indexed", 2),
        (28, b"loop", 7), (29, b"abslink", 7),
    ];
    for n in 32..=41u32 {
        // Leak-free enough for a test: names c32..c41 as statics via match.
        let name: &[u8] = match n {
            32 => b"c32", 33 => b"c33", 34 => b"c34", 35 => b"c35",
            36 => b"c36", 37 => b"c37", 38 => b"c38", 39 => b"c39",
            40 => b"c40", _ => b"c41",
        };
        root.push((n, name, 7));
    }
    root.extend_from_slice(&[
        (42, b"s42", 7), (43, b"s43", 7), (44, b"corrupt", 1),
        (45, b"overlap", 1), (46, b"manymax", 1), (47, b"encrypted", 1),
        (48, b"fastnb", 7), (49, b"sock", 6), (50, b"wrap", 1),
        (52, b"taildir", 2), (53, b"smalldir", 2), (54, b"emptylink", 7),
        (56, b"physbeyond", 1), (57, b"partialdir", 2), (58, b"sizehi", 1),
        (59, b"cycle", 1), (60, b"badmagic", 1), (61, b"entries", 1),
        (62, b"dir62", 2), (63, b"longlink", 7), (64, b"dirlink", 7),
    ]);
    dir_block(&mut img, 21, &root);
    dir_block(&mut img, 23, &[
        (12, b".", 2), (2, b"..", 2), (16, b"nested.txt", 1),
        (30, b"upl", 7), (11, b"mystery", 99), (16, b"dup", 1),
        (11, b"dup", 1), (11, b"\xff\xfe", 1),
    ]);
    // Bad dir: good entry, then rec_len = 0 (scan stops, no hang).
    let o = 87 * BS;
    wr32(&mut img, o, 11); wr16(&mut img, o + 4, 12); img[o + 6] = 1; img[o + 7] = 1; img[o + 8] = b'a';
    wr32(&mut img, o + 12, 11); wr16(&mut img, o + 16, 0); img[o + 18] = 1; img[o + 19] = 1; img[o + 20] = b'b';
    // Indexed dir: block 0 has ./.. then an entry (lost by design),
    // leaf block 81 has the real entry.
    dir_block(&mut img, 80, &[(27, b".", 2), (2, b"..", 2), (11, b"lost", 1)]);
    dir_block(&mut img, 81, &[(11, b"found1", 1)]);
    dir_block(&mut img, 82, &[(11, b"hidden", 1)]);
    dir_block(&mut img, 93, &[(11, b"first", 1)]);
    dir_block(&mut img, 94, &[(11, b"second", 1)]);
    dir_block(&mut img, 98, &[(11, b"in62", 1)]);
    // Tail-shaped entry in the middle stops the scan.
    let o = 99 * BS;
    wr32(&mut img, o, 11); wr16(&mut img, o + 4, 12); img[o + 6] = 1; img[o + 7] = 1; img[o + 8] = b'a';
    wr32(&mut img, o + 12, 99); wr16(&mut img, o + 16, 12); img[o + 18] = 0; img[o + 19] = 0xDE;
    wr32(&mut img, o + 24, 11); wr16(&mut img, o + 28, (BS - 24) as u16);
    img[o + 30] = 1; img[o + 31] = 1; img[o + 32] = b'c';
    img
}
fn mount(img: Vec<u8>) -> Ext4Fs { Ext4Fs::new(img, 512, "test".into()).unwrap() }
fn read_all(fs: &Ext4Fs, ino: u64, off: u64, n: usize) -> FsResult<Vec<u8>> {
    let mut buf = vec![0u8; n];
    let got = fs.fs_read(INode::new(ino), off, &mut buf)?;
    buf.truncate(got);
    Ok(buf)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        if !ok { println!("FAIL {name}"); } assert!(ok); pass += 1; println!("PASS {name}");
    };
    let fs = mount(base_image());

    check("name-root-label", fs.fs_name() == "ext4" && fs.fs_root().as_u64() == 2
        && fs.label() == "LENAEXT4" && fs.origin() == "test"
        && fs.total_bytes() == 160 * 1024 && fs.free_bytes() == 50 * 1024
        && fs.write_enabled() && fs.ro_reason() == "");
    let root_names: Vec<String> = fs.fs_read_dir(INode::new(2)).unwrap()
        .into_iter().map(|(n, _)| n).collect();
    check("root-listing", root_names == ["hello.txt", "sub", "big.bin", "sparse",
        "uninit", "link", "fastlink", "chardev", "fifo", "indirect", "triple",
        "inline", "phys0", "huge", "baddir", "indexed", "loop", "abslink",
        "c32", "c33", "c34", "c35", "c36", "c37", "c38", "c39", "c40", "c41",
        "s42", "s43", "corrupt", "overlap", "manymax", "encrypted", "fastnb",
        "sock", "wrap", "taildir", "smalldir", "emptylink", "physbeyond",
        "partialdir", "sizehi", "cycle", "badmagic", "entries", "dir62",
        "longlink", "dirlink"]);
    check("paths", fs.read_file("/sub/nested.txt").unwrap() == b"nest\n"
        && fs.read_file("hello.txt").unwrap() == b"hello ext4 world\n"
        && fs.read_file("hello.txt/").unwrap() == b"hello ext4 world\n"
        && fs.list_dir("").unwrap().len() == 49
        && fs.list_dir("/").unwrap().len() == 49
        && fs.list_dir(".").unwrap().len() == 49
        && fs.list_dir("..").unwrap().len() == 49
        && fs.read_file("sub/../hello.txt").unwrap() == b"hello ext4 world\n"
        && fs.read_file("hello.txt/..") == Err(FsError::NotDirectory)
        && fs.read_file("nope") == Err(FsError::NotFound)
        && fs.read_file("hello.txt/sub") == Err(FsError::NotDirectory)
        && fs.fs_lookup(INode::new(2), ".") == Err(FsError::NotFound)
        && fs.fs_lookup(INode::new(2), "sub/nested.txt") == Err(FsError::NotFound)
        && fs.fs_lookup(INode::new(12), "nested.txt").unwrap().as_u64() == 16);
    check("read-hello", read_all(&fs, 11, 6, 4).unwrap() == b"ext4"
        && read_all(&fs, 11, 17, 4).unwrap().is_empty()
        && read_all(&fs, 11, 9999, 4).unwrap().is_empty());
    let md = fs.fs_read_metadata(INode::new(11)).unwrap();
    check("metadata", md.file_type == FileType::Regular && md.size == 17
        && md.uid == 66536 && md.gid == 131172 && md.nlink == 3
        && md.accessed == 111 && md.created == 444 && md.modified == 333
        && md.block_size == 1024 && md.blocks == 1 // ceil(size/bs), i_blocks=999 ignored
        && md.permissions.owner_read && md.permissions.owner_write
        && !md.permissions.owner_execute && md.permissions.other_read);
    check("metadata-types", fs.fs_read_metadata(INode::new(12)).unwrap().file_type == FileType::Directory
        && fs.fs_read_metadata(INode::new(17)).unwrap().file_type == FileType::Symlink
        && fs.fs_read_metadata(INode::new(19)).unwrap().file_type == FileType::CharDevice
        && fs.fs_read_metadata(INode::new(20)).unwrap().file_type == FileType::Fifo
        && fs.fs_read_metadata(INode::new(49)).unwrap().file_type == FileType::Socket
        && matches!(fs.fs_read_metadata(INode::new(0)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(65)), Err(FsError::NotFound)));
    check("inode-no-truncation",
        matches!(fs.fs_read_metadata(INode::new((1u64 << 32) + 11)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new((1u64 << 32) + 2)), Err(FsError::NotFound))
        && fs.fs_lookup(INode::new((1u64 << 32) + 2), "hello.txt") == Err(FsError::NotFound)
        && fs.fs_read_dir(INode::new(u64::MAX)) == Err(FsError::NotFound)
        && read_all(&fs, (1u64 << 32) + 11, 0, 4) == Err(FsError::NotFound));
    check("big-extent-depth1", read_all(&fs, 13, 0, 4).unwrap() == b"aaaa"
        && read_all(&fs, 13, 1020, 8).unwrap() == [b'a'; 4].iter().chain([b'b'; 4].iter()).cloned().collect::<Vec<_>>()
        && read_all(&fs, 13, 2048, 4).unwrap() == b"cccc"
        && fs.read_file("big.bin").unwrap().len() == 3077);
    check("holes-zero", read_all(&fs, 14, 0, 8).unwrap() == vec![0u8; 8]
        && read_all(&fs, 14, 1024, 4).unwrap() == b"SSSS"
        && read_all(&fs, 15, 0, 8).unwrap() == vec![0u8; 8] // uninit: data present, zeroes read
        && read_all(&fs, 24, 0, 8).unwrap() == vec![0u8; 8]); // extent to block 0 = hole
    check("indirect", read_all(&fs, 21, 0, 4).unwrap() == vec![60u8; 4]
        && read_all(&fs, 21, 12 * 1024, 4).unwrap() == b"SSSS"
        && read_all(&fs, 21, 268 * 1024, 4).unwrap() == b"DDDD");
    check("triple-zeroes", read_all(&fs, 22, 0, 6).unwrap() == b"TRIPLE"
        && read_all(&fs, 22, (12 + 256 + 65536) * 1024, 4).unwrap() == vec![0u8; 4]);
    check("symlinks", fs.read_file("link").unwrap() == b"hello ext4 world\n"
        && fs.read_file("fastlink").unwrap() == b"hello ext4 world\n"
        && fs.read_file("abslink").unwrap() == b"hello ext4 world\n"
        && fs.read_file("sub/upl").unwrap() == b"hello ext4 world\n"
        && fs.read_file("dirlink/nested.txt").unwrap() == b"nest\n"
        && fs.read_file("s42").unwrap() == b"hello ext4 world\n"
        && fs.read_file("c32") == Err(FsError::InvalidArgument) // >8 hops
        && fs.read_file("loop") == Err(FsError::InvalidArgument)
        && fs.read_file("emptylink") == Err(FsError::IsDirectory)
        && fs.read_file("longlink") == Err(FsError::NotFound) // target truncated at 4096
        && read_all(&fs, 18, 0, 16).unwrap() == b"hello.txt"
        && read_all(&fs, 48, 0, 16) == Err(FsError::IoError)); // i_blocks!=0: target as pointers
    check("no-type-check", read_all(&fs, 19, 0, 4).unwrap() == b"char"
        && read_all(&fs, 20, 0, 4).unwrap() == b"fifo"
        && read_all(&fs, 49, 0, 4).unwrap() == b"sock"
        && read_all(&fs, 2, 0, 4).unwrap() == 2u32.to_le_bytes() // dir readable via fs_read
        && fs.read_file("fifo").unwrap() == b"fifo"
        && fs.read_file("sub") == Err(FsError::IsDirectory)
        && fs.list_dir("hello.txt") == Err(FsError::NotDirectory)
        && fs.fs_read_dir(INode::new(49)) == Err(FsError::NotDirectory)
        && fs.is_dir("sub") && fs.is_dir("dirlink") && !fs.is_dir("hello.txt")
        && fs.is_file("hello.txt") && fs.is_file("link") && !fs.is_file("nope"));
    check("inline-and-encrypted", fs.read_file("inline") == Err(FsError::NotImplemented)
        && fs.fs_read_metadata(INode::new(23)).unwrap().size == 5
        && fs.read_file("encrypted").unwrap() == b"secret");
    check("huge-and-sizehi", fs.read_file("huge") == Err(FsError::OutOfMemory)
        && read_all(&fs, 25, 0, 4).unwrap() == b"HUGE"
        && fs.fs_read_metadata(INode::new(58)).unwrap().size == (1u64 << 32) + 5
        && read_all(&fs, 58, 0, 5).unwrap() == b"FIVE!"
        && fs.read_file("sizehi") == Err(FsError::OutOfMemory));
    check("extent-corruption", read_all(&fs, 44, 0, 4) == Err(FsError::IoError)
        && read_all(&fs, 59, 0, 4) == Err(FsError::InvalidFilesystem) // cycle terminates
        && read_all(&fs, 60, 0, 4) == Err(FsError::InvalidFilesystem)
        && read_all(&fs, 61, 0, 4) == Err(FsError::InvalidFilesystem)
        && read_all(&fs, 56, 0, 4) == Err(FsError::IoError)); // phys beyond blocks_count
    check("extent-quirks", read_all(&fs, 45, 0, 4).unwrap() == b"AAAA" // overlap: first wins
        && read_all(&fs, 46, 0, 4).unwrap() == b"AAAA"
        && read_all(&fs, 46, 1024, 4).unwrap() == b"BBBB"); // entries > eh_max still read
    check("dir-scan-stops", fs.list_dir("baddir").unwrap() == ["a"]
        && fs.list_dir("taildir").unwrap() == ["a"]
        && fs.list_dir("indexed").unwrap() == ["found1"] // block-0 entry lost by design
        && fs.list_dir("smalldir").unwrap().is_empty()
        && fs.list_dir("partialdir").unwrap() == ["first"]
        && fs.list_dir("dir62").unwrap() == ["in62"]
        && fs.fs_read_metadata(INode::new(62)).unwrap().size == 1024);
    let sub_names: Vec<String> = fs.fs_read_dir(INode::new(12)).unwrap()
        .into_iter().map(|(n, _)| n).collect();
    check("subdir-lossy-dup", sub_names == ["nested.txt", "upl", "mystery", "dup", "dup", "\u{fffd}\u{fffd}"]
        && fs.fs_lookup(INode::new(12), "dup").unwrap().as_u64() == 16 // first wins
        && fs.fs_lookup(INode::new(12), "mystery").unwrap().as_u64() == 11);
    // Logical block past u32 is a hole, never a wrap to 0.
    check("logical-no-wrap", read_all(&fs, 50, 1u64 << 42, 4).unwrap() == vec![0u8; 4]
        && read_all(&fs, 50, 0, 4).unwrap() == b"WRAP");
    // Paged file.
    let arc = Arc::new(mount(base_image()));
    let mut paged = arc.open_paged("big.bin").unwrap();
    let mut buf = [0u8; 8];
    paged.seek(1020);
    let n = paged.read(&mut buf).unwrap();
    let paged_ok = paged.size() == 3077 && n == 8
        && buf == [b'a', b'a', b'a', b'a', b'b', b'b', b'b', b'b'];
    paged.seek(99999); // clamps to size
    let eof_ok = paged.read(&mut buf).unwrap() == 0
        && paged.read_exact(&mut buf) == Err(FsError::IoError);
    check("paged", paged_ok && eof_ok
        && matches!(arc.open_paged("sub"), Err(FsError::IsDirectory))
        && matches!(arc.open_paged("inline"), Err(FsError::NotImplemented)));
    check("write-stubs", fs.fs_write(INode::new(11), 0, b"x") == Err(FsError::NotImplemented)
        && fs.fs_create(INode::new(2), "x", FileType::Regular) == Err(FsError::NotImplemented)
        && fs.fs_remove(INode::new(2), "hello.txt") == Err(FsError::NotImplemented)
        && fs.fs_write_metadata(INode::new(11), &md) == Err(FsError::NotImplemented));

    // --- mount validation ---
    let mut img = base_image(); sb16(&mut img, 56, 0x1234);
    check("bad-magic", matches!(Ext4Fs::new(img, 512, "t".into()), Err(FsError::InvalidFilesystem)));
    check("truncated", matches!(Ext4Fs::new(vec![0u8; 1024], 512, "t".into()), Err(FsError::IoError))
        && matches!(Ext4Fs::new(Vec::new(), 512, "t".into()), Err(FsError::IoError)));
    // Truncated image mounts (blocks_count never vs device); reads fail.
    let fs2 = mount(base_image()[..3072].to_vec());
    check("truncated-mounts", fs2.fs_read_dir(INode::new(2)) == Err(FsError::IoError));
    check("device-block-size",
        Ext4Fs::new(base_image(), 1024, "t".into()).unwrap().read_file("hello.txt").unwrap() == b"hello ext4 world\n"
        && Ext4Fs::new(base_image(), 2048, "t".into()).unwrap().read_file("hello.txt").unwrap() == b"hello ext4 world\n"
        && Ext4Fs::new(base_image(), 4096, "t".into()).unwrap().read_file("hello.txt").unwrap() == b"hello ext4 world\n"
        && matches!(Ext4Fs::new(base_image()[..8192].to_vec(), 4096, "t".into()), Err(FsError::IoError))
        && matches!(Ext4Fs::new(base_image(), 256, "t".into()), Err(FsError::InvalidFilesystem))
        && Ext4Fs::new(base_image(), 1000, "t".into()).unwrap().read_file("hello.txt").unwrap() == b"hello ext4 world\n"); // any size >= 512: byte arithmetic is exact
    let mut img = base_image(); sb32(&mut img, 24, 3); sb32(&mut img, 28, 3);
    let mut img2 = base_image(); sb32(&mut img2, 24, 100);
    let mut img3 = base_image(); sb32(&mut img3, 28, 1); // bigalloc
    check("block-size-rejects",
        matches!(Ext4Fs::new(img, 512, "t".into()), Err(FsError::InvalidFilesystem))
        && matches!(Ext4Fs::new(img2, 512, "t".into()), Err(FsError::InvalidFilesystem))
        && matches!(Ext4Fs::new(img3, 512, "t".into()), Err(FsError::InvalidFilesystem)));
    let mut img = base_image(); sb32(&mut img, 96, 0xC2 | 0x40_0000); // unknown incompat
    let mut img2 = base_image(); sb32(&mut img2, 96, 0xC2 | 0x1_0000); // encrypt
    let mut img3 = base_image(); sb32(&mut img3, 96, 0xC2 | 0x8000); // inline_data: known
    let fs3 = mount(img3);
    let mut img4 = base_image(); sb32(&mut img4, 92, 0xFFFF); sb32(&mut img4, 100, 0x0400 | 0x8000);
    let fs4 = mount(img4);
    check("feature-gates",
        matches!(Ext4Fs::new(img, 512, "t".into()), Err(FsError::InvalidFilesystem))
        && matches!(Ext4Fs::new(img2, 512, "t".into()), Err(FsError::InvalidFilesystem))
        && fs3.write_enabled() // inline_data fs not write-gated
        && fs3.read_file("hello.txt").unwrap() == b"hello ext4 world\n"
        && fs4.write_enabled()); // unknown compat/ro_compat ignored
    let mut img = base_image(); sb16(&mut img, 88, 100);
    let mut img2 = base_image(); sb16(&mut img2, 254, 48);
    let mut img3 = base_image(); sb16(&mut img3, 254, 64); // desc 64, hi fields zero
    let desc64_ok = mount(img3).read_file("hello.txt").unwrap() == b"hello ext4 world\n";
    let mut img4 = base_image(); sb16(&mut img4, 254, 64);
    wr32(&mut img4, 2 * BS + 40, 1); // inode_table hi = 1
    let mut img5 = base_image(); sb32(&mut img5, 96, 0x42); // no 64bit feature
    sb16(&mut img5, 254, 64); wr32(&mut img5, 2 * BS + 40, 1); // hi ignored at desc 32
    check("inode-desc-size",
        matches!(Ext4Fs::new(img, 512, "t".into()), Err(FsError::InvalidFilesystem))
        && matches!(Ext4Fs::new(img2, 512, "t".into()), Err(FsError::InvalidFilesystem))
        && desc64_ok
        && mount(img4).fs_read_dir(INode::new(2)) == Err(FsError::InvalidFilesystem) // table hi past blocks_count
        && mount(img5).read_file("hello.txt").unwrap() == b"hello ext4 world\n");
    let zero = |off: usize| { let mut i = base_image(); sb32(&mut i, off, 0);
        matches!(Ext4Fs::new(i, 512, "t".into()), Err(FsError::InvalidFilesystem)) };
    let mut img = base_image(); sb32(&mut img, 32, 1); sb32(&mut img, 4, 2_000_000);
    let mut img2 = base_image(); sb32(&mut img2, 20, 9999); // first_data_block > blocks
    check("geometry-rejects", zero(4) && zero(0) && zero(32) && zero(40)
        && matches!(Ext4Fs::new(img, 512, "t".into()), Err(FsError::InvalidFilesystem))
        && matches!(Ext4Fs::new(img2, 512, "t".into()), Err(FsError::InvalidFilesystem)));
    // Write gate precedence; reads work throughout.
    let gate = |f: &dyn Fn(&mut Vec<u8>)| { let mut i = base_image(); f(&mut i); mount(i) };
    let g1 = gate(&|i| sb32(i, 96, 0xC2 | 0x4)); // RECOVER
    let g2 = gate(&|i| sb16(i, 58, 2)); // not clean
    let g3 = gate(&|i| { sb32(i, 96, 0xC2 | 0x4); sb16(i, 58, 2); });
    let g4 = gate(&|i| sb32(i, 96, 0xC2 | 0x100)); // MMP
    let g5 = gate(&|i| sb32(i, 96, 0xC2 | 0x10)); // META_BG
    let g6 = gate(&|i| sb32(i, 100, 0x0400 | 0x1_0000)); // ORPHAN
    let g7 = gate(&|i| sb32(i, 100, 0)); // no metadata_csum
    check("write-gate", !g1.write_enabled() && g1.ro_reason().contains("journal recovery")
        && !g2.write_enabled() && g2.ro_reason().contains("not marked clean")
        && g3.ro_reason().contains("journal recovery") // RECOVER wins
        && !g4.write_enabled() && !g5.write_enabled() && !g6.write_enabled()
        && !g7.write_enabled() && g7.ro_reason().contains("metadata_csum")
        && g1.read_file("hello.txt").unwrap() == b"hello ext4 world\n"
        && g7.read_file("hello.txt").unwrap() == b"hello ext4 world\n");
    let mut img = base_image(); sb32(&mut img, 224, 51); // journal inode, s_start=5
    let j1 = mount(img);
    let mut img = base_image(); sb32(&mut img, 224, 63); // journal inode unreadable/empty
    let j2 = mount(img);
    check("journal-nonempty", !j1.write_enabled()
        && j1.ro_reason().contains("journal not empty")
        && j2.write_enabled()); // unreadable journal silently ignored
    // 128-byte inodes: no crtime extra area, created = 0.
    let mut img = base_image(); sb16(&mut img, 88, 128);
    let fs5 = mount(img);
    let mut img = base_image(); sb32(&mut img, 76, 0); // rev 0 -> 128 assumed
    let fs6 = mount(img);
    check("inode128-metadata",
        fs5.fs_read_metadata(INode::new(2)).unwrap().created == 0
        && fs6.fs_read_metadata(INode::new(2)).unwrap().created == 0);
    // Inode in a nonexistent group is refused, not aliased
    // onto bytes past the GDT.
    let mut img = base_image(); sb32(&mut img, 0, 100000);
    let fs7 = mount(img);
    check("group-oob-rejected",
        matches!(fs7.fs_read_metadata(INode::new(100)), Err(FsError::InvalidFilesystem))
        && fs7.fs_read_metadata(INode::new(64)).is_ok());
    // Inode table at/past blocks_count is refused.
    let mut img = base_image(); sb32(&mut img, 4, 10); // blocks_count = 10
    wr32(&mut img, 2 * BS + 8, 21); // inode_table = 21
    let fs8 = mount(img);
    check("table-beyond-blocks-count",
        matches!(fs8.fs_read_metadata(INode::new(2)), Err(FsError::InvalidFilesystem)));
    // free_blocks high half counted even without the 64bit feature.
    let mut img = base_image(); sb32(&mut img, 96, 0x42); sb32(&mut img, 344, 1);
    check("free-hi-always", mount(img).free_bytes() == ((1u64 << 32) + 50) * 1024);
    // No checksum verification: garbage in sb/gd/inode csum fields.
    let mut img = base_image();
    sb32(&mut img, 0x3FC, 0xDEAD_BEEF);
    wr16(&mut img, 2 * BS + 30, 0xBEEF);
    wr32(&mut img, ioff(11) + 124, 0xDEAD_BEEF);
    check("csums-unverified", mount(img).read_file("hello.txt").unwrap() == b"hello ext4 world\n");

    // --- Round 31 Jeff-method tests: boundary limit-1/limit/
    // limit+1, seeded random in/above/below, type extremes
    // and halfway points. Fixed LCG seed.
    let mut seed: u64 = 0x5EED_0031;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as u32 };

    // Device block size boundaries: 511/512, cap/cap+1, extremes.
    check("jeff-device-size-boundaries",
        matches!(Ext4Fs::new(base_image(), 511, "t".into()), Err(FsError::InvalidFilesystem))
        && Ext4Fs::new(base_image(), 512, "t".into()).is_ok()
        && matches!(Ext4Fs::new(base_image(), 0, "t".into()), Err(FsError::InvalidFilesystem))
        && matches!(Ext4Fs::new(base_image(), 1048577, "t".into()), Err(FsError::InvalidFilesystem))
        && matches!(Ext4Fs::new(base_image(), usize::MAX, "t".into()), Err(FsError::InvalidFilesystem))
        && matches!(Ext4Fs::new(base_image(), usize::MAX / 2, "t".into()), Err(FsError::InvalidFilesystem)));
    // Seeded random device sizes in/above/below the valid range:
    // never panic; in-range mounts or IoError, out-of-range rejects.
    let mut dev_ok = true;
    for _ in 0..60 {
        let v = match rnd() % 3 {
            0 => 512 + (rnd() % 4096) as usize,
            1 => (rnd() % 512) as usize,
            _ => 1048577 + (rnd() % 100000) as usize,
        };
        let r = catch_unwind(AssertUnwindSafe(|| Ext4Fs::new(base_image(), v, "t".into())));
        dev_ok &= r.is_ok() && if v < 512 || v > 1048576 {
            matches!(r.unwrap(), Err(FsError::InvalidFilesystem))
        } else { true };
    }
    check("jeff-device-size-random", dev_ok);

    // Superblock field boundaries.
    let sb_case = |off: usize, v: u32| { let mut i = base_image(); sb32(&mut i, off, v);
        Ext4Fs::new(i, 512, "t".into()).map(|_| ()).map_err(|e| e) };
    check("jeff-sb-boundaries",
        sb_case(24, 2).is_err() // log_block_size 2 but geometry is 1K: first_data mismatch
        && sb_case(24, 3) == Err(FsError::InvalidFilesystem)
        && sb_case(24, u32::MAX) == Err(FsError::InvalidFilesystem)
        && sb_case(20, 0) == Err(FsError::InvalidFilesystem) // first_data for 1K must be 1
        && sb_case(20, 2) == Err(FsError::InvalidFilesystem)
        && sb_case(20, u32::MAX) == Err(FsError::InvalidFilesystem)
        && sb_case(32, 8192).is_ok() && sb_case(32, 8193) == Err(FsError::InvalidFilesystem)
        && sb_case(40, 8192).is_ok() && sb_case(40, 8193) == Err(FsError::InvalidFilesystem)
        && sb_case(76, 2) == Err(FsError::InvalidFilesystem) // rev > 1
        && sb_case(76, u32::MAX) == Err(FsError::InvalidFilesystem));
    let sb16_case = |off: usize, v: u16| { let mut i = base_image(); sb16(&mut i, off, v);
        Ext4Fs::new(i, 512, "t".into()).map(|_| ()).map_err(|e| e) };
    check("jeff-inode-desc-boundaries",
        sb16_case(88, 127) == Err(FsError::InvalidFilesystem)
        && sb16_case(88, 128).is_ok() && sb16_case(88, 129) == Err(FsError::InvalidFilesystem)
        && sb16_case(88, 1024).is_ok() // = block_size
        && sb16_case(88, 2048) == Err(FsError::InvalidFilesystem) // > block_size
        && sb16_case(88, u16::MAX) == Err(FsError::InvalidFilesystem)
        && sb16_case(254, 31) == Err(FsError::InvalidFilesystem)
        && sb16_case(254, 32).is_ok() && sb16_case(254, 33) == Err(FsError::InvalidFilesystem)
        && sb16_case(254, 63) == Err(FsError::InvalidFilesystem)
        && sb16_case(254, 64).is_ok() && sb16_case(254, 65) == Err(FsError::InvalidFilesystem));

    // INode number boundaries + halfway + extremes.
    check("jeff-inode-num-boundaries",
        matches!(fs.fs_read_metadata(INode::new(0)), Err(FsError::NotFound))
        && fs.fs_read_metadata(INode::new(64)).is_ok()
        && matches!(fs.fs_read_metadata(INode::new(65)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(u32::MAX as u64)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(u32::MAX as u64 + 1)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(1u64 << 63)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(u64::MAX)), Err(FsError::NotFound)));

    // Read offset boundaries on hello.txt (size 17).
    check("jeff-read-offset-boundaries",
        read_all(&fs, 11, 16, 4).unwrap() == b"\n"
        && read_all(&fs, 11, 17, 4).unwrap().is_empty()
        && read_all(&fs, 11, 18, 4).unwrap().is_empty()
        && read_all(&fs, 11, u64::MAX, 4).unwrap().is_empty()
        && read_all(&fs, 11, u64::MAX / 2, 4).unwrap().is_empty()
        && read_all(&fs, 11, 0, 0).unwrap().is_empty());

    // free_bytes saturates instead of overflowing.
    let mut img = base_image(); sb32(&mut img, 12, u32::MAX); sb32(&mut img, 344, u32::MAX);
    check("jeff-free-bytes-saturates", mount(img).free_bytes() == u64::MAX);

    // Directory size past the filesystem / past the block cap.
    let mut img = base_image(); wr32(&mut img, ioff(12) + 4, 161 * 1024);
    let fs9 = mount(img);
    check("jeff-dir-size-cap", fs9.list_dir("sub") == Err(FsError::InvalidFilesystem));

    // Extent logical at u32::MAX: no overflow in map_block.
    let mut img = base_image();
    inode_ext(&mut img, 11, 0o100644, (u32::MAX as u64 + 2) * 1024, &[(u32::MAX, 2, 22)]);
    let fs10 = mount(img);
    check("jeff-extent-logical-max",
        read_all(&fs10, 11, u32::MAX as u64 * 1024, 5).unwrap() == b"hello"
        && read_all(&fs10, 11, (u32::MAX as u64 + 1) * 1024, 4).unwrap() == vec![0u8; 4]);

    // Symlink hop boundary: chain c34..c41->hello is 9 hops
    // (error), c35.. is 8 (ok) -- verify whichever the count is
    // by asserting monotonicity: shorter chain succeeds.
    check("jeff-symlink-hops",
        fs.read_file("s42").unwrap() == b"hello ext4 world\n"
        && fs.read_file("c32") == Err(FsError::InvalidArgument)
        && fs.read_file("loop") == Err(FsError::InvalidArgument));

    // Seeded random crafted images: mutate superblock, group
    // descriptor, root inode and root dir block; mount + read
    // ops must never panic (error or success, both fine).
    let mut fuzz_ok = true;
    for _ in 0..400 {
        let mut img = base_image();
        for _ in 0..8 {
            let region = match rnd() % 4 {
                0 => 1024 + (rnd() % 1024) as usize,
                1 => 2 * BS + (rnd() % 64) as usize,
                2 => ioff(2) + (rnd() % 256) as usize,
                _ => 21 * BS + (rnd() % BS as u32) as usize,
            };
            img[region] = rnd() as u8;
        }
        let r = catch_unwind(AssertUnwindSafe(|| {
            if let Ok(f) = Ext4Fs::new(img, 512, "t".into()) {
                let _ = f.fs_read_dir(INode::new(2));
                let _ = f.fs_read_metadata(INode::new(2));
                let mut b = [0u8; 64];
                let _ = f.fs_read(INode::new(2), 0, &mut b);
                let _ = f.list_dir("");
                let _ = f.total_bytes(); let _ = f.free_bytes();
            }
        }));
        fuzz_ok &= r.is_ok();
    }
    check("jeff-random-crafted-images", fuzz_ok);

    // Seeded random valid reads: random offset/len on big.bin
    // against the known a/b/c block pattern.
    let mut read_ok = true;
    for _ in 0..80 {
        let off = (rnd() % 3200) as u64;
        let n = (rnd() % 64) as usize;
        let got = read_all(&fs, 13, off, n).unwrap();
        let expect_len = if off >= 3077 { 0 } else { n.min((3077 - off) as usize) };
        read_ok &= got.len() == expect_len;
        for (k, byte) in got.iter().enumerate() {
            let pos = off as usize + k;
            let want = if pos < 1024 { b'a' } else if pos < 2048 { b'b' } else if pos < 3072 { b'c' } else { 0 };
            read_ok &= *byte == want;
        }
    }
    check("jeff-random-valid-reads", read_ok);

    println!("{pass}/{} passed", pass);
}
