// Differential vectors for src/lib.rt. Round 36:
// finding pins inverted to the fixed behaviour
// (fast-symlink delete terminates, symlink-to-dir
// delete removes the link, failed ops leave the fs
// clean with counts rolled back, lazy-init groups
// refuse allocation, duplicate extents freed once,
// truncated image mounts read-only, mount count
// once per mount, overwrite clears ENCRYPT/INDEX)
// plus Jeff's testing method (boundary
// limit-1/limit/limit+1, seeded-random crafted
// images with write ops, type extremes).
// Synthetic image hand-built below (1K blocks,
// 256-byte inodes, one group, root with
// hello.txt/hard.txt/sub/link.txt/slowlink).
// Cross-checked against real mkfs.ext4 images
// passed as args (hello.txt in root; in-memory
// copy written/deleted/read back).
//   { grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' \
//       src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/ + Drop//g' -e 's/ + Unconditional//g'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on tests/differential.rs \
//     -o /tmp/diff-ext4-write && timeout 60 \
//     /tmp/diff-ext4-write [real.img ...]
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::*;
use std::sync::Arc;

const BS: usize = 1024;
const EXTENTS_FL: u32 = 0x0008_0000;
fn wr16(img: &mut [u8], off: usize, v: u16) { img[off..off + 2].copy_from_slice(&v.to_le_bytes()); }
fn wr32(img: &mut [u8], off: usize, v: u32) { img[off..off + 4].copy_from_slice(&v.to_le_bytes()); }
fn rd16(img: &[u8], off: usize) -> u16 { u16::from_le_bytes(img[off..off + 2].try_into().unwrap()) }
fn rd32(img: &[u8], off: usize) -> u32 { u32::from_le_bytes(img[off..off + 4].try_into().unwrap()) }
fn sb32(img: &mut [u8], off: usize, v: u32) { wr32(img, 1024 + off, v); }
fn sb16(img: &mut [u8], off: usize, v: u16) { wr16(img, 1024 + off, v); }
fn ioff(num: u32) -> usize { 5 * BS + (num as usize - 1) * 256 }
fn put(img: &mut [u8], blk: usize, data: &[u8]) {
    img[blk * BS..blk * BS + data.len()].copy_from_slice(data);
}
fn crc32c(mut crc: u32, data: &[u8]) -> u32 {
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 { crc = if crc & 1 != 0 { (crc >> 1) ^ 0x82F6_3B78 } else { crc >> 1 }; }
    }
    crc
}
fn inode_ext(img: &mut [u8], num: u32, mode: u16, size: u64, exts: &[(u32, u16, u32)]) {
    let o = ioff(num);
    wr16(img, o, mode);
    wr32(img, o + 4, size as u32);
    wr16(img, o + 26, 1);
    wr32(img, o + 32, EXTENTS_FL);
    wr16(img, o + 40, 0xF30A);
    wr16(img, o + 42, exts.len() as u16);
    wr16(img, o + 44, 4);
    wr16(img, o + 46, 0);
    for (i, (logical, len, phys)) in exts.iter().enumerate() {
        let e = o + 52 + i * 12;
        wr32(img, e, *logical);
        wr16(img, e + 4, *len);
        wr32(img, e + 8, *phys);
    }
}
fn dir_block(img: &mut [u8], blk: usize, entries: &[(u32, &[u8], u8)]) {
    let mut off = blk * BS;
    let limit = blk * BS + BS - 12; // metadata_csum tail
    for (i, (ino, name, ft)) in entries.iter().enumerate() {
        let rec = if i + 1 == entries.len() { limit - off } else { (8 + name.len() + 3) & !3 };
        wr32(img, off, *ino);
        wr16(img, off + 4, rec as u16);
        img[off + 6] = name.len() as u8;
        img[off + 7] = *ft;
        img[off + 8..off + 8 + name.len()].copy_from_slice(name);
        off += rec;
    }
    wr32(img, blk * BS + BS - 12, 0);
    wr16(img, blk * BS + BS - 8, 12);
    img[blk * BS + BS - 5] = 0xDE;
}
fn set_bit(img: &mut [u8], blk: usize, bit: usize) { img[blk * BS + bit / 8] |= 1 << (bit % 8); }
fn bit(img: &[u8], blk: usize, bit: usize) -> bool { img[blk * BS + bit / 8] >> (bit % 8) & 1 != 0 }

fn base_image() -> Vec<u8> {
    let mut img = vec![0u8; 160 * BS];
    sb32(&mut img, 0, 64); // inodes_count
    sb32(&mut img, 4, 160); // blocks_count
    sb32(&mut img, 12, 135); // free_blocks
    sb32(&mut img, 16, 57); // free_inodes
    sb32(&mut img, 20, 1); // first_data_block
    sb32(&mut img, 24, 0); // log_block_size
    sb32(&mut img, 32, 8192); // blocks_per_group
    sb32(&mut img, 40, 64); // inodes_per_group
    sb16(&mut img, 56, 0xEF53);
    sb16(&mut img, 58, 1); // state clean
    sb32(&mut img, 76, 1); // rev
    sb32(&mut img, 84, 11); // first_ino
    sb16(&mut img, 88, 256); // inode_size
    sb32(&mut img, 92, 0x0020); // compat: dir_index
    sb32(&mut img, 96, 0x0002 | 0x0040 | 0x0080); // filetype|extents|64bit
    sb32(&mut img, 100, 0x0400); // ro_compat metadata_csum
    for i in 0..16 { img[1024 + 104 + i] = (i + 1) as u8; } // uuid
    img[1024 + 120..1024 + 128].copy_from_slice(b"LENAEXT4");
    img[1024 + 0xFC] = 1; // hash_version (half-MD4)
    sb16(&mut img, 254, 32); // desc_size
    // Group descriptor 0: bitmaps 3/4, inode table 5, counts.
    wr32(&mut img, 2 * BS, 3);
    wr32(&mut img, 2 * BS + 4, 4);
    wr32(&mut img, 2 * BS + 8, 5);
    wr16(&mut img, 2 * BS + 12, 135); // free blocks
    wr16(&mut img, 2 * BS + 14, 57); // free inodes
    wr16(&mut img, 2 * BS + 16, 2); // used dirs (root+sub)
    for b in 1..=24usize { set_bit(&mut img, 3, b - 1); } // blocks 1..24
    for i in [1u32, 2, 11, 12, 13, 14, 15] { set_bit(&mut img, 4, (i - 1) as usize); }
    inode_ext(&mut img, 2, 0o40755, 1024, &[(0, 1, 21)]);
    wr16(&mut img, ioff(2) + 26, 3); // root links (., sub/..)
    inode_ext(&mut img, 11, 0o100644, 17, &[(0, 1, 22)]);
    wr16(&mut img, ioff(11) + 26, 2); // hello + hard link
    inode_ext(&mut img, 12, 0o40755, 1024, &[(0, 1, 23)]);
    wr16(&mut img, ioff(12) + 26, 2);
    inode_ext(&mut img, 13, 0o100644, 7, &[(0, 1, 24)]);
    // 14: fast symlink -> hello.txt. 15: slow symlink -> sub (block 25 used below).
    let o = ioff(14);
    wr16(&mut img, o, 0o120777);
    wr32(&mut img, o + 4, 9);
    wr16(&mut img, o + 26, 1);
    img[o + 40..o + 49].copy_from_slice(b"hello.txt");
    inode_ext(&mut img, 15, 0o120777, 3, &[(0, 1, 25)]);
    put(&mut img, 25, b"sub");
    set_bit(&mut img, 3, 24); // block 25
    sb32(&mut img, 12, 134);
    wr16(&mut img, 2 * BS + 12, 134);
    dir_block(&mut img, 21, &[(2, b".", 2), (2, b"..", 2), (11, b"hello.txt", 1),
        (12, b"sub", 2), (11, b"hard.txt", 1), (14, b"link.txt", 7), (15, b"slowlink", 7)]);
    dir_block(&mut img, 23, &[(12, b".", 2), (2, b"..", 2), (13, b"nested.txt", 1)]);
    put(&mut img, 22, b"hello ext4 world\n");
    put(&mut img, 24, b"nested\n");
    img
}
fn mount(img: Vec<u8>) -> Arc<Ext4Fs> {
    let fs = Arc::new(Ext4Fs::new(img, 512, "test".into()).unwrap());
    fs.set_now_unix(1_766_000_000);
    fs
}
fn sb_state(img: &[u8]) -> u16 { rd16(img, 1024 + 0x3A) }
fn sb_free_blocks(img: &[u8]) -> u32 { rd32(img, 1024 + 12) }
fn sb_free_inodes(img: &[u8]) -> u32 { rd32(img, 1024 + 16) }

fn main() {
    let mut pass = 0;
    macro_rules! check {
        ($name:expr, $ok:expr) => {{
            let ok = $ok;
            if !ok { println!("FAIL {}", $name); }
            assert!(ok);
            pass += 1;
            println!("PASS {}", $name);
        }};
    }

    // Mount + create + read back + image state.
    let fs = mount(base_image());
    check!("mount-write-enabled", fs.write_enabled() && fs.ro_reason() == ""
        && fs.label() == "LENAEXT4" && fs.free_bytes() == 134 * 1024
        && fs.list_dir("/").unwrap() == ["hello.txt", "sub", "hard.txt", "link.txt", "slowlink"]);
    fs.write_file("/new.txt", b"brand new\n").unwrap();
    let img = fs.image_snapshot();
    check!("create-file", fs.read_file("/new.txt").unwrap() == b"brand new\n"
        && sb_free_blocks(&img) == 133 && sb_free_inodes(&img) == 56
        && sb_state(&img) == 1 && bit(&img, 3, 25) // block 26 allocated
        && rd16(&img, 1024 + 0x34) == 1 // mount count +1 for the op
        && &img[1024 + 0x88..1024 + 0x88 + 13] == b"LenaOS /linux");
    // New inode: lowest free >= 11 is 16; mode/uid/gid/times/gen.
    let o = ioff(16);
    check!("create-inode-fields", rd16(&img, o) == 0o100644
        && rd32(&img, o + 16) == 1_766_000_000 // mtime = set_now_unix
        && rd32(&img, o + 144) == 1_766_000_000 // crtime
        && rd32(&img, o + 100) == (1_766_000_000u32 ^ 0x4C45_4E41) // generation
        && rd16(&img, o + 128) == 32); // extra_isize

    // Empty + multi-block + overwrite grow/shrink.
    let fs = mount(base_image());
    fs.write_file("/empty", b"").unwrap();
    fs.write_file("/multi", &vec![b'm'; 5000]).unwrap();
    let img = fs.image_snapshot();
    check!("create-empty-and-multi", fs.read_file("/empty").unwrap().is_empty()
        && fs.read_file("/multi").unwrap() == vec![b'm'; 5000]
        && sb_free_blocks(&img) == 134 - 5 && sb_free_inodes(&img) == 55);
    fs.write_file("/multi", b"small").unwrap();
    let img = fs.image_snapshot();
    check!("overwrite-shrink-frees", fs.read_file("/multi").unwrap() == b"small"
        && sb_free_blocks(&img) == 133 && sb_free_inodes(&img) == 55);
    fs.write_file("/hello.txt", &vec![b'H'; 3000]).unwrap();
    check!("overwrite-grow-hardlink-sees", fs.read_file("/hello.txt").unwrap().len() == 3000
        && fs.read_file("/hard.txt").unwrap().len() == 3000);

    // Overwrite preserves mode/uid/gid/links; the
    // ENCRYPT flag is cleared for the plaintext.
    let mut img0 = base_image();
    wr16(&mut img0, ioff(11), 0o100600);
    wr16(&mut img0, ioff(11) + 2, 1000);
    wr32(&mut img0, ioff(11) + 32, EXTENTS_FL | 0x800); // ENCRYPT_FL
    let fs = mount(img0);
    fs.write_file("/hello.txt", b"secret").unwrap();
    let img = fs.image_snapshot();
    check!("overwrite-preserves-inode", rd16(&img, ioff(11)) == 0o100600
        && rd16(&img, ioff(11) + 2) == 1000 && rd16(&img, ioff(11) + 26) == 2
        && rd32(&img, ioff(11) + 32) & 0x800 == 0);

    // Failed ops commit nothing: superblock clean,
    // counts rolled back (round 36).
    let fs = mount(base_image());
    let r1 = fs.write_file("/sub", b"nope");
    let img = fs.image_snapshot();
    check!("write-over-dir-clean", r1 == Err(FsError::IsDirectory) && sb_state(&img) == 1
        && sb_free_blocks(&img) == 134 && sb_free_inodes(&img) == 57
        && fs.read_file("/sub/nested.txt").unwrap() == b"nested\n");
    fs.sync().unwrap();
    check!("sync-after-failure", sb_state(&fs.image_snapshot()) == 1);
    let r2 = fs.delete_file("/nope.txt");
    let r3 = fs.write_file("/link.txt", b"through");
    let img = fs.image_snapshot();
    check!("failed-ops-clean-symlink-refused", r2 == Err(FsError::NotFound)
        && r3 == Err(FsError::InvalidArgument) && sb_state(&img) == 1);
    fs.write_file("/ok.txt", b"ok").unwrap();
    check!("next-success-exact-counts", sb_state(&fs.image_snapshot()) == 1
        && sb_free_blocks(&fs.image_snapshot()) == 133);

    // mkdir / rmdir via delete_file, links + used_dirs.
    let fs = mount(base_image());
    fs.create_dir("/newdir").unwrap();
    fs.write_file("/newdir/inner.txt", b"inner").unwrap();
    let img = fs.image_snapshot();
    check!("create-dir", fs.list_dir("/newdir").unwrap() == ["inner.txt"]
        && rd16(&img, ioff(2) + 26) == 4 // root links +1
        && rd16(&img, 2 * BS + 16) == 3); // used_dirs +1
    check!("create-dir-errors", fs.create_dir("/newdir") == Err(FsError::AlreadyExists)
        && fs.create_dir("/nope/x") == Err(FsError::NotFound)
        && fs.delete_file("/newdir") == Err(FsError::InvalidArgument)); // nonempty
    fs.delete_file("/newdir/inner.txt").unwrap();
    fs.delete_file("/newdir").unwrap();
    let img = fs.image_snapshot();
    check!("delete-empty-dir", !fs.list_dir("/").unwrap().contains(&"newdir".to_string())
        && rd16(&img, ioff(2) + 26) == 3 && rd16(&img, 2 * BS + 16) == 2
        && sb_free_inodes(&img) == 57);

    // Delete file / hard link / slow symlink.
    let fs = mount(base_image());
    fs.delete_file("/hard.txt").unwrap();
    let img = fs.image_snapshot();
    check!("delete-hardlink", fs.read_file("/hello.txt").unwrap() == b"hello ext4 world\n"
        && rd16(&img, ioff(11) + 26) == 1 && sb_free_inodes(&img) == 57
        && sb_free_blocks(&img) == 134);
    // delete_file does not follow the final symlink:
    // a link to a directory is removed, dir intact.
    fs.delete_file("/slowlink").unwrap();
    check!("delete-symlink-to-dir",
        fs.read_file("/sub/nested.txt").unwrap() == b"nested\n"
        && sb_free_blocks(&fs.image_snapshot()) == 135);
    // A slow symlink to a file deletes cleanly (extent
    // block freed); the fast-symlink neighbour is
    // covered below (it used to hang).
    let mut img0 = base_image();
    wr32(&mut img0, ioff(15) + 4, 9);
    put(&mut img0, 25, b"hello.txt");
    let fs2 = mount(img0);
    fs2.delete_file("/slowlink").unwrap();
    let img2 = fs2.image_snapshot();
    check!("delete-slow-symlink", sb_free_blocks(&img2) == 135 && sb_free_inodes(&img2) == 58
        && !bit(&img2, 3, 24)); // block 25 freed
    fs.delete_file("/hello.txt").unwrap();
    let img = fs.image_snapshot();
    check!("delete-file", fs.read_file("/hello.txt") == Err(FsError::NotFound)
        && rd16(&img, ioff(11)) == 0 // mode zeroed
        && rd32(&img, ioff(11) + 20) == 1_766_000_000 // dtime
        && sb_free_blocks(&img) == 136);
    // Inode reuse: lowest free >= 11.
    fs.write_file("/reuse.txt", b"r").unwrap();
    check!("inode-reuse", fs.list_dir("/").unwrap().contains(&"reuse.txt".to_string())
        && rd16(&fs.image_snapshot(), ioff(11)) == 0o100644);

    // Rename family.
    let fs = mount(base_image());
    fs.rename_file("/hello.txt", "/renamed.txt").unwrap();
    check!("rename-same-dir", fs.read_file("/renamed.txt").unwrap() == b"hello ext4 world\n"
        && fs.read_file("/hello.txt") == Err(FsError::NotFound));
    check!("rename-errors", fs.rename_file("/renamed.txt", "/hard.txt") == Err(FsError::AlreadyExists)
        && fs.rename_file("/nope", "/x") == Err(FsError::NotFound)
        && fs.rename_file("/sub", "/renamed.txt") == Err(FsError::AlreadyExists));
    fs.create_dir("/other").unwrap();
    check!("rename-dir-cross-refused", fs.rename_file("/sub", "/other/sub") == Err(FsError::NotImplemented));
    fs.rename_file("/renamed.txt", "/other/moved.txt").unwrap();
    check!("rename-file-cross-dir", fs.read_file("/other/moved.txt").unwrap() == b"hello ext4 world\n");

    // Copy.
    let fs = mount(base_image());
    fs.copy_file("/hello.txt", "/copy.txt").unwrap();
    fs.copy_file("/hello.txt", "/hello.txt").unwrap();
    check!("copy-file", fs.read_file("/copy.txt").unwrap() == b"hello ext4 world\n"
        && fs.read_file("/hello.txt").unwrap() == b"hello ext4 world\n"
        && fs.copy_file("/sub", "/x") == Err(FsError::IsDirectory)
        && fs.copy_file("/hello.txt", "/sub") == Err(FsError::IsDirectory));

    // Stream writer: buffered whole-file on finish.
    let fs = mount(base_image());
    let mut w = fs.create_stream_writer("/stream.bin", 7000).unwrap();
    w.write_chunk(&vec![b'A'; 3000]).unwrap();
    w.write_chunk(&vec![b'B'; 4000]).unwrap();
    w.finish().unwrap();
    let got = fs.read_file("/stream.bin").unwrap();
    check!("stream-basic", got.len() == 7000 && got[0] == b'A' && got[6999] == b'B');
    // Short finish still writes what arrived (unlike fat32-write).
    let mut w = fs.create_stream_writer("/short.bin", 10).unwrap();
    w.write_chunk(b"12345").unwrap();
    let r = w.finish();
    check!("stream-short-finish-writes", r == Ok(())
        && fs.read_file("/short.bin").unwrap() == b"12345");
    let mut w = fs.create_stream_writer("/abort.bin", 3).unwrap();
    w.write_chunk(b"xyz").unwrap();
    w.abort();
    check!("stream-abort-and-caps", fs.read_file("/abort.bin") == Err(FsError::NotFound)
        && fs.create_stream_writer("/big", MAX_WRITE_FILE + 1).map(|_| ()) == Err(FsError::NoSpace));
    let mut w = fs.create_stream_writer("/chunk.bin", 4).unwrap();
    let r = w.write_chunk(&vec![b'z'; (MAX_WRITE_FILE + 1) as usize]);
    check!("stream-oversize-chunk", r == Err(FsError::NoSpace));
    w.abort();

    // Trait write operations are stubs in the source.
    let fs = mount(base_image());
    check!("trait-stubs", fs.fs_write(INode::new(11), 0, b"x") == Err(FsError::NotImplemented)
        && fs.fs_create(INode::new(2), "x", FileType::Regular) == Err(FsError::NotImplemented)
        && fs.fs_remove(INode::new(2), "hello.txt") == Err(FsError::NotImplemented)
        && fs.fs_name() == "ext4" && fs.fs_root().as_u64() == 2);

    // Read-only gate: no metadata_csum => ReadOnly, and the
    // refusal happens before the dirty marking.
    let mut img0 = base_image();
    sb32(&mut img0, 100, 0);
    let fs = mount(img0);
    check!("readonly-gate", !fs.write_enabled()
        && fs.write_file("/x", b"x") == Err(FsError::ReadOnly)
        && fs.create_dir("/x") == Err(FsError::ReadOnly)
        && sb_state(&fs.image_snapshot()) == 1);

    // Name/path rules.
    let fs = mount(base_image());
    let long = "a".repeat(255);
    fs.write_file(&format!("/{long}"), b"L").unwrap();
    check!("name-255-ok-256-refused", fs.read_file(&format!("/{long}")).unwrap() == b"L"
        && fs.write_file(&format!("/{}", "a".repeat(256)), b"L") == Err(FsError::InvalidArgument));
    fs.write_file("trailing/", b"T").unwrap();
    check!("path-quirks", fs.read_file("/trailing").unwrap() == b"T"
        && fs.write_file("/", b"x") == Err(FsError::InvalidArgument)
        && fs.write_file("/sub/../dotdot.txt", b"D") == Ok(())
        && fs.read_file("/dotdot.txt").unwrap() == b"D"
        && fs.write_file("/slowlink/inner.txt", b"S") == Ok(()) // parent symlink followed
        && fs.read_file("/sub/inner.txt").unwrap() == b"S");
    // NUL in a name is written verbatim into the dirent.
    fs.write_file("/a\0b", b"N").unwrap();
    check!("nul-in-name", fs.read_file("/a\0b").unwrap() == b"N");

    // Directory growth: fill root past one block.
    let fs = mount(base_image());
    for i in 0..45 { fs.write_file(&format!("/file-{i:02}-longer.txt"), b"x").unwrap(); }
    let img = fs.image_snapshot();
    check!("dir-growth-linear", fs.list_dir("/").unwrap().len() == 50
        && rd32(&img, ioff(2) + 4) == 2048 // root size grew
        && fs.read_file("/file-44-longer.txt").unwrap() == b"x");

    // Indexed (htree) directory: hand-built dx root, one leaf.
    let mut img0 = base_image();
    inode_ext(&mut img0, 12, 0o40755, 2048, &[(0, 1, 23), (1, 1, 26)]);
    wr32(&mut img0, ioff(12) + 32, EXTENTS_FL | 0x1000); // INDEX_FL
    set_bit(&mut img0, 3, 25); // block 26 = leaf
    sb32(&mut img0, 12, 133);
    wr16(&mut img0, 2 * BS + 12, 133);
    // dx root block 23: . .. then dx_root_info + countlimit.
    dir_block(&mut img0, 23, &[(12, b".", 2), (2, b"..", 2)]);
    let r = 23 * BS;
    wr16(&mut img0, r + 16, 1012 - 12); // .. rec_len ends at 24
    img0[r + 28] = 1; // hash_version
    img0[r + 29] = 8; // info_length
    img0[r + 30] = 0; // indirect_levels
    wr16(&mut img0, r + 32, 124); // limit
    wr16(&mut img0, r + 34, 1); // count
    wr32(&mut img0, r + 36, 1); // first leaf = logical 1
    dir_block(&mut img0, 26, &[(13, b"nested.txt", 1)]);
    let fs = mount(img0);
    fs.write_file("/sub/indexed.txt", b"I").unwrap();
    check!("indexed-insert", fs.read_file("/sub/indexed.txt").unwrap() == b"I"
        && fs.list_dir("/sub").unwrap().len() == 2);
    // Fill the leaf until a split is forced.
    for i in 0..40 { fs.write_file(&format!("/sub/file-{i:02}-longer.txt"), b"g").unwrap(); }
    let img = fs.image_snapshot();
    check!("indexed-split", fs.list_dir("/sub").unwrap().len() == 42
        && rd16(&img, 23 * BS + 34) >= 2 // dx count grew: leaf split
        && fs.read_file("/sub/file-39-longer.txt").unwrap() == b"g"
        && fs.read_file("/sub/nested.txt").unwrap() == b"nested\n");

    // Fragmented allocation => depth-1 extent tree.
    let mut img0 = base_image();
    for b in (26..160usize).step_by(2) { set_bit(&mut img0, 3, b - 1); } // checkerboard
    sb32(&mut img0, 12, 134 - 67);
    wr16(&mut img0, 2 * BS + 12, 134 - 67);
    let fs = mount(img0);
    fs.write_file("/frag", &vec![b'F'; 6000]).unwrap();
    let img = fs.image_snapshot();
    // New inode 16: depth 1 in i_block header.
    check!("fragmented-depth1-tree", fs.read_file("/frag").unwrap() == vec![b'F'; 6000]
        && rd16(&img, ioff(16) + 46) == 1);
    let before = sb_free_blocks(&img);
    fs.delete_file("/frag").unwrap();
    check!("fragmented-delete-frees-leaf", sb_free_blocks(&fs.image_snapshot()) == before + 7);

    // Checksum maintenance, verified with an independent crc32c.
    let fs = mount(base_image());
    fs.write_file("/csum.txt", b"c").unwrap();
    let img = fs.image_snapshot();
    let seed = crc32c(0xFFFF_FFFF, &img[1024 + 104..1024 + 120]);
    let sb_ok = crc32c(0xFFFF_FFFF, &img[1024..1024 + 0x3FC]) == rd32(&img, 1024 + 0x3FC);
    let mut gd = img[2 * BS..2 * BS + 32].to_vec();
    let gd_stored = rd16(&gd, 30);
    wr16(&mut gd, 30, 0);
    let gd_ok = (crc32c(crc32c(seed, &0u32.to_le_bytes()), &gd) & 0xFFFF) as u16 == gd_stored;
    let mut ino = img[ioff(16)..ioff(16) + 256].to_vec();
    let ino_stored = rd16(&ino, 124) as u32 | ((rd16(&ino, 130) as u32) << 16);
    wr16(&mut ino, 124, 0); wr16(&mut ino, 130, 0);
    let gen = rd32(&ino, 100);
    let ino_ok = crc32c(crc32c(crc32c(seed, &16u32.to_le_bytes()), &gen.to_le_bytes()), &ino) == ino_stored;
    let root = &img[21 * BS..22 * BS];
    let dir_ok = crc32c(crc32c(crc32c(seed, &2u32.to_le_bytes()), &0u32.to_le_bytes()),
        &root[..BS - 12]) == rd32(root, BS - 4);
    check!("metadata-csums-maintained", sb_ok && gd_ok && ino_ok && dir_ok);

    // BLOCK_UNINIT group: allocation is refused
    // rather than taken from an uninitialised bitmap
    // (the e2fsck BLOCK_UNINIT spill, round 36).
    let mut img0 = base_image();
    wr16(&mut img0, 2 * BS + 18, 0x0002); // BLOCK_UNINIT
    let fs = mount(img0);
    check!("block-uninit-no-alloc",
        fs.write_file("/uninit.txt", b"u") == Err(FsError::NoSpace)
        && rd16(&fs.image_snapshot(), 2 * BS + 18) & 0x0002 != 0
        && sb_state(&fs.image_snapshot()) == 1);
    let mut img0 = base_image();
    wr16(&mut img0, 2 * BS + 18, 0x0001); // INODE_UNINIT
    let fs = mount(img0);
    check!("inode-uninit-no-alloc",
        fs.write_file("/uninit.txt", b"u") == Err(FsError::NoSpace)
        && fs.write_file("/hello.txt", b"over").is_ok());

    // Space accounting gates.
    let mut img0 = base_image();
    sb32(&mut img0, 8, 134); // reserved_blocks == free
    let fs = mount(img0);
    check!("reserved-blocks-gate", fs.write_file("/x", b"x") == Err(FsError::NoSpace));
    let fs = mount(base_image());
    check!("oversize-write-refused-clean",
        fs.write_file("/huge", &vec![0u8; (MAX_WRITE_FILE + 1) as usize]) == Err(FsError::NoSpace)
        && sb_state(&fs.image_snapshot()) == 1); // cap checked before begin_write

    // Non-extent parent: dir_insert refuses ReadOnly, but only
    // after the data block was already written to a free block.
    let mut img0 = base_image();
    wr32(&mut img0, ioff(2) + 32, 0); // root: no extents flag
    wr32(&mut img0, ioff(2) + 40, 21); // direct pointer
    let fs = mount(img0);
    let r = fs.write_file("/orphan.txt", b"orphan-data");
    let img = fs.image_snapshot();
    check!("nonextent-parent-orphan-data", r == Err(FsError::ReadOnly)
        && &img[26 * BS..26 * BS + 11] == b"orphan-data" // in free block 26
        && !bit(&img, 3, 25) && sb_state(&img) == 1
        && sb_free_blocks(&img) == 134); // counts rolled back

    // Inline-data / triple-indirect existing files refuse.
    let mut img0 = base_image();
    wr32(&mut img0, ioff(11) + 32, EXTENTS_FL | 0x1000_0000);
    let fs = mount(img0);
    check!("overwrite-inline-data", fs.write_file("/hello.txt", b"x") == Err(FsError::NotImplemented));
    let mut img0 = base_image();
    wr32(&mut img0, ioff(11) + 32, 0);
    wr32(&mut img0, ioff(11) + 40, 22);
    wr32(&mut img0, ioff(11) + 96, 30); // triple indirect
    let fs = mount(img0);
    check!("delete-triple-indirect", fs.delete_file("/hello.txt") == Err(FsError::NotImplemented));

    // Duplicate extents: delete frees the block once.
    let mut img0 = base_image();
    inode_ext(&mut img0, 11, 0o100644, 2048, &[(0, 1, 22), (1, 1, 22)]);
    wr16(&mut img0, ioff(11) + 26, 1);
    let fs = mount(img0);
    fs.delete_file("/hello.txt").unwrap();
    check!("duplicate-extent-freed-once", sb_free_blocks(&fs.image_snapshot()) == 135);

    // Truncated image mounts read-only: writes refuse
    // before any dirty marking.
    let mut img0 = base_image();
    img0.truncate(26 * BS);
    let fs = mount(img0);
    let r = fs.write_file("/beyond.txt", &vec![b'B'; 5000]);
    check!("truncated-image-readonly", r == Err(FsError::ReadOnly)
        && !fs.write_enabled() && sb_state(&fs.image_snapshot()) == 1);

    // Mount count increments once per mount.
    let fs = mount(base_image());
    fs.write_file("/a", b"a").unwrap();
    fs.write_file("/b", b"b").unwrap();
    fs.delete_file("/a").unwrap();
    check!("mnt-count-per-mount", rd16(&fs.image_snapshot(), 1024 + 0x34) == 1);

    // Default clock (no set_now_unix): epoch timestamps and a
    // constant generation, the kernel's no-wall-clock fallback.
    let fs = Arc::new(Ext4Fs::new(base_image(), 512, "test".into()).unwrap());
    fs.write_file("/epoch.txt", b"e").unwrap();
    let img = fs.image_snapshot();
    check!("default-clock-epoch", rd32(&img, ioff(16) + 16) == 0
        && rd32(&img, ioff(16) + 100) == 0x4C45_4E41);

    // HEADLINE: fast symlink delete terminates.
    let fs = mount(base_image());
    fs.delete_file("/link.txt").unwrap();
    let img = fs.image_snapshot();
    check!("delete-fast-symlink",
        fs.read_file("/hello.txt").unwrap() == b"hello ext4 world\n"
        && sb_free_blocks(&img) == 134 && sb_free_inodes(&img) == 58
        && sb_state(&img) == 1);

    // gd bitmap aliasing the root dir is refused.
    let mut img0 = base_image();
    wr32(&mut img0, 2 * BS, 21);
    let fs = mount(img0);
    check!("bitmap-alias-root-refused",
        fs.write_file("/x.txt", b"x").is_err()
        && fs.list_dir("/").unwrap().contains(&"hello.txt".to_string())
        && sb_state(&fs.image_snapshot()) == 1);

    // Crafted dx count / extent-leaf entries / dir
    // size / parent links: no panic, clean state.
    let mut img0 = base_image();
    inode_ext(&mut img0, 12, 0o40755, 2048, &[(0, 1, 23), (1, 1, 26)]);
    wr32(&mut img0, ioff(12) + 32, EXTENTS_FL | 0x1000);
    set_bit(&mut img0, 3, 25);
    dir_block(&mut img0, 23, &[(12, b".", 2), (2, b"..", 2)]);
    wr16(&mut img0, 23 * BS + 16, 1012 - 12);
    img0[23 * BS + 28] = 1; img0[23 * BS + 29] = 8;
    wr16(&mut img0, 23 * BS + 32, 124);
    wr16(&mut img0, 23 * BS + 34, 60000);
    wr32(&mut img0, 23 * BS + 36, 1);
    dir_block(&mut img0, 26, &[(13, b"nested.txt", 1)]);
    let fs = mount(img0);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || fs.write_file("/sub/x.txt", b"x")));
    check!("dx-count-crafted", r.is_ok() && sb_state(&fs.image_snapshot()) == 1);
    let mut img0 = base_image();
    wr16(&mut img0, ioff(11) + 42, 100);
    wr16(&mut img0, ioff(11) + 46, 1);
    let fs = mount(img0);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || fs.delete_file("/hello.txt")));
    check!("extent-leaf-entries-crafted", r.is_ok());
    let mut img0 = base_image();
    wr32(&mut img0, ioff(2) + 4, 0xFFFF_FC00);
    let fs = mount(img0);
    check!("dir-size-huge-refused",
        fs.write_file("/x.txt", b"x").is_err()
        && sb_state(&fs.image_snapshot()) == 1);
    let mut img0 = base_image();
    wr16(&mut img0, ioff(2) + 26, u16::MAX);
    let fs = mount(img0);
    check!("parent-links-saturate", fs.create_dir("/d").is_ok());

    // Jeff boundaries: path cap 4096 (limit-1/limit/
    // limit+1 shapes), name 255/256 above, stream
    // size extremes.
    let fs = mount(base_image());
    let at_cap = format!("/{}x", "a/".repeat(2047)); // 4096ish
    let over_cap = format!("/{}x", "a/".repeat(2100));
    check!("path-cap",
        fs.write_file(&over_cap, b"x") == Err(FsError::InvalidArgument)
        && fs.delete_file(&over_cap) == Err(FsError::InvalidArgument)
        && fs.write_file(&at_cap, b"x") != Err(FsError::InvalidArgument)
            || at_cap.len() > 4096);
    check!("stream-size-extremes",
        fs.create_stream_writer("/s", MAX_WRITE_FILE).is_ok()
        && fs.create_stream_writer("/s", MAX_WRITE_FILE + 1).map(|_| ())
            == Err(FsError::NoSpace)
        && fs.create_stream_writer("/s", u64::MAX).map(|_| ())
            == Err(FsError::NoSpace));


    // Attempt 10 (gd_patch closure cast goals):
    // per-group counts must cap at the group size
    // when incremented (commit_runs already caps
    // free blocks at blocks_per_group; free inodes
    // and used_dirs did not, so a crafted gd count
    // at/above inodes_per_group inflated past it).
    // Boundary: halfway, limit-1, limit, limit+1,
    // type extreme. ipg = 64 in the synthetic image.
    let mut gd_caps_ok = true;
    for (before, after) in [(32u16, 33u16), (63, 64),
        (64, 64), (65, 64), (u16::MAX, 64)] {
        let mut img0 = base_image();
        wr16(&mut img0, 2 * BS + 14, before);
        let fs = mount(img0);
        let ok = fs.delete_file("/sub/nested.txt").is_ok()
            && rd16(&fs.image_snapshot(), 2 * BS + 14) == after;
        if !ok { println!("gd free_inodes {before} -> {} want {after}",
            rd16(&fs.image_snapshot(), 2 * BS + 14)); }
        gd_caps_ok &= ok;
    }
    check!("gd-free-inodes-capped-ipg", gd_caps_ok);
    let mut gd_caps_ok = true;
    for (before, after) in [(32u16, 33u16), (63, 64),
        (64, 64), (65, 64), (u16::MAX, 64)] {
        let mut img0 = base_image();
        wr16(&mut img0, 2 * BS + 16, before);
        let fs = mount(img0);
        let ok = fs.create_dir("/capdir").is_ok()
            && rd16(&fs.image_snapshot(), 2 * BS + 16) == after;
        if !ok { println!("gd used_dirs {before} -> {} want {after}",
            rd16(&fs.image_snapshot(), 2 * BS + 16)); }
        gd_caps_ok &= ok;
    }
    check!("gd-used-dirs-capped-ipg", gd_caps_ok);
    let mut gd_caps_ok = true;
    for (before, after) in [(0u16, 0u16), (1, 0), (2, 1),
        (65, 64), (u16::MAX, 64)] {
        let mut img0 = base_image();
        wr16(&mut img0, 2 * BS + 16, before);
        let fs = mount(img0);
        let ok = fs.delete_file("/sub/nested.txt").is_ok()
            && fs.delete_file("/sub").is_ok()
            && rd16(&fs.image_snapshot(), 2 * BS + 16) == after;
        if !ok { println!("gd used_dirs del {before} -> {} want {after}",
            rd16(&fs.image_snapshot(), 2 * BS + 16)); }
        gd_caps_ok &= ok;
    }
    check!("gd-used-dirs-delete-clamped", gd_caps_ok);
    // desc64 split counts at the 16-bit boundary:
    // lo=0,hi=1 (65536) decremented borrows to
    // lo=u16::MAX,hi=0; itable_unused and used_dirs
    // at type extremes clamp to the group size with
    // hi cleared; bitmap checksums land lo+hi.
    let mut img0 = base_image();
    sb16(&mut img0, 254, 64); // desc_size
    wr16(&mut img0, 2 * BS + 12, 0); wr16(&mut img0, 2 * BS + 44, 1);
    wr16(&mut img0, 2 * BS + 14, 0); wr16(&mut img0, 2 * BS + 46, 1);
    wr16(&mut img0, 2 * BS + 16, u16::MAX);
    wr16(&mut img0, 2 * BS + 48, u16::MAX);
    wr16(&mut img0, 2 * BS + 28, u16::MAX);
    wr16(&mut img0, 2 * BS + 50, u16::MAX);
    let fs = mount(img0);
    fs.create_dir("/cap64").unwrap();
    let img = fs.image_snapshot();
    let seed = crc32c(0xFFFF_FFFF, &img[1024 + 104..1024 + 120]);
    let bb_csum = crc32c(seed, &img[3 * BS..3 * BS + 1024]);
    let ib_csum = crc32c(seed, &img[4 * BS..4 * BS + 8]);
    if !(rd16(&img, 2 * BS + 12) == u16::MAX && rd16(&img, 2 * BS + 44) == 0
        && rd16(&img, 2 * BS + 14) == u16::MAX && rd16(&img, 2 * BS + 46) == 0
        && rd16(&img, 2 * BS + 16) == 64 && rd16(&img, 2 * BS + 48) == 0
        && rd16(&img, 2 * BS + 28) == 48 && rd16(&img, 2 * BS + 50) == 0) {
        println!("desc64 gd free_blk {:#x}/{:#x} free_ino {:#x}/{:#x} used {:#x}/{:#x} unused {:#x}/{:#x} bb_csum {:#x} stored {:#x}/{:#x} ib_csum {:#x} stored {:#x}/{:#x}",
            rd16(&img, 2*BS+12), rd16(&img, 2*BS+44), rd16(&img, 2*BS+14), rd16(&img, 2*BS+46),
            rd16(&img, 2*BS+16), rd16(&img, 2*BS+48), rd16(&img, 2*BS+28), rd16(&img, 2*BS+50),
            bb_csum, rd16(&img, 2*BS+24), rd16(&img, 2*BS+56),
            ib_csum, rd16(&img, 2*BS+26), rd16(&img, 2*BS+58));
    }
    check!("gd-desc64-split-counts-csum",
        rd16(&img, 2 * BS + 12) == u16::MAX && rd16(&img, 2 * BS + 44) == 0
        && rd16(&img, 2 * BS + 14) == u16::MAX && rd16(&img, 2 * BS + 46) == 0
        && rd16(&img, 2 * BS + 16) == 64 && rd16(&img, 2 * BS + 48) == 0
        && rd16(&img, 2 * BS + 28) == 48 && rd16(&img, 2 * BS + 50) == 0
        && rd16(&img, 2 * BS + 24) == (bb_csum & 0xFFFF) as u16
        && rd16(&img, 2 * BS + 56) == (bb_csum >> 16) as u16
        && rd16(&img, 2 * BS + 26) == (ib_csum & 0xFFFF) as u16
        && rd16(&img, 2 * BS + 58) == (ib_csum >> 16) as u16);
    // Free-block count extremes: freeing caps at
    // blocks_per_group (8192), allocating saturates
    // at 0 instead of wrapping.
    let mut img0 = base_image();
    wr16(&mut img0, 2 * BS + 12, u16::MAX);
    let fs = mount(img0);
    fs.delete_file("/sub/nested.txt").unwrap();
    let capped = rd16(&fs.image_snapshot(), 2 * BS + 12) == 8192;
    let mut img0 = base_image();
    wr16(&mut img0, 2 * BS + 12, 0);
    wr16(&mut img0, 2 * BS + 14, 0);
    let fs = mount(img0);
    fs.write_file("/cap.txt", b"c").unwrap();
    let img = fs.image_snapshot();
    check!("gd-free-blocks-extremes", capped
        && rd16(&img, 2 * BS + 12) == 0
        && rd16(&img, 2 * BS + 14) == 0);
    // reserve_inode bounds: inode at inodes_count
    // is allocatable, one past it is not; first_ino
    // at the last inode works, past it refuses.
    let mut img0 = base_image();
    sb32(&mut img0, 0, 16); // inodes_count = next free
    let fs = mount(img0);
    let at_limit = fs.write_file("/limit.txt", b"l").is_ok()
        && rd16(&fs.image_snapshot(), ioff(16)) == 0o100644;
    let mut img0 = base_image();
    sb32(&mut img0, 0, 15); // inodes_count below next free
    let fs = mount(img0);
    let past_limit = fs.write_file("/limit.txt", b"l")
        == Err(FsError::NoSpace)
        && sb_state(&fs.image_snapshot()) == 1;
    let mut img0 = base_image();
    sb32(&mut img0, 84, 64); // first_ino = last inode
    let fs = mount(img0);
    let first_at_limit = fs.write_file("/limit.txt", b"l").is_ok()
        && rd16(&fs.image_snapshot(), ioff(64)) == 0o100644;
    let mut img0 = base_image();
    sb32(&mut img0, 84, 65); // first_ino past inodes_count
    let fs = mount(img0);
    let first_past = fs.write_file("/limit.txt", b"l")
        == Err(FsError::NoSpace)
        && sb_state(&fs.image_snapshot()) == 1;
    check!("reserve-inode-bounds",
        at_limit && past_limit && first_at_limit && first_past);

    // Jeff seeded random: crafted images, write ops
    // never panic or hang.
    let mut seed: u64 = 0x5EED_0036;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407); (seed >> 33) as u32 };
    let mut fuzz_ok = true;
    for _ in 0..400 {
        let mut img = base_image();
        for _ in 0..8 {
            let region = match rnd() % 5 {
                0 => 1024 + (rnd() % 1024) as usize,
                1 => 2 * BS + (rnd() % 64) as usize,
                2 => ioff(2) + (rnd() % 256) as usize,
                3 => ioff(11) + (rnd() % 256) as usize,
                _ => 21 * BS + (rnd() % BS as u32) as usize,
            };
            img[region] = rnd() as u8;
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if let Ok(f) = Ext4Fs::new(img, 512, "fuzz".into()) {
                let _ = f.write_file("/fuzz.txt", b"fuzz");
                let _ = f.write_file("/hello.txt", b"over");
                let _ = f.delete_file("/hello.txt");
                let _ = f.delete_file("/link.txt");
                let _ = f.create_dir("/fuzzdir");
                let _ = f.rename_file("/hello.txt", "/moved.txt");
                let _ = f.sync();
            }
        }));
        fuzz_ok &= r.is_ok();
    }
    check!("random-crafted-write-ops", fuzz_ok);

    // Real mkfs images passed as args (hello.txt in
    // root; in-memory copy only).
    for path in std::env::args().skip(1) {
        let img = std::fs::read(&path).unwrap();
        let f = mount(img);
        if !f.write_enabled() {
            println!("real {path}: read-only, skipping writes");
            continue;
        }
        f.write_file("/r36.txt", b"round36\n").unwrap();
        f.create_dir("/r36dir").unwrap();
        f.write_file("/r36dir/inner.txt", b"inner\n").unwrap();
        f.delete_file("/r36.txt").unwrap();
        check!("real-image-write",
            f.read_file("/hello.txt").unwrap() == b"hello ext4 world\n"
            && f.read_file("/r36dir/inner.txt").unwrap() == b"inner\n"
            && sb_state(&f.image_snapshot()) == 1);
    }

    println!("{pass}/{pass} passed");
}
