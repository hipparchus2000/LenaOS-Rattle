// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// the synthetic image is hand-built below from the FAT32
// on-disk layout and every write is verified against the
// resulting image bytes (FAT copies, directory slots, FSInfo)
// and/or read back through the scaffolding read path.
// Expected values encode as-is behaviour, findings included
// (see lib.rt header / README). NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs \
//     -o /tmp/diff-fat32-write && /tmp/diff-fat32-write
// (Delete tests/lib.rs afterwards; it is generated.)
// NOTE: find_free_dir_slot on a cyclic directory chain loops
// forever (no bound, unlike scan_dir_entries). That pin is
// by construction only -- running it would hang this test.
// Layout: 512-byte sectors/clusters, reserved 2 (boot,
// FSInfo), 2 FATs of 1 sector, data from sector 4, so
// cluster c is at byte (c+2)*512; 64 sectors total (data
// clusters 2..=61) but the FAT has 128 entries -- the gap
// is itself one of the findings. Root cluster 2 holds
// HELLO.TXT (cluster 3, "hello") and SUB (cluster 4,
// containing NEST.TXT cluster 5, "nest").
#[path = "lib.rs"]
mod lib;
use lib::*;

const EOF: u32 = 0x0FFFFFFF;
fn wr16(img: &mut [u8], off: usize, v: u16) { img[off..off + 2].copy_from_slice(&v.to_le_bytes()); }
fn wr32(img: &mut [u8], off: usize, v: u32) { img[off..off + 4].copy_from_slice(&v.to_le_bytes()); }
fn rd32(img: &[u8], off: usize) -> u32 { u32::from_le_bytes(img[off..off + 4].try_into().unwrap()) }
fn coff(c: u32) -> usize { (c as usize + 2) * 512 }
fn set_fat(img: &mut [u8], c: u32, v: u32) {
    wr32(img, 1024 + c as usize * 4, v);
    wr32(img, 1536 + c as usize * 4, v);
}
fn fat_val(img: &[u8], c: u32, copy: usize) -> u32 {
    rd32(img, (2 + copy) * 512 + c as usize * 4)
}
fn entry(img: &mut [u8], cluster: u32, slot: usize, name: &[u8; 11], attrs: u8, start: u32, size: u32) {
    let o = coff(cluster) + slot * 32;
    img[o..o + 11].copy_from_slice(name);
    img[o + 11] = attrs;
    wr16(img, o + 20, (start >> 16) as u16);
    wr16(img, o + 26, start as u16);
    wr32(img, o + 28, size);
}
fn slot(img: &[u8], cluster: u32, slot: usize) -> &[u8] {
    &img[coff(cluster) + slot * 32..coff(cluster) + slot * 32 + 32]
}
fn slot_start(img: &[u8], cluster: u32, s: usize) -> u32 {
    let b = slot(img, cluster, s);
    ((u16::from_le_bytes([b[20], b[21]]) as u32) << 16)
        | u16::from_le_bytes([b[26], b[27]]) as u32
}
fn slot_size(img: &[u8], cluster: u32, s: usize) -> u32 { rd32(img, coff(cluster) + s * 32 + 28) }
fn lfn_entry(img: &mut [u8], cluster: u32, s: usize, name: &str) {
    // One LFN entry (order 0x41) holding up to 13 chars.
    let o = coff(cluster) + s * 32;
    let chars: Vec<u16> = name.encode_utf16().collect();
    img[o] = 0x41;
    img[o + 11] = 0x0F;
    for (i, off) in [(0usize, 1usize), (1, 3), (2, 5), (3, 7), (4, 9),
                     (5, 14), (6, 16), (7, 18), (8, 20), (9, 22), (10, 24),
                     (11, 28), (12, 30)] {
        let v = if i < chars.len() { chars[i] } else if i == chars.len() { 0 } else { 0xFFFF };
        wr16(img, o + off, v);
    }
}
fn fill_root_dummies(img: &mut [u8], from: usize, to: usize) {
    for i in from..to {
        let name = format!("DUMMY{:02} TXT", i);
        entry(img, 2, i, name.as_bytes().try_into().unwrap(), 0x20, 0, 0);
    }
}
fn base_image() -> Vec<u8> {
    let mut img = vec![0u8; 64 * 512];
    wr16(&mut img, 11, 512); // bytes/sector
    img[13] = 1; // sectors/cluster
    wr16(&mut img, 14, 2); // reserved
    img[16] = 2; // FAT count
    wr32(&mut img, 32, 64); // total sectors
    wr32(&mut img, 36, 1); // sectors/FAT
    wr32(&mut img, 44, 2); // root cluster
    wr16(&mut img, 48, 1); // FSInfo sector
    img[66] = 0x29; // boot sig
    // FSInfo with stale counts.
    wr32(&mut img, 512, 0x41615252);
    wr32(&mut img, 512 + 484, 0x61417272);
    wr32(&mut img, 512 + 488, 999);
    wr32(&mut img, 512 + 492, 999);
    img[512 + 510] = 0x55; img[512 + 511] = 0xAA;
    set_fat(&mut img, 0, 0xFFFFFFF8);
    set_fat(&mut img, 1, 0xFFFFFFFF);
    for c in 2..=5 { set_fat(&mut img, c, EOF); }
    entry(&mut img, 2, 0, b"HELLO   TXT", 0x20, 3, 5);
    entry(&mut img, 2, 1, b"SUB        ", 0x10, 4, 0);
    entry(&mut img, 4, 0, b".          ", 0x10, 4, 0);
    entry(&mut img, 4, 1, b"..         ", 0x10, 2, 0);
    entry(&mut img, 4, 2, b"NEST    TXT", 0x20, 5, 4);
    img[coff(3)..coff(3) + 5].copy_from_slice(b"hello");
    img[coff(5)..coff(5) + 4].copy_from_slice(b"nest");
    img
}
fn mount(img: Vec<u8>) -> Fat32Fs { Fat32Fs::new(img, 512, 64 * 1024 * 1024).unwrap() }
fn fsinfo(img: &[u8]) -> (u32, u32) { (rd32(img, 512 + 488), rd32(img, 512 + 492)) }

fn main() {
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        if !ok { println!("FAIL {name}"); } assert!(ok); pass += 1; println!("PASS {name}");
    };

    // Mount: free count counts FAT entries, not disk clusters
    // (128 entries - 2 reserved - 4 used = 122, although only
    // 56 of the 60 on-disk data clusters are free).
    let fs = mount(base_image());
    check("mount-free-count-from-fat-size", fs.free_cluster_count() == 122
        && fs.list_dir("/").unwrap() == ["hello.txt", "sub"]
        && fs.read_file("hello.txt").unwrap() == b"hello"
        && fs.read_file("sub/nest.txt").unwrap() == b"nest");

    // New small file: first free cluster, both FAT copies,
    // zero tail, zero timestamps, FSInfo updated.
    let fs = mount(base_image());
    fs.write_file("new.txt", b"abc").unwrap();
    let img = fs.image_snapshot();
    check("write-new-small", fs.read_file("new.txt").unwrap() == b"abc"
        && slot(&img, 2, 2)[0..11] == *b"NEW     TXT"
        && slot(&img, 2, 2)[11] == 0x20
        && slot_start(&img, 2, 2) == 6 && slot_size(&img, 2, 2) == 3
        && slot(&img, 2, 2)[12..20].iter().all(|b| *b == 0) // no clock
        && slot(&img, 2, 2)[22..26].iter().all(|b| *b == 0)
        && fat_val(&img, 6, 0) == EOF && fat_val(&img, 6, 1) == EOF
        && img[coff(6) + 3..coff(6) + 512].iter().all(|b| *b == 0)
        && fs.free_cluster_count() == 121 && fsinfo(&img) == (121, 7));

    // Multi-cluster chain.
    let fs = mount(base_image());
    let data: Vec<u8> = (0..1200u32).map(|i| (i % 251) as u8).collect();
    fs.write_file("big.bin", &data).unwrap();
    let img = fs.image_snapshot();
    check("write-multi-cluster", fs.read_file("big.bin").unwrap() == data
        && fat_val(&img, 6, 0) == 7 && fat_val(&img, 7, 0) == 8
        && fat_val(&img, 8, 0) == EOF && fs.free_cluster_count() == 119);

    // Overwrite: new chain first, old freed after.
    let fs = mount(base_image());
    fs.write_file("hello.txt", b"0123456789").unwrap();
    let img = fs.image_snapshot();
    check("write-overwrite", fs.read_file("hello.txt").unwrap() == b"0123456789"
        && slot_start(&img, 2, 0) == 6 && slot_size(&img, 2, 0) == 10
        && fat_val(&img, 3, 0) == 0 && fs.free_cluster_count() == 122
        && fsinfo(&img) == (122, 3));
    let fs = mount(base_image());
    fs.write_file("sub/nest.txt", &vec![b'N'; 600]).unwrap();
    let img = fs.image_snapshot();
    check("write-overwrite-subdir", fs.read_file("sub/nest.txt").unwrap() == vec![b'N'; 600]
        && fat_val(&img, 5, 0) == 0 && fat_val(&img, 6, 0) == 7);

    // Empty files get cluster 0; fs_write then refuses them.
    let fs = mount(base_image());
    fs.write_file("empty.txt", b"").unwrap();
    let img = fs.image_snapshot();
    check("write-empty", slot_start(&img, 2, 2) == 0 && slot_size(&img, 2, 2) == 0
        && fs.read_file("empty.txt").unwrap().is_empty()
        && fs.fs_write(INode::new(0), 0, b"x") == Err(FsError::InvalidArgument)
        && fs.free_cluster_count() == 122);
    fs.write_file("hello.txt", b"").unwrap();
    let img = fs.image_snapshot();
    check("write-empty-overwrite-frees", slot_start(&img, 2, 0) == 0
        && fat_val(&img, 3, 0) == 0 && fs.free_cluster_count() == 123);

    // 8.3 name rules.
    let fs = mount(base_image());
    check("name-validation",
        fs.write_file("longname9.txt", b"x") == Err(FsError::InvalidArgument)
        && fs.write_file("a..txt", b"x") == Err(FsError::InvalidArgument)
        && fs.write_file(".txt", b"x") == Err(FsError::InvalidArgument)
        && fs.write_file("has space.txt", b"x") == Err(FsError::InvalidArgument)
        && fs.write_file("caf\u{e9}.txt", b"x") == Err(FsError::InvalidArgument)
        && fs.write_file("foo.", b"x").is_ok()
        && fs.write_file("mixed.Txt", b"y").is_ok()
        && fs.list_dir("/").unwrap() == ["hello.txt", "sub", "foo", "mixed.txt"]);
    check("name-error-messages", Fat32Fs::name_error("ok.txt").is_none()
        && Fat32Fs::name_error("").unwrap().contains("no filename")
        && Fat32Fs::name_error("longname9.txt").unwrap().contains("limit is 8")
        && Fat32Fs::name_error("a.longext").unwrap().contains("limit is 3")
        && Fat32Fs::name_error("a b.txt").unwrap().contains("not allowed"));

    // Trailing slash: split_parent trims, so this is a file.
    let fs = mount(base_image());
    fs.write_file("newdir/", b"x").unwrap();
    check("write-trailing-slash-is-file",
        fs.read_file("newdir").unwrap() == b"x"
        && fs.list_dir("/").unwrap().contains(&"newdir".to_string()));

    // HEADLINE: write_file over a directory converts it to a
    // file and frees the directory's cluster chain.
    let fs = mount(base_image());
    fs.write_file("sub", b"now a file").unwrap();
    let img = fs.image_snapshot();
    check("write-over-directory", fs.read_file("sub").unwrap() == b"now a file"
        && slot(&img, 2, 1)[11] == 0x20 // DIRECTORY bit cleared
        && fat_val(&img, 4, 0) == 0 // directory chain freed
        && fat_val(&img, 5, 0) == EOF // nest.txt orphaned, still allocated
        && fs.read_file("sub/nest.txt") == Err(FsError::NotDirectory));

    // Read-only/hidden attrs neither block nor are cleared;
    // old timestamps are carried over on overwrite.
    let mut img = base_image();
    img[coff(2) + 11] = 0x23; // RO|hidden|archive
    wr16(&mut img, coff(2) + 22, 0x1234); // modify time
    let fs = mount(img);
    fs.write_file("hello.txt", b"new").unwrap();
    let img = fs.image_snapshot();
    check("overwrite-preserves-attrs-times", slot(&img, 2, 0)[11] == 0x23
        && slot(&img, 2, 0)[22..24] == 0x1234u16.to_le_bytes()
        && fs.delete_file("hello.txt").is_ok());

    // Delete.
    let fs = mount(base_image());
    fs.delete_file("hello.txt").unwrap();
    let img = fs.image_snapshot();
    check("delete-file", slot(&img, 2, 0)[0] == 0xE5
        && fat_val(&img, 3, 0) == 0 && fs.free_cluster_count() == 123
        && fs.list_dir("/").unwrap() == ["sub"]
        && fs.delete_file("hello.txt") == Err(FsError::NotFound)
        && fs.delete_file("sub") == Err(FsError::IsDirectory)
        && fs.fs_remove(INode::new(2), "sub") == Err(FsError::IsDirectory));

    // LFN assembly in THIS source is fixed (fat-read-path
    // pins the old ".htmlhello"); delete clears same-cluster
    // LFN entries.
    let mut img = base_image();
    lfn_entry(&mut img, 2, 2, "longfile.txt");
    entry(&mut img, 2, 3, b"LONGFI~1TXT", 0x20, 6, 4);
    set_fat(&mut img, 6, EOF);
    img[coff(6)..coff(6) + 4].copy_from_slice(b"long");
    let fs = mount(img);
    check("lfn-fixed-in-this-source",
        fs.list_dir("/").unwrap() == ["hello.txt", "sub", "longfile.txt"]
        && fs.read_file("longfile.txt").unwrap() == b"long");
    fs.delete_file("longfile.txt").unwrap();
    let img = fs.image_snapshot();
    check("delete-clears-lfn-same-cluster",
        slot(&img, 2, 2)[0] == 0xE5 && slot(&img, 2, 3)[0] == 0xE5
        && fat_val(&img, 6, 0) == 0);

    // Writing by the 8.3 alias does not find the LFN file:
    // a second entry with the same 8.3 name appears.
    let mut img = base_image();
    lfn_entry(&mut img, 2, 2, "hello.html");
    entry(&mut img, 2, 3, b"HELLO   HTM", 0x20, 6, 4);
    set_fat(&mut img, 6, EOF);
    img[coff(6)..coff(6) + 4].copy_from_slice(b"html");
    let fs = mount(img);
    fs.write_file("hello.htm", b"new!").unwrap();
    let img = fs.image_snapshot();
    check("write-lfn-alias-duplicates",
        fs.list_dir("/").unwrap() == ["hello.txt", "sub", "hello.html", "hello.htm"]
        && slot(&img, 2, 4)[0..11] == *b"HELLO   HTM"
        && fs.read_file("hello.html").unwrap() == b"html"
        && fs.read_file("hello.htm").unwrap() == b"new!");

    // Overwriting an LFN file by a matching name leaves the
    // LFN entries in place (rename clears them; write does not).
    let mut img = base_image();
    lfn_entry(&mut img, 2, 2, "data.txt");
    entry(&mut img, 2, 3, b"DATA    TXT", 0x20, 6, 3);
    set_fat(&mut img, 6, EOF);
    let fs = mount(img);
    fs.write_file("data.txt", b"newdata").unwrap();
    let img = fs.image_snapshot();
    check("write-leaves-stale-lfn", slot(&img, 2, 2)[0] == 0x41
        && fs.read_file("data.txt").unwrap() == b"newdata");

    // LFN at a cluster boundary survives deletion and is
    // inherited by the next file in the freed slot.
    let mut img = base_image();
    fill_root_dummies(&mut img, 2, 15);
    lfn_entry(&mut img, 2, 15, "ghost.txt");
    set_fat(&mut img, 2, 6);
    set_fat(&mut img, 6, EOF);
    entry(&mut img, 6, 0, b"GHOST   TXT", 0x20, 7, 5);
    set_fat(&mut img, 7, EOF);
    img[coff(7)..coff(7) + 5].copy_from_slice(b"ghost");
    let fs = mount(img);
    fs.delete_file("ghost.txt").unwrap();
    fs.write_file("newfile.txt", b"newdata").unwrap();
    check("lfn-across-cluster-inherited",
        fs.list_dir("/").unwrap().contains(&"ghost.txt".to_string())
        && !fs.list_dir("/").unwrap().contains(&"newfile.txt".to_string())
        && fs.read_file("ghost.txt").unwrap() == b"newdata");

    // Rename, same directory.
    let fs = mount(base_image());
    fs.rename_file("hello.txt", "bye.txt").unwrap();
    check("rename-same-dir", fs.read_file("bye.txt").unwrap() == b"hello"
        && fs.rename_file("bye.txt", "sub") == Err(FsError::AlreadyExists)
        && fs.rename_file("nope.txt", "x.txt") == Err(FsError::NotFound)
        && fs.rename_file("bye.txt", "BYE.TXT") == Err(FsError::AlreadyExists));

    // Rename across directories; a moved directory's ".."
    // still points at its old parent.
    let fs = mount(base_image());
    fs.create_dir("sub/inner").unwrap();
    fs.rename_file("sub/inner", "inner").unwrap();
    fs.rename_file("hello.txt", "sub/moved.txt").unwrap();
    let img = fs.image_snapshot();
    let inner_cluster = slot_start(&img, 2, 2);
    check("rename-across-dirs-dotdot-stale",
        fs.read_file("sub/moved.txt").unwrap() == b"hello"
        && fs.list_dir("inner").unwrap().is_empty()
        && slot_start(&img, inner_cluster, 1) == 4); // ".." = sub, not root

    // Subtree refusal is lexical + case-sensitive.
    let fs = mount(base_image());
    check("rename-subtree-lexical",
        fs.rename_file("sub", "sub/inner") == Err(FsError::InvalidArgument)
        && fs.rename_file("hello.txt", "hello.txt/b.txt") == Err(FsError::InvalidArgument));
    let fs = mount(base_image());
    fs.rename_file("sub", "SUB/inner").unwrap(); // case differs: allowed
    let img = fs.image_snapshot();
    // The entry is created inside sub itself and the root
    // entry deleted: a self-referential orphan directory.
    check("rename-case-cycle-orphans",
        fs.list_dir("/").unwrap() == ["hello.txt"]
        && slot(&img, 4, 3)[0..11] == *b"INNER      "
        && slot_start(&img, 4, 3) == 4
        && fs.list_dir("sub") == Err(FsError::NotFound));

    // create_dir: "."/".." written, ".." is the parent cluster
    // even for root (spec wants 0 there).
    let fs = mount(base_image());
    fs.create_dir("docs").unwrap();
    let img = fs.image_snapshot();
    check("create-dir", slot_start(&img, 2, 2) == 6
        && slot(&img, 6, 0)[0..11] == *b".          "
        && slot_start(&img, 6, 0) == 6 && slot_start(&img, 6, 1) == 2
        && fs.list_dir("docs").unwrap().is_empty()
        && fs.create_dir("docs") == Err(FsError::AlreadyExists)
        && fs.create_dir("nope/docs") == Err(FsError::NotFound)
        && fs.create_dir("longdirname") == Err(FsError::InvalidArgument));
    fs.write_file("docs/a.txt", b"a").unwrap();
    check("create-dir-then-write", fs.read_file("docs/a.txt").unwrap() == b"a");

    // copy_file.
    let fs = mount(base_image());
    fs.copy_file("hello.txt", "copy.txt").unwrap();
    let img = fs.image_snapshot();
    check("copy-file", fs.read_file("copy.txt").unwrap() == b"hello"
        && slot_start(&img, 2, 2) != 3
        && fs.copy_file("hello.txt", "sub") == Err(FsError::IsDirectory)
        && fs.copy_file("sub", "x.txt") == Err(FsError::IsDirectory)
        && fs.copy_file("nope.txt", "x.txt") == Err(FsError::NotFound));
    fs.copy_file("hello.txt", "hello.txt").unwrap();
    check("copy-onto-itself", fs.read_file("hello.txt").unwrap() == b"hello");

    // StreamWriter: chunked write, finish swaps entry.
    let fs = mount(base_image());
    {
        let mut w = fs.create_stream_writer("big.bin", 1200).unwrap();
        w.write_chunk(&vec![b'A'; 500]).unwrap();
        w.write_chunk(&vec![b'B'; 500]).unwrap();
        w.write_chunk(&vec![b'C'; 200]).unwrap();
        w.finish().unwrap();
    }
    let got = fs.read_file("big.bin").unwrap();
    check("stream-basic", got.len() == 1200 && got[0] == b'A'
        && got[600] == b'B' && got[1199] == b'C'
        && fs.free_cluster_count() == 119);

    // Drop/abort before finish: old file untouched, chain freed.
    let fs = mount(base_image());
    {
        let mut w = fs.create_stream_writer("hello.txt", 3).unwrap();
        w.write_chunk(b"xyz").unwrap();
    } // dropped
    let img = fs.image_snapshot();
    check("stream-drop-aborts", fs.read_file("hello.txt").unwrap() == b"hello"
        && fat_val(&img, 6, 0) == 0 && fs.free_cluster_count() == 122);
    {
        let mut w = fs.create_stream_writer("hello.txt", 3).unwrap();
        w.write_chunk(b"xyz").unwrap();
        w.abort();
    }
    check("stream-abort", fs.read_file("hello.txt").unwrap() == b"hello"
        && fs.free_cluster_count() == 122);

    // Over-size chunk refused without consuming; short finish
    // aborts and frees.
    let fs = mount(base_image());
    {
        let mut w = fs.create_stream_writer("s.txt", 5).unwrap();
        assert!(w.write_chunk(b"123456") == Err(FsError::InvalidArgument));
        w.write_chunk(b"12345").unwrap();
        w.finish().unwrap();
    }
    let short = {
        let mut w = fs.create_stream_writer("t.txt", 10).unwrap();
        w.write_chunk(b"12345").unwrap();
        w.finish()
    };
    check("stream-oversize-and-short", fs.read_file("s.txt").unwrap() == b"12345"
        && short == Err(FsError::InvalidArgument)
        && fs.read_file("t.txt") == Err(FsError::NotFound)
        && fs.free_cluster_count() == 121);

    // Zero-size stream; directory and >4GiB refused up front.
    let fs = mount(base_image());
    {
        let w = fs.create_stream_writer("zero.txt", 0).unwrap();
        w.finish().unwrap();
    }
    let img = fs.image_snapshot();
    check("stream-zero-and-refusals", slot_start(&img, 2, 2) == 0
        && matches!(fs.create_stream_writer("sub", 10), Err(FsError::IsDirectory))
        && matches!(fs.create_stream_writer("huge.bin", 0x1_0000_0000),
                    Err(FsError::InvalidArgument))
        && fs.free_cluster_count() == 122);

    // Trait write operations.
    let fs = mount(base_image());
    let ino = fs.fs_create(INode::new(2), "vfs.txt", FileType::Regular).unwrap();
    let n = fs.fs_write(ino, 0, b"hello vfs").unwrap();
    let img = fs.image_snapshot();
    check("fs-create-write", ino.as_u64() == 6 && n == 9
        && slot_size(&img, 2, 2) == 9
        && fs.read_file("vfs.txt").unwrap() == b"hello vfs"
        && fs.fs_create(INode::new(2), "vfs.txt", FileType::Regular)
            == Err(FsError::AlreadyExists));
    let link = fs.fs_create(INode::new(2), "link.txt", FileType::Symlink).unwrap();
    let img = fs.image_snapshot();
    check("fs-create-symlink-is-regular", link.as_u64() == 7
        && slot(&img, 2, 3)[11] == 0x20
        && fs.fs_write_metadata(ino, &Metadata {
            file_type: FileType::Regular, size: 0,
            permissions: Permissions { owner_read: true, owner_write: true,
                owner_execute: false, group_read: true, group_write: false,
                group_execute: false, other_read: true, other_write: false,
                other_execute: false },
            created: 0, modified: 0, accessed: 0, uid: 0, gid: 0,
            nlink: 1, block_size: 512, blocks: 1 }) == Err(FsError::ReadOnly));
    let dir = fs.fs_create(INode::new(2), "vfsdir", FileType::Directory).unwrap();
    check("fs-create-dir-remove", fs.list_dir("vfsdir").unwrap().is_empty()
        && dir.as_u64() == 8
        && fs.fs_remove(INode::new(2), "vfs.txt").is_ok()
        && fs.read_file("vfs.txt") == Err(FsError::NotFound));

    // fs_write sparse gap: allocated but not zeroed, so stale
    // disk bytes become file content.
    let mut img = base_image();
    for c in [7u32, 8] { for b in &mut img[coff(c)..coff(c) + 512] { *b = 0xAA; } }
    let fs = mount(img);
    let ino = fs.fs_create(INode::new(2), "sparse.bin", FileType::Regular).unwrap();
    fs.fs_write(ino, 600, b"END").unwrap();
    let got = fs.read_file("sparse.bin").unwrap();
    check("fs-write-sparse-stale-gap", got.len() == 603
        && got[512..600].iter().all(|b| *b == 0xAA)
        && &got[600..] == b"END");

    // Empty fs_write at an offset still extends + grows size.
    let fs = mount(base_image());
    let ino = fs.fs_create(INode::new(2), "e.bin", FileType::Regular).unwrap();
    let n = fs.fs_write(ino, 1024, b"").unwrap();
    let img = fs.image_snapshot();
    check("fs-write-empty-extends", n == 0 && fat_val(&img, 6, 0) == 7
        && fat_val(&img, 7, 0) == 8 && slot_size(&img, 2, 2) == 1024);

    // fs_write size update scans the root only: a subdir file
    // grows data but not size.
    let fs = mount(base_image());
    fs.fs_write(INode::new(5), 4, b"more").unwrap();
    let img = fs.image_snapshot();
    check("fs-write-subdir-size-stale",
        &img[coff(5)..coff(5) + 8] == b"nestmore"
        && fs.read_file("sub/nest.txt").unwrap() == b"nest");

    // fs_write has no directory check.
    let fs = mount(base_image());
    fs.fs_write(INode::new(4), 0, b"XXXX").unwrap();
    check("fs-write-directory-corrupts",
        fs.list_dir("sub").unwrap() == ["xxxx", "nest.txt"]);

    // Shared start cluster: first root entry wins the size update.
    let mut img = base_image();
    entry(&mut img, 2, 2, b"ALIAS   TXT", 0x20, 3, 5);
    let fs = mount(img);
    fs.fs_write(INode::new(3), 5, b"!").unwrap();
    let img = fs.image_snapshot();
    check("fs-write-shared-cluster", slot_size(&img, 2, 0) == 6
        && slot_size(&img, 2, 2) == 5);

    // Allocation past the end of the disk (FAT bigger than
    // the disk): FAT state flushed, data write fails, leak.
    let mut img = base_image();
    for c in 2..=61 { set_fat(&mut img, c, EOF); }
    let fs = mount(img);
    let r = fs.write_file("new.txt", b"0123456789");
    let img = fs.image_snapshot();
    check("alloc-beyond-disk-leaks", r == Err(FsError::IoError)
        && fat_val(&img, 62, 0) == EOF && fat_val(&img, 62, 1) == EOF
        && fs.free_cluster_count() == 65
        && fs.list_dir("/").unwrap() == ["hello.txt", "sub"]);

    // Full disk during allocation: rollback frees the partial
    // chain and restores the count.
    let mut img = base_image();
    for c in 2..128 { if c != 6 && c != 7 { set_fat(&mut img, c, EOF); } }
    let fs = mount(img);
    let r = fs.write_file("big.bin", &vec![b'X'; 2000]);
    let img = fs.image_snapshot();
    check("full-disk-rollback", r == Err(FsError::NoSpace)
        && fat_val(&img, 6, 0) == 0 && fat_val(&img, 7, 0) == 0
        && fs.free_cluster_count() == 2 && fsinfo(&img) == (2, 6)
        && fs.read_file("hello.txt").unwrap() == b"hello");

    // Cyclic chain free: the cycle entry is freed twice and
    // the free count (and FSInfo) is inflated.
    let mut img = base_image();
    set_fat(&mut img, 3, 6);
    set_fat(&mut img, 6, 3);
    let fs = mount(img);
    fs.delete_file("hello.txt").unwrap();
    let img = fs.image_snapshot();
    check("free-cycle-double-counts", fat_val(&img, 3, 0) == 0
        && fat_val(&img, 6, 0) == 0 && fs.free_cluster_count() == 124
        && fsinfo(&img).0 == 124);

    // A file entry pointing at the root cluster frees the root.
    let mut img = base_image();
    entry(&mut img, 2, 0, b"HELLO   TXT", 0x20, 2, 5);
    let fs = mount(img);
    fs.delete_file("hello.txt").unwrap();
    let img = fs.image_snapshot();
    check("delete-frees-root-cluster", fat_val(&img, 2, 0) == 0);

    // First FAT write rewrites reserved entries 0/1 with the
    // top nibble zeroed; both copies stay identical.
    let fs = mount(base_image());
    fs.write_file("new.txt", b"x").unwrap();
    let img = fs.image_snapshot();
    check("fat-reserved-nibble-rewritten",
        fat_val(&img, 0, 0) == 0x0FFFFFF8 && fat_val(&img, 1, 0) == 0x0FFFFFFF
        && img[1024..1536] == img[1536..2048]);

    // FSInfo on a now-full disk: next-free written as 2.
    let mut img = base_image();
    for c in 2..128 { if c != 6 { set_fat(&mut img, c, EOF); } }
    let fs = mount(img);
    fs.write_file("last.txt", b"x").unwrap();
    let img = fs.image_snapshot();
    check("fsinfo-full-next-is-2", fsinfo(&img) == (0, 2)
        && img[512 + 510] == 0x55 && img[512 + 511] == 0xAA);

    // Bad FSInfo signature: silently left alone.
    let mut img = base_image();
    wr32(&mut img, 512, 0xDEADBEEF);
    let fs = mount(img);
    fs.write_file("new.txt", b"x").unwrap();
    let img = fs.image_snapshot();
    check("fsinfo-bad-sig-ignored", fsinfo(&img) == (999, 999));

    // Directory chain extension when the root cluster is full.
    let mut img = base_image();
    fill_root_dummies(&mut img, 2, 16);
    let fs = mount(img);
    fs.write_file("new.txt", b"data").unwrap();
    let img = fs.image_snapshot();
    check("dir-slot-extension", fat_val(&img, 2, 0) == 7
        && slot(&img, 7, 0)[0..11] == *b"NEW     TXT"
        && fs.read_file("new.txt").unwrap() == b"data");

    // Extension failing (disk full) leaks the data chain.
    let mut img = base_image();
    fill_root_dummies(&mut img, 2, 16);
    for c in 2..128 { if c != 6 { set_fat(&mut img, c, EOF); } }
    let fs = mount(img);
    let r = fs.write_file("new.txt", b"data");
    let img = fs.image_snapshot();
    check("dir-extension-failure-leaks", r == Err(FsError::NoSpace)
        && fat_val(&img, 6, 0) == EOF
        && !fs.list_dir("/").unwrap().contains(&"new.txt".to_string()));

    // Alloc hint: a just-freed low cluster is not reused
    // until the hint wraps.
    let fs = mount(base_image());
    fs.write_file("a.txt", b"a").unwrap(); // cluster 6, hint 7
    fs.delete_file("a.txt").unwrap(); // frees 6
    fs.write_file("b.txt", b"b").unwrap(); // allocates 7, not 6
    let img = fs.image_snapshot();
    check("alloc-hint-skips-freed", fat_val(&img, 6, 0) == 0
        && slot_start(&img, 2, 2) == 7);

    // Path quirks through split_parent.
    let fs = mount(base_image());
    check("split-parent-quirks",
        fs.write_file("sub//a.txt", b"a").is_ok()
        && fs.write_file("/abs.txt", b"a").is_ok()
        && fs.write_file("/", b"a") == Err(FsError::InvalidArgument)
        && fs.write_file("hello.txt/b.txt", b"a") == Err(FsError::NotDirectory)
        && fs.delete_file("sub/") == Err(FsError::IsDirectory));

    // Remount persistence: snapshot is a valid image.
    let fs = mount(base_image());
    fs.write_file("big.bin", &data).unwrap();
    fs.create_dir("docs").unwrap();
    fs.write_file("docs/a.txt", b"a").unwrap();
    let fs2 = mount(fs.image_snapshot());
    check("remount-persistence", fs2.read_file("big.bin").unwrap() == data
        && fs2.read_file("docs/a.txt").unwrap() == b"a"
        && fs2.free_cluster_count() == fs.free_cluster_count());

    println!("{pass}/{} passed", pass);
}
