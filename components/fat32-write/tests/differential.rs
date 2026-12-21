// Differential vectors for src/lib.rt (round 34).
// Synthetic FAT32 image built below; expected values
// encode current LenaOS behaviour incl. round-34
// fixes (write-over-directory refused, INode
// truncation refused, alloc capped at disk, LFN
// checksum/alias/cross-cluster, cyclic chains
// bounded, rename case-cycle refused).
// Strip recipe (Jeff method, clauses multi-line):
// python3 dropping each ensures/requires brace block,
// the targets attr and Drop derives, src/lib.rt ->
// tests/lib.rs; then
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on tests/differential.rs \
//     -o /tmp/diff-fat32-write && timeout 60 /tmp/diff-fat32-write
// (Delete tests/lib.rs afterwards; it is generated.)
// Layout: 512-byte sectors/clusters, reserved 2 (boot,
// FSInfo), 2 FATs of 1 sector, data from sector 4, so
// cluster c is at byte (c+2)*512; 64 sectors total
// (data clusters 2..=61) but the FAT has 128 entries --
// mount caps the cached FAT at 62 entries (round 34).
// Root cluster 2 holds HELLO.TXT (cluster 3, "hello")
// and SUB (cluster 4, containing NEST.TXT cluster 5).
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
fn lfn_checksum(short: &[u8; 11]) -> u8 {
    let mut sum: u8 = 0;
    for &b in short { sum = ((sum & 1) << 7).wrapping_add(sum >> 1).wrapping_add(b); }
    sum
}
fn lfn_entry(img: &mut [u8], cluster: u32, s: usize, name: &str, short: &[u8; 11]) {
    // One LFN entry (order 0x41) holding up to 13 chars.
    let o = coff(cluster) + s * 32;
    let chars: Vec<u16> = name.encode_utf16().collect();
    img[o] = 0x41;
    img[o + 11] = 0x0F;
    img[o + 13] = lfn_checksum(short);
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

    // Mount: free count counts disk data clusters
    // (60 data clusters - 4 used = 56; the FAT's 128
    // entries are capped at 62, round 34).
    let fs = mount(base_image());
    check("mount-free-count-from-disk", fs.free_cluster_count() == 56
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
        && fs.free_cluster_count() == 55 && fsinfo(&img) == (55, 7));

    // Multi-cluster chain.
    let fs = mount(base_image());
    let data: Vec<u8> = (0..1200u32).map(|i| (i % 251) as u8).collect();
    fs.write_file("big.bin", &data).unwrap();
    let img = fs.image_snapshot();
    check("write-multi-cluster", fs.read_file("big.bin").unwrap() == data
        && fat_val(&img, 6, 0) == 7 && fat_val(&img, 7, 0) == 8
        && fat_val(&img, 8, 0) == EOF && fs.free_cluster_count() == 53);

    // Overwrite: new chain first, old freed after.
    let fs = mount(base_image());
    fs.write_file("hello.txt", b"0123456789").unwrap();
    let img = fs.image_snapshot();
    check("write-overwrite", fs.read_file("hello.txt").unwrap() == b"0123456789"
        && slot_start(&img, 2, 0) == 6 && slot_size(&img, 2, 0) == 10
        && fat_val(&img, 3, 0) == 0 && fs.free_cluster_count() == 56
        && fsinfo(&img) == (56, 3));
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
        && fs.free_cluster_count() == 56);
    fs.write_file("hello.txt", b"").unwrap();
    let img = fs.image_snapshot();
    check("write-empty-overwrite-frees", slot_start(&img, 2, 0) == 0
        && fat_val(&img, 3, 0) == 0 && fs.free_cluster_count() == 57);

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

    // Round 34: write_file over a directory refuses
    // (was: converted it to a file, freed its chain).
    let fs = mount(base_image());
    check("write-over-directory-refused",
        fs.write_file("sub", b"now a file") == Err(FsError::IsDirectory)
        && fs.read_file("sub/nest.txt").unwrap() == b"nest"
        && fat_val(&fs.image_snapshot(), 4, 0) == EOF
        && fs.free_cluster_count() == 56);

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
        && fat_val(&img, 3, 0) == 0 && fs.free_cluster_count() == 57
        && fs.list_dir("/").unwrap() == ["sub"]
        && fs.delete_file("hello.txt") == Err(FsError::NotFound)
        && fs.delete_file("sub") == Err(FsError::IsDirectory)
        && fs.fs_remove(INode::new(2), "sub") == Err(FsError::IsDirectory));

    // LFN assembly in THIS source is fixed (fat-read-path
    // pins the old ".htmlhello"); delete clears same-cluster
    // LFN entries.
    let mut img = base_image();
    lfn_entry(&mut img, 2, 2, "longfile.txt", b"LONGFI~1TXT");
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

    // Round 34: writing by the 8.3 alias finds the LFN
    // file (no duplicate) and clears the stale LFN.
    let mut img = base_image();
    lfn_entry(&mut img, 2, 2, "hello.html", b"HELLO   HTM");
    entry(&mut img, 2, 3, b"HELLO   HTM", 0x20, 6, 4);
    set_fat(&mut img, 6, EOF);
    img[coff(6)..coff(6) + 4].copy_from_slice(b"html");
    let fs = mount(img);
    fs.write_file("hello.htm", b"new!").unwrap();
    let img = fs.image_snapshot();
    check("write-lfn-alias-no-duplicate",
        fs.list_dir("/").unwrap() == ["hello.txt", "sub", "hello.htm"]
        && slot(&img, 2, 2)[0] == 0xE5 // LFN cleared
        && fs.read_file("hello.htm").unwrap() == b"new!");

    // Round 34: overwriting clears stale LFN entries.
    let mut img = base_image();
    lfn_entry(&mut img, 2, 2, "data.txt", b"DATA    TXT");
    entry(&mut img, 2, 3, b"DATA    TXT", 0x20, 6, 3);
    set_fat(&mut img, 6, EOF);
    let fs = mount(img);
    fs.write_file("data.txt", b"newdata").unwrap();
    let img = fs.image_snapshot();
    check("write-clears-stale-lfn", slot(&img, 2, 2)[0] == 0xE5
        && fs.read_file("data.txt").unwrap() == b"newdata");

    // Round 34: LFN at a cluster boundary is cleared on
    // deletion, not inherited by the next file.
    let mut img = base_image();
    fill_root_dummies(&mut img, 2, 15);
    lfn_entry(&mut img, 2, 15, "ghost.txt", b"GHOST   TXT");
    set_fat(&mut img, 2, 6);
    set_fat(&mut img, 6, EOF);
    entry(&mut img, 6, 0, b"GHOST   TXT", 0x20, 7, 5);
    set_fat(&mut img, 7, EOF);
    img[coff(7)..coff(7) + 5].copy_from_slice(b"ghost");
    let fs = mount(img);
    fs.delete_file("ghost.txt").unwrap();
    fs.write_file("newfile.txt", b"newdata").unwrap();
    check("lfn-across-cluster-cleared",
        fs.list_dir("/").unwrap().contains(&"newfile.txt".to_string())
        && !fs.list_dir("/").unwrap().contains(&"ghost.txt".to_string())
        && fs.read_file("newfile.txt").unwrap() == b"newdata");

    // Rename, same directory.
    let fs = mount(base_image());
    fs.rename_file("hello.txt", "bye.txt").unwrap();
    check("rename-same-dir", fs.read_file("bye.txt").unwrap() == b"hello"
        && fs.rename_file("bye.txt", "sub") == Err(FsError::AlreadyExists)
        && fs.rename_file("nope.txt", "x.txt") == Err(FsError::NotFound)
        && fs.rename_file("bye.txt", "BYE.TXT").is_ok());

    // Rename across directories; a moved directory's
    // ".." is updated (0 for a root parent, round 34).
    let fs = mount(base_image());
    fs.create_dir("sub/inner").unwrap();
    fs.rename_file("sub/inner", "inner").unwrap();
    fs.rename_file("hello.txt", "sub/moved.txt").unwrap();
    let img = fs.image_snapshot();
    let inner_cluster = slot_start(&img, 2, 2);
    check("rename-across-dirs-dotdot-updated",
        fs.read_file("sub/moved.txt").unwrap() == b"hello"
        && fs.list_dir("inner").unwrap().is_empty()
        && slot_start(&img, inner_cluster, 1) == 0); // ".." = 0 (root)

    // Round 34: subtree refusal is case-insensitive.
    let fs = mount(base_image());
    check("rename-subtree-case-insensitive",
        fs.rename_file("sub", "sub/inner") == Err(FsError::InvalidArgument)
        && fs.rename_file("sub", "SUB/inner") == Err(FsError::InvalidArgument)
        && fs.rename_file("hello.txt", "hello.txt/b.txt") == Err(FsError::InvalidArgument)
        && fs.read_file("sub/nest.txt").unwrap() == b"nest");

    // create_dir: "."/".." written, ".." is 0 under root.
    let fs = mount(base_image());
    fs.create_dir("docs").unwrap();
    let img = fs.image_snapshot();
    check("create-dir", slot_start(&img, 2, 2) == 6
        && slot(&img, 6, 0)[0..11] == *b".          "
        && slot_start(&img, 6, 0) == 6 && slot_start(&img, 6, 1) == 0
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
        && fs.free_cluster_count() == 53);

    // Drop/abort before finish: old file untouched, chain freed.
    let fs = mount(base_image());
    {
        let mut w = fs.create_stream_writer("hello.txt", 3).unwrap();
        w.write_chunk(b"xyz").unwrap();
    } // dropped
    let img = fs.image_snapshot();
    check("stream-drop-aborts", fs.read_file("hello.txt").unwrap() == b"hello"
        && fat_val(&img, 6, 0) == 0 && fs.free_cluster_count() == 56);
    {
        let mut w = fs.create_stream_writer("hello.txt", 3).unwrap();
        w.write_chunk(b"xyz").unwrap();
        w.abort();
    }
    check("stream-abort", fs.read_file("hello.txt").unwrap() == b"hello"
        && fs.free_cluster_count() == 56);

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
        && fs.free_cluster_count() == 55);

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
        && fs.free_cluster_count() == 56);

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

    // Round 34: fs_write sparse gap is zeroed.
    let mut img = base_image();
    for c in [7u32, 8] { for b in &mut img[coff(c)..coff(c) + 512] { *b = 0xAA; } }
    let fs = mount(img);
    let ino = fs.fs_create(INode::new(2), "sparse.bin", FileType::Regular).unwrap();
    fs.fs_write(ino, 600, b"END").unwrap();
    let got = fs.read_file("sparse.bin").unwrap();
    check("fs-write-sparse-zeroed", got.len() == 603
        && got[512..600].iter().all(|b| *b == 0)
        && &got[600..] == b"END");

    // Round 34: empty fs_write does not extend.
    let fs = mount(base_image());
    let ino = fs.fs_create(INode::new(2), "e.bin", FileType::Regular).unwrap();
    let n = fs.fs_write(ino, 1024, b"").unwrap();
    let img = fs.image_snapshot();
    check("fs-write-empty-no-extend", n == 0 && fat_val(&img, 7, 0) == 0
        && slot_size(&img, 2, 2) == 0);

    // fs_write size update scans the root only: a subdir file
    // grows data but not size.
    let fs = mount(base_image());
    fs.fs_write(INode::new(5), 4, b"more").unwrap();
    let img = fs.image_snapshot();
    check("fs-write-subdir-size-stale",
        &img[coff(5)..coff(5) + 8] == b"nestmore"
        && fs.read_file("sub/nest.txt").unwrap() == b"nest");

    // fs_write has no subdir check (trait carries no
    // type; only the root cluster is refused).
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

    // Round 34: allocation capped at the disk; a full
    // disk refuses NoSpace with nothing leaked.
    let mut img = base_image();
    for c in 2..=61 { set_fat(&mut img, c, EOF); }
    let fs = mount(img);
    let r = fs.write_file("new.txt", b"0123456789");
    let img = fs.image_snapshot();
    check("alloc-capped-at-disk", r == Err(FsError::NoSpace)
        && fat_val(&img, 62, 0) == 0 && fat_val(&img, 62, 1) == 0
        && fs.free_cluster_count() == 0
        && fs.list_dir("/").unwrap() == ["hello.txt", "sub"]);

    // Oversize write refused up front (NoSpace), nothing
    // allocated.
    let mut img = base_image();
    for c in 2..=61 { if c != 6 && c != 7 { set_fat(&mut img, c, EOF); } }
    let fs = mount(img);
    let r = fs.write_file("big.bin", &vec![b'X'; 2000]);
    let img = fs.image_snapshot();
    check("full-disk-rollback", r == Err(FsError::NoSpace)
        && fat_val(&img, 6, 0) == 0 && fat_val(&img, 7, 0) == 0
        && fs.free_cluster_count() == 2
        && fs.read_file("hello.txt").unwrap() == b"hello");

    // Round 34: cyclic chain free counts each once.
    let mut img = base_image();
    set_fat(&mut img, 3, 6);
    set_fat(&mut img, 6, 3);
    let fs = mount(img);
    fs.delete_file("hello.txt").unwrap();
    let img = fs.image_snapshot();
    check("free-cycle-counts-once", fat_val(&img, 3, 0) == 0
        && fat_val(&img, 6, 0) == 0 && fs.free_cluster_count() == 57
        && fsinfo(&img).0 == 57);

    // Round 34: deleting a root-pointing file keeps root.
    let mut img = base_image();
    entry(&mut img, 2, 0, b"HELLO   TXT", 0x20, 2, 5);
    let fs = mount(img);
    fs.delete_file("hello.txt").unwrap();
    let img = fs.image_snapshot();
    check("delete-keeps-root-cluster", fat_val(&img, 2, 0) == EOF
        && fs.list_dir("/").unwrap() == ["sub"]);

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
    for c in 2..=61 { if c != 6 { set_fat(&mut img, c, EOF); } }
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

    // Round 34: extension failure rolls back data chain.
    let mut img = base_image();
    fill_root_dummies(&mut img, 2, 16);
    for c in 2..=61 { if c != 6 { set_fat(&mut img, c, EOF); } }
    let fs = mount(img);
    let r = fs.write_file("new.txt", b"data");
    let img = fs.image_snapshot();
    check("dir-extension-failure-rollback", r == Err(FsError::NoSpace)
        && fat_val(&img, 6, 0) == 0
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

    // Round 34: huge INode refused in write/create/remove
    // (was: truncated to a low cluster / the root).
    let fs = mount(base_image());
    check("huge-inode-write-create-remove",
        fs.fs_write(INode::new((1 << 32) + 3), 0, b"XXXXX")
            == Err(FsError::InvalidArgument)
        && fs.fs_create(INode::new((1 << 32) + 2), "evil.txt", FileType::Regular)
            == Err(FsError::InvalidArgument)
        && fs.fs_remove(INode::new((1 << 32) + 2), "hello.txt")
            == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(u64::MAX), 0, b"x")
            == Err(FsError::InvalidArgument)
        && fs.read_file("hello.txt").unwrap() == b"hello"
        && fs.list_dir("/").unwrap() == ["hello.txt", "sub"]);

    // Round 34: fs_write guards (huge offset, size
    // overflow, root cluster, freed cluster).
    let fs = mount(base_image());
    check("fs-write-guards",
        fs.fs_write(INode::new(3), u64::MAX, b"x") == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(3), 1 << 32, b"x") == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(3), (1 << 32) - 1, b"xx")
            == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(2), 0, b"XXXX") == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(6), 0, b"XXXX") == Err(FsError::InvalidArgument)
        && fs.read_file("hello.txt").unwrap() == b"hello"
        && fs.free_cluster_count() == 56);

    // Round 34: trait parent validation + name cap.
    let fs = mount(base_image());
    check("trait-parent-validation",
        fs.fs_create(INode::new(0), "x.txt", FileType::Regular)
            == Err(FsError::InvalidArgument)
        && fs.fs_create(INode::new(1), "x.txt", FileType::Regular)
            == Err(FsError::InvalidArgument)
        && fs.fs_remove(INode::new(0), "hello.txt")
            == Err(FsError::InvalidArgument)
        && fs.fs_remove(INode::new(2), &"a".repeat(2000))
            == Err(FsError::InvalidArgument));

    // Round 34: LFN with wrong checksum does not attach.
    let mut img = base_image();
    lfn_entry(&mut img, 2, 2, "longfile.txt", b"LONGFI~1TXT");
    img[coff(2) + 2 * 32 + 13] ^= 0xFF;
    entry(&mut img, 2, 3, b"LONGFI~1TXT", 0x20, 6, 4);
    set_fat(&mut img, 6, EOF);
    let fs = mount(img);
    check("lfn-bad-checksum-ignored",
        fs.list_dir("/").unwrap() == ["hello.txt", "sub", "longfi~1.txt"]);

    // Round 34: old entry aliasing the new chain -- freeing
    // the old chain must not free the new file.
    let mut img = base_image();
    entry(&mut img, 2, 0, b"HELLO   TXT", 0x20, 6, 5);
    let fs = mount(img);
    fs.write_file("hello.txt", b"newdata").unwrap();
    check("old-chain-alias-new-chain",
        fs.read_file("hello.txt").unwrap() == b"newdata"
        && fat_val(&fs.image_snapshot(), 6, 0) == EOF);

    // Round 34: mount refuses total past image / root
    // past data area; stream over free space refused.
    let mut img = base_image();
    wr32(&mut img, 32, 128);
    check("mount-total-past-image-refused",
        Fat32Fs::new(img, 512, 64 * 1024 * 1024).is_err());
    let mut img = base_image();
    wr32(&mut img, 44, 100);
    check("mount-root-past-data-refused",
        Fat32Fs::new(img, 512, 64 * 1024 * 1024).is_err());
    let fs = mount(base_image());
    check("stream-over-free-refused",
        matches!(fs.create_stream_writer("big.bin", 60 * 512),
                 Err(FsError::NoSpace))
        && fat_val(&fs.image_snapshot(), 6, 0) == 0);

    // Round 34: cyclic directory chain slot search and
    // cyclic file chain huge-offset write terminate.
    let mut img = base_image();
    fill_root_dummies(&mut img, 2, 16);
    set_fat(&mut img, 2, 6);
    set_fat(&mut img, 6, 2);
    for i in 0..16 {
        let name = format!("DUMMY{:02} TXT", i);
        entry(&mut img, 6, i, name.as_bytes().try_into().unwrap(), 0x20, 0, 0);
    }
    let fs = mount(img);
    check("cyclic-dir-slot-terminates", fs.write_file("new.txt", b"x").is_err());
    let mut img = base_image();
    set_fat(&mut img, 3, 6);
    set_fat(&mut img, 6, 3);
    let fs = mount(img);
    check("fs-write-cyclic-huge-offset",
        fs.fs_write(INode::new(3), 1 << 40, b"x")
            == Err(FsError::InvalidArgument));

    // Round 34 prove iteration 2: an LFN entry with
    // order 0 after a complete sequence (checksum
    // matching, expected 0) underflowed order_num - 1.
    // Now dropped; the file lists under its 8.3 name.
    let mut img = base_image();
    lfn_entry(&mut img, 2, 2, "longfile.txt", b"LONGFI~1TXT");
    lfn_entry(&mut img, 2, 3, "longfile.txt", b"LONGFI~1TXT");
    img[coff(2) + 3 * 32] = 0x20; // order_num 0, not end-of-dir
    entry(&mut img, 2, 4, b"LONGFI~1TXT", 0x20, 6, 4);
    set_fat(&mut img, 6, EOF);
    let fs = mount(img);
    check("lfn-order-zero-dropped",
        fs.list_dir("/").unwrap() == ["hello.txt", "sub", "longfi~1.txt"]);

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
