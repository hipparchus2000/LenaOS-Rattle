// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// the synthetic image is hand-built below from the ext2
// on-disk layout (superblock at byte 1024, 1024-byte blocks,
// 128-byte inodes, one group, inode table at block 5) and
// cross-checked 20 Dec 2026 against a real mkfs.ext2 image
// (mkfs.ext2 -b 1024 -I 128, populated with debugfs): the
// translation mounts it but cannot read its root directory,
// because mount reads the group descriptors in device-block
// units from the superblock (see lib.rt header). The base
// image therefore sets r_blocks_count = 5 (the inode-table
// block), so the descriptor the code actually parses —
// superblock bytes — points at the real table and the rest
// of the read path can be exercised; the spec-correct
// variant (r_blocks_count = 90, real descriptor at block 2)
// pins the failure. Expected values encode as-is behaviour,
// findings included. NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs \
//     -o /tmp/diff-ext2 && /tmp/diff-ext2
// (Delete tests/lib.rs afterwards; it is generated.)
// NOTE: rec_len = 0 in a directory entry loops forever in
// find_dirent/fs_read_dir (entry_offset += 0). That pin is
// by construction only — running it would hang this test.
#[path = "lib.rs"]
mod lib;
use lib::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

const BS: usize = 1024;
fn wr16(img: &mut [u8], off: usize, v: u16) { img[off..off + 2].copy_from_slice(&v.to_le_bytes()); }
fn wr32(img: &mut [u8], off: usize, v: u32) { img[off..off + 4].copy_from_slice(&v.to_le_bytes()); }
fn sb32(img: &mut [u8], off: usize, v: u32) { wr32(img, 1024 + off, v); }
fn sb16(img: &mut [u8], off: usize, v: u16) { wr16(img, 1024 + off, v); }

fn inode(img: &mut [u8], num: u32, mode: u16, size: u32, blocks: &[u32]) {
    let o = 5 * BS + (num as usize - 1) * 128;
    wr16(img, o, mode);
    wr32(img, o + 4, size);
    wr16(img, o + 26, 1); // links
    wr32(img, o + 28, 2); // blocks (512-byte units)
    for (i, b) in blocks.iter().enumerate() { wr32(img, o + 40 + i * 4, *b); }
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
fn put(img: &mut [u8], blk: usize, data: &[u8]) {
    img[blk * BS..blk * BS + data.len()].copy_from_slice(data);
}

fn base_image() -> Vec<u8> {
    let mut img = vec![0u8; 96 * BS];
    put(&mut img, 0, b"BOOTBLK!");
    // Superblock. r_blocks_count=5 is the workaround described
    // in the header: mount parses these bytes as descriptor 0,
    // so inode_table (descriptor offset 8) = r_blocks_count.
    sb32(&mut img, 0, 32); // inodes_count
    sb32(&mut img, 4, 96); // blocks_count
    sb32(&mut img, 8, 5); // r_blocks_count -> parsed as inode_table
    sb32(&mut img, 20, 1); // first_data_block
    sb32(&mut img, 24, 0); // log_block_size (1024)
    sb32(&mut img, 32, 8192); // blocks_per_group
    sb32(&mut img, 40, 32); // inodes_per_group
    sb16(&mut img, 56, 0xEF53); // magic
    sb32(&mut img, 76, 1); // rev_level
    sb16(&mut img, 88, 128); // inode_size
    // Real group descriptor at block 2 (correct per spec;
    // the code never reads it — see the gd-ignored check).
    wr32(&mut img, 2 * BS, 3);
    wr32(&mut img, 2 * BS + 4, 4);
    wr32(&mut img, 2 * BS + 8, 5);
    // Inodes.
    inode(&mut img, 2, 0o40755, 1024, &[20]);
    inode(&mut img, 11, 0o100644, 17, &[21]);
    let o = 5 * BS + 10 * 128;
    wr16(&mut img, o + 2, 1000); // uid
    wr16(&mut img, o + 24, 100); // gid
    wr32(&mut img, o + 8, 111); // atime
    wr32(&mut img, o + 12, 222); // ctime
    wr32(&mut img, o + 16, 333); // mtime
    inode(&mut img, 12, 0o40755, 1024, &[22]);
    let direct: Vec<u32> = (30..42).collect();
    let mut big = direct.clone(); big.push(42);
    inode(&mut img, 13, 0o100644, 12 * 1024 + 5, &big);
    inode(&mut img, 14, 0o100644, 3 * 1024, &[0, 44]);
    let mut ind = direct.clone(); ind.push(45);
    inode(&mut img, 15, 0o100644, 13 * 1024, &ind);
    inode(&mut img, 16, 0o100644, 5, &[23]);
    inode(&mut img, 17, 0o120777, 9, &[46]); // slow symlink
    inode(&mut img, 18, 0o120777, 5, &[0x6c6c6568]); // fast symlink "hell"
    inode(&mut img, 19, 0o020644, 4, &[47]); // char device
    inode(&mut img, 20, 0o140755, 1024, &[48]); // socket, dir-shaped
    inode(&mut img, 21, 0o060644, 1024, &[49]); // block device
    inode(&mut img, 22, 0o010644, 0, &[]); // fifo
    let mut dbl = vec![0u32; 14]; dbl[13] = 50;
    inode(&mut img, 23, 0o100644, 269 * 1024, &dbl);
    inode(&mut img, 24, 0o100644, (12 + 256 + 65536 + 1) * 1024, &[]);
    // Data blocks.
    put(&mut img, 21, b"hello ext2 world\n");
    put(&mut img, 23, b"nest\n");
    for b in 30..42 { put(&mut img, b, &vec![b as u8; BS]); }
    wr32(&mut img, 42 * BS, 43);
    put(&mut img, 43, &vec![43u8; BS]);
    put(&mut img, 44, &vec![b'S'; BS]);
    // block 45: indirect block of zeroes (hole)
    put(&mut img, 46, b"hello.txt");
    put(&mut img, 47, b"char");
    wr32(&mut img, 50 * BS, 51);
    wr32(&mut img, 51 * BS, 52);
    put(&mut img, 52, &vec![b'D'; BS]);
    dir_block(&mut img, 20, &[
        (2, b".", 2), (2, b"..", 2), (11, b"hello.txt", 1),
        (12, b"sub", 2), (13, b"big.bin", 1), (14, b"sparse", 1),
        (15, b"indhole", 1), (17, b"link", 7), (18, b"fastlink", 7),
        (19, b"chardev", 3), (20, b"sock", 6), (21, b"blkdev", 4),
        (22, b"fifo", 5), (23, b"double", 1), (24, b"triple", 1),
        (0, b"ghost", 1),
    ]);
    dir_block(&mut img, 22, &[
        (12, b".", 2), (2, b"..", 2), (16, b"nested.txt", 1),
        (11, b"mystery", 99), (11, b"\xff\xfe", 1),
    ]);
    dir_block(&mut img, 48, &[(11, b"sockfile", 1)]);
    dir_block(&mut img, 49, &[(11, b"blkfile", 1)]);
    img
}
fn mount(img: Vec<u8>) -> Ext2Fs { Ext2Fs::new(img, 512).unwrap() }
fn read_all(fs: &Ext2Fs, ino: u64, off: u64, n: usize) -> FsResult<Vec<u8>> {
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

    check("name-root", fs.fs_name() == "ext2" && fs.fs_root().as_u64() == 2);
    let root_names: Vec<String> = fs.fs_read_dir(INode::new(2)).unwrap()
        .into_iter().map(|(n, _)| n).collect();
    check("root-listing", root_names == ["hello.txt", "sub", "big.bin", "sparse",
        "indhole", "link", "fastlink", "chardev", "sock", "blkdev", "fifo",
        "double", "triple"]); // . .. filtered, ghost (inode 0) skipped
    check("lookup-path", fs.lookup("/sub/nested.txt").unwrap().0 == 16
        && fs.lookup("hello.txt").unwrap().0 == 11
        && fs.lookup("").unwrap().0 == 2
        && fs.lookup(".").unwrap().0 == 2
        && fs.lookup("..").unwrap().0 == 2
        && fs.lookup("sub/..").unwrap().0 == 2
        && matches!(fs.lookup("nope"), Err(FsError::NotFound))
        && matches!(fs.lookup("hello.txt/sub"), Err(FsError::NotDirectory)));
    check("read-hello", read_all(&fs, 11, 0, 64).unwrap() == b"hello ext2 world\n"
        && read_all(&fs, 11, 6, 4).unwrap() == b"ext2"
        && read_all(&fs, 11, 17, 4).unwrap().is_empty()
        && read_all(&fs, 11, 9999, 4).unwrap().is_empty());
    let md = fs.fs_read_metadata(INode::new(11)).unwrap();
    check("metadata-fabricated-uid-gid", md.file_type == FileType::Regular
        && md.size == 17 && md.uid == 0 && md.gid == 0 // inode says 1000/100
        && md.accessed == 111 && md.created == 222 && md.modified == 333
        && md.block_size == 1024 && md.blocks == 1 // 2 / (1024/512)
        && md.permissions.owner_read && md.permissions.owner_write
        && !md.permissions.owner_execute && md.permissions.other_read);
    check("metadata-types", fs.fs_read_metadata(INode::new(12)).unwrap().file_type == FileType::Directory
        && fs.fs_read_metadata(INode::new(17)).unwrap().file_type == FileType::Symlink
        && fs.fs_read_metadata(INode::new(19)).unwrap().file_type == FileType::Regular // chardev -> Regular
        && matches!(fs.fs_read_metadata(INode::new(0)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(33)), Err(FsError::NotFound)));
    check("inode-truncation", fs.fs_read_metadata(INode::new((1u64 << 32) + 11)).unwrap().size == 17);
    check("big-indirect", read_all(&fs, 13, 12 * 1024, 4).unwrap() == vec![43u8; 4]
        && read_all(&fs, 13, 11 * 1024 + 1020, 8).unwrap()
            == [41, 41, 41, 41, 43, 43, 43, 43]
        && read_all(&fs, 13, 12 * 1024, 16).unwrap() == vec![43u8; 5]);
    check("double-indirect", read_all(&fs, 23, 268 * 1024, 4).unwrap() == b"DDDD");
    check("triple-not-implemented",
        read_all(&fs, 24, (12 + 256 + 65536) * 1024, 4) == Err(FsError::NotImplemented));
    check("sparse-direct-reads-block0", read_all(&fs, 14, 0, 8).unwrap() == b"BOOTBLK!"
        && read_all(&fs, 14, 1024, 4).unwrap() == b"SSSS"
        && read_all(&fs, 14, 2048, 8).unwrap() == b"BOOTBLK!");
    check("sparse-indirect-notfound",
        read_all(&fs, 15, 12 * 1024, 4) == Err(FsError::NotFound));
    check("symlinks", read_all(&fs, 17, 0, 16).unwrap() == b"hello.txt"
        && read_all(&fs, 18, 0, 16) == Err(FsError::IoError)); // fast: "hell" as block no.
    check("mode-bit-confusion", read_all(&fs, 19, 0, 4).unwrap() == b"char"
        && fs.fs_read_dir(INode::new(20)).unwrap()[0].0 == "sockfile"
        && fs.fs_read_dir(INode::new(21)).unwrap()[0].0 == "blkfile"
        && fs.fs_read(INode::new(22), 0, &mut [0u8; 4]) == Err(FsError::InvalidArgument)
        && fs.fs_read(INode::new(12), 0, &mut [0u8; 4]) == Err(FsError::InvalidArgument)
        && fs.fs_read_dir(INode::new(11)) == Err(FsError::NotDirectory));
    let sub_names: Vec<String> = fs.fs_read_dir(INode::new(12)).unwrap()
        .into_iter().map(|(n, _)| n).collect();
    check("subdir-lossy-name", sub_names == ["nested.txt", "mystery", "\u{fffd}\u{fffd}"]
        && fs.fs_lookup(INode::new(12), "mystery").unwrap().as_u64() == 11);
    check("read-only", fs.fs_write(INode::new(11), 0, b"x") == Err(FsError::ReadOnly)
        && fs.fs_create(INode::new(2), "x", FileType::Regular) == Err(FsError::ReadOnly)
        && fs.fs_remove(INode::new(2), "hello.txt") == Err(FsError::ReadOnly)
        && fs.fs_write_metadata(INode::new(11), &md) == Err(FsError::ReadOnly));

    // --- mount / malformed images ---
    let mut img = base_image(); sb16(&mut img, 56, 0x1234);
    check("bad-magic", matches!(Ext2Fs::new(img, 512), Err(FsError::InvalidFilesystem)));
    check("truncated", matches!(Ext2Fs::new(vec![0u8; 1024], 512), Err(FsError::IoError))
        && matches!(Ext2Fs::new(Vec::new(), 512), Err(FsError::IoError)));
    check("device-block-size", matches!(Ext2Fs::new(base_image(), 4096), Err(FsError::IoError))
        && matches!(Ext2Fs::new(base_image(), 1024), Err(FsError::IoError)));
    // Spec-correct image: real descriptor at block 2, reserved
    // blocks 90. Mount succeeds; root is read from block 90.
    let mut img = base_image(); sb32(&mut img, 8, 90);
    let fs2 = mount(img);
    check("spec-correct-image-fails", fs2.fs_read_dir(INode::new(2)) == Err(FsError::NotDirectory));
    // And the real descriptor is ignored entirely:
    let mut img = base_image(); wr32(&mut img, 2 * BS + 8, 90);
    check("real-gd-ignored", mount(img).fs_read_dir(INode::new(2)).unwrap().len() == 13);
    // Feature flags ignored (ext4 extents would mount as ext2):
    let mut img = base_image(); sb32(&mut img, 96, 0x40);
    check("feature-flags-ignored", read_all(&mount(img), 11, 0, 5).unwrap() == b"hello");
    // rev 0: inode_size field ignored, 128 assumed.
    let mut img = base_image(); sb32(&mut img, 76, 0); sb16(&mut img, 88, 999);
    check("rev0-inode-size", read_all(&mount(img), 11, 0, 5).unwrap() == b"hello");
    // blocks_count = 0: mounts with zero descriptors, then panics.
    let mut img = base_image(); sb32(&mut img, 4, 0);
    let fs3 = mount(img);
    check("zero-blocks-panic", catch_unwind(AssertUnwindSafe(||
        fs3.fs_read_dir(INode::new(2)))).is_err());
    // Unchecked geometry: panics, not errors.
    let mut img = base_image(); sb32(&mut img, 32, 0);
    check("bpg-zero-panic", catch_unwind(AssertUnwindSafe(||
        Ext2Fs::new(img, 512))).is_err());
    let mut img = base_image(); sb32(&mut img, 24, 32);
    // 1024 << 32: panics with overflow checks on; in this -O
    // build the shift wraps to 1024 and the image mounts.
    check("log-block-size-32-wraps", read_all(&mount(img), 11, 0, 5).unwrap() == b"hello");
    let mut img = base_image(); sb32(&mut img, 40, 0);
    let fs4 = mount(img);
    check("ipg-zero-panic", catch_unwind(AssertUnwindSafe(||
        fs4.fs_read_dir(INode::new(2)))).is_err());
    let mut img = base_image(); sb32(&mut img, 24, 10); // 1 MiB blocks
    let fs5 = mount(img);
    check("huge-block-size-mounts", fs5.fs_read_dir(INode::new(2)) == Err(FsError::IoError));
    // inode_size unchecked:
    let mut img = base_image(); sb16(&mut img, 88, 0);
    check("inode-size-zero-aliases",
        mount(img).fs_read_dir(INode::new(2)) == Err(FsError::NotDirectory));
    let mut img = base_image(); sb16(&mut img, 88, 100);
    let fs6 = mount(img);
    check("inode-size-100-panic", catch_unwind(AssertUnwindSafe(||
        fs6.fs_read_metadata(INode::new(11)))).is_err());
    // Inode in a nonexistent group:
    let mut img = base_image(); sb32(&mut img, 0, 100000);
    let fs7 = mount(img);
    check("group-oob-panic", catch_unwind(AssertUnwindSafe(||
        fs7.fs_read_metadata(INode::new(5000)))).is_err());
    // Multi-group: descriptor table read is half length, later
    // groups parse as zeroes (inode_table = 0 = boot block).
    let mut img = base_image(); sb32(&mut img, 32, 2); sb32(&mut img, 0, 100000);
    let fs8 = mount(img);
    let md8 = fs8.fs_read_metadata(INode::new(40 * 32 + 1)).unwrap();
    check("multigroup-gd-truncated", md8.file_type == FileType::Directory
        && md8.size == u32::from_le_bytes(*b"BLK!") as u64);
    // Directory entries that run off the block:
    let mut img = base_image();
    dir_block(&mut img, 20, &[(0, b"", 0)]); // placeholder, rewritten below
    let o = 20 * BS;
    wr32(&mut img, o, 0); wr16(&mut img, o + 4, 1000); img[o + 6] = 0;
    wr32(&mut img, o + 1000, 11); wr16(&mut img, o + 1004, 24);
    img[o + 1006] = 100; img[o + 1007] = 1; img[o + 1008] = b'x';
    let fs9 = mount(img);
    check("name-len-oob-panic", catch_unwind(AssertUnwindSafe(||
        fs9.fs_read_dir(INode::new(2)))).is_err());
    let mut img = base_image();
    let o = 20 * BS;
    wr32(&mut img, o, 0); wr16(&mut img, o + 4, 1020); img[o + 6] = 0;
    let fs10 = mount(img);
    check("rec-len-to-edge-panic", catch_unwind(AssertUnwindSafe(||
        fs10.fs_read_dir(INode::new(2)))).is_err());

    println!("{pass}/{} passed", pass);
}
