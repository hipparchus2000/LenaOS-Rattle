// Differential vectors for src/lib.rt. proved as Rattle round 26;
// run against contract-stripped Rust with overflow-checks on:
//   { grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-ext2 && timeout 60 /tmp/diff-ext2
// Delete tests/lib.rs afterwards; it is generated.
// Round 26: pins inverted to the batch-3 fixed behaviour
// (spec-correct image reads, geometry rejected not panicked,
// rec_len 0 is an error not a hang, sparse holes are zeroes,
// fast symlink inline, exact mode-type checks, real uid/gid,
// no INode truncation) plus Jeff's testing method (21 Dec
// 2026): boundary limit-1/limit/limit+1, seeded random
// samples in/above/below the valid range, and storage-type
// boundaries with halfway values. Fixed LCG seed.
#[path = "lib.rs"]
mod lib;
use lib::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }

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

// Spec-correct 1K image: superblock at byte 1024, real group
// descriptor at block 2, inode table at block 5, one group.
fn base_image() -> Vec<u8> {
    let mut img = vec![0u8; 96 * BS];
    put(&mut img, 0, b"BOOTBLK!");
    sb32(&mut img, 0, 32); // inodes_count
    sb32(&mut img, 4, 96); // blocks_count
    sb32(&mut img, 8, 5); // r_blocks_count
    sb32(&mut img, 20, 1); // first_data_block
    sb32(&mut img, 24, 0); // log_block_size (1024)
    sb32(&mut img, 32, 8192); // blocks_per_group
    sb32(&mut img, 40, 32); // inodes_per_group
    sb16(&mut img, 56, 0xEF53); // magic
    sb32(&mut img, 76, 1); // rev_level
    sb16(&mut img, 88, 128); // inode_size
    sb32(&mut img, 96, 0x2); // feature_incompat: filetype
    // Real group descriptor at block 2.
    wr32(&mut img, 2 * BS, 3); // block_bitmap
    wr32(&mut img, 2 * BS + 4, 4); // inode_bitmap
    wr32(&mut img, 2 * BS + 8, 5); // inode_table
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
    inode(&mut img, 18, 0o120777, 5, &[0x6c6c6568, 0x6f]); // fast "hello"
    let o18 = 5 * BS + 17 * 128;
    wr32(&mut img, o18 + 28, 0); // fast symlink: no blocks
    inode(&mut img, 19, 0o020644, 4, &[47]); // char device
    inode(&mut img, 20, 0o140755, 1024, &[48]); // socket
    inode(&mut img, 21, 0o060644, 1024, &[49]); // block device
    inode(&mut img, 22, 0o010644, 0, &[]); // fifo
    let mut dbl = vec![0u32; 14]; dbl[13] = 50;
    inode(&mut img, 23, 0o100644, 269 * 1024, &dbl);
    let mut tpl = vec![0u32; 15]; tpl[14] = 53;
    inode(&mut img, 24, 0o100644, (12 + 256 + 65536 + 1) * 1024, &tpl);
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
    wr32(&mut img, 53 * BS, 54);
    wr32(&mut img, 54 * BS, 55);
    wr32(&mut img, 55 * BS, 56);
    put(&mut img, 56, &vec![b'T'; BS]);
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

// Spec-correct 2048/4096-byte block image: superblock still
// at byte 1024 (inside block 0), descriptor at block 1,
// inode table block 4, root dir block 5, hello block 6.
fn big_block_image(bs: usize) -> Vec<u8> {
    let mut img = vec![0u8; 16 * bs];
    sb32(&mut img, 0, 32);
    sb32(&mut img, 4, 16);
    sb32(&mut img, 20, 0); // first_data_block
    sb32(&mut img, 24, if bs == 2048 { 1 } else { 2 });
    sb32(&mut img, 32, (bs * 8) as u32);
    sb32(&mut img, 40, 32);
    sb16(&mut img, 56, 0xEF53);
    sb32(&mut img, 76, 1);
    sb16(&mut img, 88, 128);
    sb32(&mut img, 96, 0x2);
    wr32(&mut img, bs, 2);
    wr32(&mut img, bs + 4, 3);
    wr32(&mut img, bs + 8, 4);
    let it = 4 * bs;
    wr16(&mut img, it + 128, 0o40755); // inode 2
    wr32(&mut img, it + 128 + 4, bs as u32);
    wr32(&mut img, it + 128 + 40, 5);
    wr16(&mut img, it + 10 * 128, 0o100644); // inode 11
    wr32(&mut img, it + 10 * 128 + 4, 5);
    wr32(&mut img, it + 10 * 128 + 40, 6);
    let d = 5 * bs;
    wr32(&mut img, d, 2); wr16(&mut img, d + 4, 12); img[d + 6] = 1; img[d + 7] = 2; img[d + 8] = b'.';
    wr32(&mut img, d + 12, 11); wr16(&mut img, d + 16, (bs - 12) as u16);
    img[d + 18] = 9; img[d + 19] = 1;
    img[d + 20..d + 29].copy_from_slice(b"hello.txt");
    img[6 * bs..6 * bs + 5].copy_from_slice(b"bigbs");
    img
}

fn mount(img: Vec<u8>) -> Ext2Fs { Ext2Fs::new(img, 512).unwrap() }
fn read_all(fs: &Ext2Fs, ino: u64, off: u64, n: usize) -> FsResult<Vec<u8>> {
    let mut buf = vec![0u8; n];
    let got = fs.fs_read(INode::new(ino), off, &mut buf)?;
    buf.truncate(got);
    Ok(buf)
}
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let fs = mount(base_image());

    check!("name-root", fs.fs_name() == "ext2" && fs.fs_root().as_u64() == 2);
    let root_names: Vec<String> = fs.fs_read_dir(INode::new(2)).unwrap()
        .into_iter().map(|(n, _)| n).collect();
    check!("spec-correct-root-listing", root_names == ["hello.txt", "sub", "big.bin", "sparse",
        "indhole", "link", "fastlink", "chardev", "sock", "blkdev", "fifo",
        "double", "triple"]); // . .. filtered, ghost (inode 0) skipped
    check!("lookup-path", fs.lookup("/sub/nested.txt").unwrap().0 == 16
        && fs.lookup("hello.txt").unwrap().0 == 11
        && fs.lookup("").unwrap().0 == 2
        && fs.lookup(".").unwrap().0 == 2
        && fs.lookup("..").unwrap().0 == 2
        && fs.lookup("sub/..").unwrap().0 == 2
        && fs.lookup("//sub//nested.txt//").unwrap().0 == 16
        && matches!(fs.lookup("nope"), Err(FsError::NotFound))
        && matches!(fs.lookup("hello.txt/sub"), Err(FsError::NotDirectory))
        && matches!(fs.fs_lookup(INode::new(2), ""), Err(FsError::NotFound))
        && matches!(fs.fs_lookup(INode::new(2), &"x".repeat(256)), Err(FsError::NotFound)));
    check!("read-hello-boundaries", read_all(&fs, 11, 0, 64).unwrap() == b"hello ext2 world\n"
        && read_all(&fs, 11, 6, 4).unwrap() == b"ext2"
        && read_all(&fs, 11, 16, 4).unwrap() == b"\n" // size-1
        && read_all(&fs, 11, 17, 4).unwrap().is_empty() // size
        && read_all(&fs, 11, 18, 4).unwrap().is_empty() // size+1
        && read_all(&fs, 11, 0, 0).unwrap().is_empty()
        && read_all(&fs, 11, u64::MAX, 4).unwrap().is_empty()
        && read_all(&fs, 11, 1u64 << 63, 4).unwrap().is_empty());
    let md = fs.fs_read_metadata(INode::new(11)).unwrap();
    check!("metadata-real-uid-gid", md.file_type == FileType::Regular
        && md.size == 17 && md.uid == 1000 && md.gid == 100
        && md.accessed == 111 && md.created == 222 && md.modified == 333
        && md.block_size == 1024 && md.blocks == 1
        && md.permissions.owner_read && md.permissions.owner_write
        && !md.permissions.owner_execute && md.permissions.other_read);
    check!("metadata-types-exact", fs.fs_read_metadata(INode::new(12)).unwrap().file_type == FileType::Directory
        && fs.fs_read_metadata(INode::new(17)).unwrap().file_type == FileType::Symlink
        && fs.fs_read_metadata(INode::new(19)).unwrap().file_type == FileType::CharDevice
        && fs.fs_read_metadata(INode::new(20)).unwrap().file_type == FileType::Socket
        && fs.fs_read_metadata(INode::new(21)).unwrap().file_type == FileType::BlockDevice
        && fs.fs_read_metadata(INode::new(22)).unwrap().file_type == FileType::Fifo
        && matches!(fs.fs_read_metadata(INode::new(0)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(1)), Err(FsError::NotFound)) // mode 0
        && matches!(fs.fs_read_metadata(INode::new(32)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(33)), Err(FsError::NotFound)));
    check!("inode-no-truncation", matches!(fs.fs_read_metadata(INode::new((1u64 << 32) + 11)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(u32::MAX as u64)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(u64::MAX)), Err(FsError::NotFound))
        && matches!(fs.fs_read_metadata(INode::new(1u64 << 63)), Err(FsError::NotFound)));
    check!("big-indirect", read_all(&fs, 13, 12 * 1024, 4).unwrap() == vec![43u8; 4]
        && read_all(&fs, 13, 11 * 1024 + 1020, 8).unwrap()
            == [41, 41, 41, 41, 43, 43, 43, 43]
        && read_all(&fs, 13, 12 * 1024, 16).unwrap() == vec![43u8; 5]);
    check!("double-indirect", read_all(&fs, 23, 268 * 1024, 4).unwrap() == b"DDDD");
    check!("triple-indirect", read_all(&fs, 24, (12 + 256 + 65536) * 1024, 4).unwrap() == b"TTTT");
    check!("sparse-holes-zero", read_all(&fs, 14, 0, 8).unwrap() == [0u8; 8]
        && read_all(&fs, 14, 1024, 4).unwrap() == b"SSSS"
        && read_all(&fs, 14, 2048, 8).unwrap() == [0u8; 8]
        && read_all(&fs, 15, 12 * 1024, 4).unwrap() == [0u8; 4]);
    check!("symlinks-fast-slow", read_all(&fs, 17, 0, 16).unwrap() == b"hello.txt"
        && read_all(&fs, 18, 0, 16).unwrap() == b"hello"
        && read_all(&fs, 18, 4, 16).unwrap() == b"o"
        && read_all(&fs, 18, 5, 16).unwrap().is_empty());
    check!("mode-type-exact", matches!(read_all(&fs, 19, 0, 4), Err(FsError::InvalidArgument))
        && matches!(fs.fs_read_dir(INode::new(20)), Err(FsError::NotDirectory))
        && matches!(fs.fs_read_dir(INode::new(21)), Err(FsError::NotDirectory))
        && matches!(fs.fs_read(INode::new(22), 0, &mut [0u8; 4]), Err(FsError::InvalidArgument))
        && matches!(fs.fs_read(INode::new(12), 0, &mut [0u8; 4]), Err(FsError::IsDirectory))
        && matches!(fs.fs_read_dir(INode::new(11)), Err(FsError::NotDirectory)));
    let sub_names: Vec<String> = fs.fs_read_dir(INode::new(12)).unwrap()
        .into_iter().map(|(n, _)| n).collect();
    check!("subdir-nonutf8-omitted", sub_names == ["nested.txt", "mystery"]
        && fs.fs_lookup(INode::new(12), "mystery").unwrap().as_u64() == 11);
    check!("read-only", fs.fs_write(INode::new(11), 0, b"x") == Err(FsError::ReadOnly)
        && fs.fs_create(INode::new(2), "x", FileType::Regular) == Err(FsError::ReadOnly)
        && fs.fs_remove(INode::new(2), "hello.txt") == Err(FsError::ReadOnly)
        && fs.fs_write_metadata(INode::new(11), &md) == Err(FsError::ReadOnly));

    // --- device / block sizes: boundary + type boundaries ---
    check!("device-block-sizes", Ext2Fs::new(base_image(), 512).is_ok()
        && Ext2Fs::new(base_image(), 1024).is_ok()
        && matches!(Ext2Fs::new(base_image(), 2048), Err(FsError::InvalidFilesystem)) // dev > fs block
        && matches!(Ext2Fs::new(base_image(), 4096), Err(FsError::InvalidFilesystem))
        && matches!(Ext2Fs::new(base_image(), 0), Err(FsError::InvalidFilesystem))
        && matches!(Ext2Fs::new(base_image(), 511), Err(FsError::InvalidFilesystem))
        && matches!(Ext2Fs::new(base_image(), 513), Err(FsError::InvalidFilesystem))
        && matches!(Ext2Fs::new(base_image(), 8192), Err(FsError::InvalidFilesystem))
        && matches!(Ext2Fs::new(base_image(), usize::MAX), Err(FsError::InvalidFilesystem)));
    for bs in [2048usize, 4096] {
        let f = Ext2Fs::new(big_block_image(bs), bs).unwrap();
        check!("big-block-image", read_all(&f, 11, 0, 8).unwrap() == b"bigbs"
            && f.fs_read_dir(INode::new(2)).unwrap().len() == 1
            && f.fs_read_metadata(INode::new(11)).unwrap().block_size == bs as u32
            && Ext2Fs::new(big_block_image(bs), 512).is_ok());
    }
    check!("big-block-dev-too-big", matches!(Ext2Fs::new(big_block_image(2048), 4096), Err(FsError::InvalidFilesystem)));

    // --- mount validation: rejected, never panic ---
    let mut img = base_image(); sb16(&mut img, 56, 0x1234);
    check!("bad-magic", matches!(Ext2Fs::new(img, 512), Err(FsError::InvalidFilesystem)));
    check!("truncated", matches!(Ext2Fs::new(vec![0u8; 1024], 512), Err(FsError::IoError))
        && matches!(Ext2Fs::new(vec![0u8; 2047], 512), Err(FsError::IoError))
        && matches!(Ext2Fs::new(Vec::new(), 512), Err(FsError::IoError)));
    // Descriptor is really read now: pointing it at zeroes
    // breaks root; pointing it past the table bound refuses.
    let mut img = base_image(); wr32(&mut img, 2 * BS + 8, 90);
    check!("gd-actually-read", matches!(mount(img).fs_read_dir(INode::new(2)), Err(FsError::NotFound)));
    let mut img = base_image(); wr32(&mut img, 2 * BS + 8, 95);
    check!("gd-table-overflow-refused", matches!(Ext2Fs::new(img, 512), Err(FsError::InvalidFilesystem)));
    let mut img = base_image(); wr32(&mut img, 2 * BS, 96);
    check!("gd-bitmap-oob-refused", matches!(Ext2Fs::new(img, 512), Err(FsError::InvalidFilesystem)));
    let mut img = base_image(); sb32(&mut img, 96, 0x40);
    check!("extents-refused", matches!(Ext2Fs::new(img, 512), Err(FsError::InvalidFilesystem)));
    let mut img = base_image(); sb32(&mut img, 96, 0);
    check!("no-filetype-walk-refused", matches!(mount(img).fs_read_dir(INode::new(2)), Err(FsError::InvalidFilesystem)));
    let mut img = base_image(); sb32(&mut img, 76, 0); sb16(&mut img, 88, 999);
    check!("rev0-inode-size-ignored", read_all(&mount(img), 11, 0, 5).unwrap() == b"hello");
    let mut img = base_image(); sb32(&mut img, 76, 2);
    check!("rev2-refused", matches!(Ext2Fs::new(img, 512), Err(FsError::InvalidFilesystem)));
    for (off, val) in [(4u32, 0u32), (4, 97), (0, 0), (0, 33), (32, 0), (32, 8193),
                       (40, 0), (40, 8193), (40, 16), (24, 1), (24, 3), (24, 10),
                       (24, 32), (24, u32::MAX), (20, 0), (20, 2), (8, 97),
                       (12, 97), (16, 33), (28, 3)] {
        let mut img = base_image(); sb32(&mut img, off as usize, val);
        check!("geometry-refused", matches!(Ext2Fs::new(img, 512), Err(FsError::InvalidFilesystem)));
    }
    let mut img = base_image(); sb32(&mut img, 4, 95);
    check!("blocks-count-95-mounts", Ext2Fs::new(img, 512).is_ok());
    for bad in [0u16, 64, 100, 2048, 8192, u16::MAX] {
        let mut img = base_image(); sb16(&mut img, 88, bad);
        check!("inode-size-refused", matches!(Ext2Fs::new(img, 512), Err(FsError::InvalidFilesystem)));
    }
    let mut img = base_image(); sb16(&mut img, 88, 256);
    check!("inode-size-256-mounts", Ext2Fs::new(img, 512).is_ok());
    // uid/gid high halves at rev >= 1.
    let mut img = base_image();
    wr16(&mut img, 5 * BS + 10 * 128 + 120, 1);
    wr16(&mut img, 5 * BS + 10 * 128 + 122, 2);
    let mdh = mount(img).fs_read_metadata(INode::new(11)).unwrap();
    check!("uid-gid-high", mdh.uid == 65536 + 1000 && mdh.gid == 131072 + 100);
    // Large-file high half only with the ro-compat feature.
    let mut img = base_image(); wr32(&mut img, 5 * BS + 10 * 128 + 108, 1);
    check!("large-file-feature-off", mount(img.clone()).fs_read_metadata(INode::new(11)).unwrap().size == 17);
    sb32(&mut img, 100, 0x2);
    let fsl = mount(img);
    check!("large-file-feature-on", fsl.fs_read_metadata(INode::new(11)).unwrap().size == (1u64 << 32) + 17
        && read_all(&fsl, 11, 1u64 << 32, 4).unwrap() == [0u8; 4]); // triple hole
    // Multi-group: descriptor table really spans both groups.
    let mut img = base_image();
    sb32(&mut img, 32, 48); sb32(&mut img, 0, 64);
    wr32(&mut img, 2 * BS + 32, 60);
    wr32(&mut img, 2 * BS + 36, 61);
    wr32(&mut img, 2 * BS + 40, 63); // group 1 inode table
    wr16(&mut img, 63 * BS, 0o100644); // inode 33
    wr32(&mut img, 63 * BS + 4, 4);
    wr32(&mut img, 63 * BS + 40, 64);
    put(&mut img, 64, b"grp1");
    let fsm = mount(img);
    check!("multigroup", read_all(&fsm, 33, 0, 4).unwrap() == b"grp1"
        && fsm.fs_read_dir(INode::new(2)).unwrap().len() == 13);
    // Block pointer boundaries: 95 is the last block, 96 is out.
    let mut img = base_image(); wr32(&mut img, 5 * BS + 10 * 128 + 40, 95);
    check!("ptr-last-block", read_all(&mount(img), 11, 0, 4).unwrap() == [0u8; 4]);
    let mut img = base_image(); wr32(&mut img, 5 * BS + 10 * 128 + 40, 96);
    check!("ptr-oob-refused", matches!(read_all(&mount(img), 11, 0, 4), Err(FsError::InvalidFilesystem)));
    let mut img = base_image(); wr32(&mut img, 42 * BS, u32::MAX);
    check!("indirect-ptr-max-refused", matches!(read_all(&mount(img), 13, 12 * 1024, 4), Err(FsError::InvalidFilesystem)));

    // --- directory corruption: errors, never hang/panic ---
    let dir_cases: Vec<Box<dyn Fn(&mut Vec<u8>)>> = vec![
        Box::new(|img| { wr16(img, 20 * BS + 4, 0); }),          // rec_len 0 (was hang)
        Box::new(|img| { wr16(img, 20 * BS + 4, 4); }),          // rec_len < 8
        Box::new(|img| { wr16(img, 20 * BS + 4, 10); }),         // rec_len % 4
        Box::new(|img| { wr16(img, 20 * BS + 4, 1028); }),       // rec_len past block
        Box::new(|img| { img[20 * BS + 6] = 100; }),             // name_len past rec_len
        Box::new(|img| { img[20 * BS + 6] = 0; }),               // live entry, no name
        Box::new(|img| { wr32(img, 20 * BS, 33); }),             // inode > inodes_count
        Box::new(|img| { wr32(img, 5 * BS + 128 + 4, 1000); }),  // dir size not whole blocks
        Box::new(|img| { wr32(img, 5 * BS + 128 + 4, 97 * 1024); }), // dir bigger than fs
    ];
    for case in &dir_cases {
        let mut img = base_image(); case(&mut img);
        let f = mount(img);
        check!("dir-corruption-refused", matches!(f.fs_read_dir(INode::new(2)), Err(FsError::InvalidFilesystem))
            && matches!(f.lookup("hello.txt"), Err(FsError::InvalidFilesystem)));
    }

    // --- Jeff seeded random: valid range, above, below ---
    let mut rng = Lcg(0xE272_2026_1221);
    let hello = b"hello ext2 world\n";
    let mut ok = true;
    for _ in 0..60 {
        let off = rng.below(24) as usize; // in, at and past size 17
        let n = rng.below(24) as usize;
        let got = read_all(&fs, 11, off as u64, n).unwrap();
        let want: Vec<u8> = if off >= 17 { Vec::new() } else {
            hello[off..(off + n).min(17)].to_vec()
        };
        if got != want { ok = false; }
    }
    check!("seeded-reads-hello", ok);
    let mut ok = true;
    for _ in 0..60 {
        // big.bin model: direct blocks 30..41 filled with their
        // block number, indirect block 43, size 12K+5.
        let off = rng.below(12 * 1024 + 64) as usize;
        let n = rng.below(64) as usize;
        let got = read_all(&fs, 13, off as u64, n).unwrap();
        let size = 12 * 1024 + 5;
        let want: Vec<u8> = if off >= size { Vec::new() } else {
            (off..(off + n).min(size)).map(|p| {
                if p < 12 * 1024 { (30 + p / 1024) as u8 } else { 43 }
            }).collect()
        };
        if got != want { ok = false; }
    }
    check!("seeded-reads-big", ok);
    let mut ok = true;
    for _ in 0..40 {
        // Inode numbers: in range, above, type boundaries.
        let v = match rng.below(4) {
            0 => rng.below(40),
            1 => 32 + rng.below(1000),
            2 => (1u64 << 32) + rng.below(40),
            _ => u64::MAX - rng.below(1000),
        };
        let r = catch_unwind(AssertUnwindSafe(|| fs.fs_read_metadata(INode::new(v))));
        if r.is_err() { ok = false; }
    }
    check!("seeded-inode-numbers-no-panic", ok);
    // Malformed superblocks: mutate one field to a seeded
    // value; mount + use must error or work, never panic/hang.
    let fields = [0usize, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 76, 92, 96, 100];
    let mut ok = true;
    for _ in 0..300 {
        let mut img = base_image();
        let f = fields[rng.below(fields.len() as u64) as usize];
        let v = rng.next() as u32;
        sb32(&mut img, f, v);
        let r = catch_unwind(AssertUnwindSafe(|| {
            if let Ok(f) = Ext2Fs::new(img, 512) {
                let _ = f.fs_read_dir(INode::new(2));
                let _ = f.fs_read_metadata(INode::new(11));
                let _ = read_all(&f, 11, 0, 64);
                let _ = f.lookup("hello.txt");
            }
        }));
        if r.is_err() { ok = false; }
    }
    check!("seeded-malformed-superblock-no-panic", ok);
    // Random images, magic forced half the time.
    let mut ok = true;
    for i in 0..100 {
        let mut img = vec![0u8; 96 * BS];
        for b in img.iter_mut() { *b = rng.next() as u8; }
        if i % 2 == 0 { sb16(&mut img, 56, 0xEF53); }
        let r = catch_unwind(AssertUnwindSafe(|| {
            if let Ok(f) = Ext2Fs::new(img, 512) {
                let _ = f.fs_read_dir(INode::new(2));
                let _ = read_all(&f, 2, 0, 64);
            }
        }));
        if r.is_err() { ok = false; }
    }
    check!("seeded-random-image-no-panic", ok);

    unsafe { println!("{}/{} passed", PASS, PASS + FAIL); }
    unsafe { assert_eq!(FAIL, 0); }
}
