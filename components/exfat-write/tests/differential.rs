// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// the synthetic image is hand-built below from the exFAT
// on-disk layout (Microsoft exFAT specification rev 1.00:
// boot sector geometry at 64..112, 32-byte directory entry
// sets file 0x85 + stream 0xC0 + name 0xC1, bitmap 0x81 /
// upcase 0x82 / label 0x83 system entries with FirstCluster
// at +20 and DataLength at +24). No mkfs.exfat/fsck.exfat
// exists on this machine (checked 20 Dec 2026), so instead
// of a Microsoft-formatted image the base image is built
// spec-shaped -- correct SetChecksum, NameHash over the
// up-cased name, AllocationPossible set, bitmap bits exact
// -- and an independent parser below (own FAT/bitmap/chain/
// entry-set/checksum/upcase-table code, sharing nothing
// with lib.rt) verifies what the write path leaves on disk,
// plus remount round-trips through the component itself.
// 26 Dec 2026: spec-validity pins inverted. Sets the
// component writes now carry AllocationPossible iff
// FirstCluster is allocated, a NameHash over the up-cased
// units, and directory lengths equal to the chain; mount
// reconciles the bitmap against live chains; shared-chain
// deletes keep the other set's data. NOT run against
// Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[(targets|total)' \
//     src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/#\[derive(Drop)\]//' -e 's/ + Drop + Unconditional//g' > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     -C overflow-checks=on tests/differential.rs \
//     -o /tmp/diff-exfat-write && timeout 60 /tmp/diff-exfat-write
// (Delete tests/lib.rs afterwards; it is generated.)
//
// Pinned by construction, not run: stream write_chunk
// counting `written` before a failing cluster write.
// (Delete now marks the set deleted before freeing and
// rename rolls back on delete failure, 26 Dec 2026; the
// image model cannot fail the second write while
// succeeding at the first, so those orderings are by
// construction.)
//
// Round 34 (21 Dec 2026): pins for the fixed bugs inverted
// (delete/overwrite-contig frees tail, rename-contig
// preserves flag, rename-subtree-case refused, alloc skips
// system clusters, short-FAT NoSpace clean, trait-write
// invalid/system inode refused, zero-parent refused clean,
// oversized-secondary refused, delete-root-pointer
// refused), alloc-cap/offset/inode boundaries and a
// seeded-random op sequence added (Jeff method:
// limit-1/limit/limit+1, seeded random, type extremes).
// Spec-validity pins were inverted 26 Dec 2026 (see
// above); boot sector untouched remains pinned.
//
// Layout: 512-byte sectors, 1 sector/cluster, FAT at sector
// 24 (8 sectors, 2 FATs; the second is 0xFF garbage, so a
// mirrored sector is visible), cluster heap at sector 40,
// 128 clusters (2..=129), volume 168 sectors, PercentInUse
// 50. Root chain 2 -> 16 -> 17. Root entry stream offsets:
// bitmap 0 (cluster 3, 16 bytes), upcase 32 (cluster 4),
// label 64, hello.txt 96 (cluster 5, 17 bytes), sub 192
// (dir, cluster 6, DataLength 512; nested.txt cluster 7
// inside), contig.bin 288 (clusters 8-9 contiguous/
// NoFatChain, 700 bytes, FAT[8] = EOF), chain.bin 384
// (10 -> 11, 700), empty.txt 480 (cluster 0), valid.bin 576
// (cluster 13, data 10 / valid 3), deleted ghost.txt 672
// (a reusable 3-entry run), a-very-long-file-name.txt 768
// (cluster 14), cafe-acute.txt 896 (cluster 15). Append area
// starts at root stream offset 992; root capacity 1536.
// Used clusters: 2,3,4,5,6,7,8,9,10,11,13,14,15,16,17,128,
// 129 (17 used, 111 free; first free is 12, then 18, 19...;
// alloc_hint starts at 2). FAT[128] -> 129 -> EOF keeps the
// top clusters allocated in both FAT and bitmap.
#[path = "lib.rs"]
mod lib;
use lib::*;

const HEAP: usize = 40;
fn coff(c: u32) -> usize { (HEAP + (c as usize - 2)) * 512 }
fn wr32(img: &mut [u8], off: usize, v: u32) { img[off..off + 4].copy_from_slice(&v.to_le_bytes()); }
fn wr64(img: &mut [u8], off: usize, v: u64) { img[off..off + 8].copy_from_slice(&v.to_le_bytes()); }
fn rd16(img: &[u8], off: usize) -> u16 { u16::from_le_bytes([img[off], img[off + 1]]) }
fn rd32(img: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([img[off], img[off + 1], img[off + 2], img[off + 3]])
}
fn rd64(img: &[u8], off: usize) -> u64 {
    let mut b = [0u8; 8]; b.copy_from_slice(&img[off..off + 8]); u64::from_le_bytes(b)
}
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

// --- independent spec helpers (share nothing with lib.rt) ---
fn rotr_add(c: u16, v: u16) -> u16 { (((c & 1) << 15) | (c >> 1)).wrapping_add(v) }
fn spec_set_checksum(set: &[u8]) -> u16 {
    set.iter().enumerate().filter(|(i, _)| *i != 2 && *i != 3)
        .fold(0u16, |c, (_, &b)| rotr_add(c, b as u16))
}
fn raw_name_hash(units: &[u16]) -> u16 { units.iter().fold(0u16, |h, &u| rotr_add(h, u)) }
fn upcase_table(img: &[u8]) -> Vec<u16> {
    // Find the 0x82 entry in the root stream, read its chain,
    // decompress (0xFFFF + count = identity run).
    let root = dir_stream(img, 2);
    let mut loc = None;
    let mut off = 0;
    while off + 32 <= root.len() && root[off] != 0 {
        if root[off] == 0x82 { loc = Some((rd32(&root, off + 20), rd64(&root, off + 24))); }
        off += 32;
    }
    let (first, len) = loc.unwrap();
    let bytes = read_chain(img, first, len as usize, false);
    let mut table = Vec::new();
    let mut i = 0;
    while i + 2 <= bytes.len() {
        let v = rd16(&bytes, i); i += 2;
        if v == 0xFFFF {
            let n = rd16(&bytes, i) as usize; i += 2;
            let start = table.len();
            for cp in start..start + n { table.push(cp as u16); }
        } else { table.push(v); }
    }
    table
}
fn spec_name_hash(img: &[u8], units: &[u16]) -> u16 {
    let table = upcase_table(img);
    units.iter().fold(0u16, |h, &u| rotr_add(h, table[u as usize]))
}
fn fat(img: &[u8], c: u32) -> u32 { rd32(img, 24 * 512 + c as usize * 4) }
fn fat2(img: &[u8], c: u32) -> u32 { rd32(img, 32 * 512 + c as usize * 4) }
fn bitmap_bit(img: &[u8], c: u32) -> bool {
    let byte = img[coff(3) + ((c - 2) as usize) / 8];
    byte & (1 << ((c - 2) % 8)) != 0
}
fn chain(img: &[u8], first: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut c = first;
    while (2..=129).contains(&c) && !out.contains(&c) {
        out.push(c);
        let n = fat(img, c);
        if !(2..=129).contains(&n) { break; }
        c = n;
    }
    out
}
fn read_chain(img: &[u8], first: u32, len: usize, no_fat_chain: bool) -> Vec<u8> {
    let mut out = Vec::new();
    if no_fat_chain {
        let mut c = first;
        while out.len() < len {
            out.extend_from_slice(&img[coff(c)..coff(c) + 512]);
            c += 1;
        }
    } else {
        for c in chain(img, first) {
            out.extend_from_slice(&img[coff(c)..coff(c) + 512]);
            if out.len() >= len { break; }
        }
    }
    out.truncate(len);
    out
}
fn dir_stream(img: &[u8], first: u32) -> Vec<u8> {
    chain(img, first).iter()
        .flat_map(|&c| img[coff(c)..coff(c) + 512].to_vec()).collect()
}

#[derive(Debug, Clone)]
struct Parsed {
    name: String, units: Vec<u16>, attrs: u16, flags: u8,
    first: u32, data: u64, valid: u64, off: usize, entries: usize,
    csum_stored: u16, csum_calc: u16, hash_stored: u16, timestamps: [u32; 3],
}
fn parse_dir(img: &[u8], first: u32) -> Vec<Parsed> {
    let stream = dir_stream(img, first);
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 32 <= stream.len() {
        let t = stream[i];
        if t == 0 { break; }
        if t == 0x85 {
            let entries = 1 + stream[i + 1] as usize;
            if i + entries * 32 > stream.len() { break; }
            let s = i + 32;
            let name_len = stream[s + 3] as usize;
            let mut units = Vec::new();
            for k in 2..entries {
                let e = i + k * 32;
                if stream[e] != 0xC1 { break; }
                for j in 0..15 {
                    if units.len() < name_len { units.push(rd16(&stream, e + 2 + j * 2)); }
                }
            }
            out.push(Parsed {
                name: String::from_utf16_lossy(&units), units,
                attrs: rd16(&stream, i + 4), flags: stream[s + 1],
                first: rd32(&stream, s + 20), data: rd64(&stream, s + 24),
                valid: rd64(&stream, s + 8), off: i, entries,
                csum_stored: rd16(&stream, i + 2),
                csum_calc: spec_set_checksum(&stream[i..i + entries * 32]),
                hash_stored: rd16(&stream, s + 4),
                timestamps: [rd32(&stream, i + 8), rd32(&stream, i + 12), rd32(&stream, i + 16)],
            });
            i += entries * 32;
            continue;
        }
        if t == 0x05 { i += (1 + stream[i + 1] as usize) * 32; continue; }
        i += 32;
    }
    out
}
fn find(img: &[u8], dir: u32, name: &str) -> Option<Parsed> {
    parse_dir(img, dir).into_iter().find(|p| p.name == name)
}
fn root_entry(img: &[u8], name: &str) -> Parsed { find(img, 2, name).unwrap() }

// --- base image (spec-shaped, as exfat-read's layout) ---
fn upcase_bytes() -> Vec<u8> {
    let mut table: Vec<u16> = (0..65536u32).map(|c| {
        if (0x61..=0x7A).contains(&c) { (c - 32) as u16 } else { c as u16 }
    }).collect();
    table[0] = 0;
    let mut words: Vec<u16> = Vec::new();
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
    e[20..24].copy_from_slice(&first.to_le_bytes());
    e[24..32].copy_from_slice(&len.to_le_bytes());
    e
}
fn file_set(name: &[u16], attrs: u16, flags: u8, first: u32, data_len: u64, valid_len: u64) -> Vec<u8> {
    let name_entries = name.len().div_ceil(15);
    let mut out = vec![0u8; (2 + name_entries) * 32];
    out[0] = 0x85;
    out[1] = (1 + name_entries) as u8;
    out[4..6].copy_from_slice(&attrs.to_le_bytes());
    out[8..12].copy_from_slice(&0xFFFFFFFFu32.to_le_bytes()); // timestamps garbage
    out[12..16].copy_from_slice(&0xFFFFFFFFu32.to_le_bytes());
    out[16..20].copy_from_slice(&0xFFFFFFFFu32.to_le_bytes());
    let s = 32;
    out[s] = 0xC0;
    out[s + 1] = flags;
    out[s + 3] = name.len() as u8;
    // Spec NameHash: over up-cased units (this table maps a-z only).
    let up: Vec<u16> = name.iter().map(|&u| if (0x61..=0x7A).contains(&u) { u - 32 } else { u }).collect();
    out[s + 4..s + 6].copy_from_slice(&raw_name_hash(&up).to_le_bytes());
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
    let c = spec_set_checksum(&out);
    out[2..4].copy_from_slice(&c.to_le_bytes());
    out
}
fn base_image() -> Vec<u8> {
    let mut img = vec![0u8; 168 * 512];
    img[0..3].copy_from_slice(&[0xEB, 0x76, 0x90]);
    img[3..11].copy_from_slice(b"EXFAT   ");
    wr64(&mut img, 72, 168);
    wr32(&mut img, 80, 24);
    wr32(&mut img, 84, 8);
    wr32(&mut img, 88, HEAP as u32);
    wr32(&mut img, 92, 128);
    wr32(&mut img, 96, 2);
    img[108] = 9;
    img[109] = 0;
    img[110] = 2;
    img[112] = 50; // PercentInUse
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
    let mut root = Vec::new();
    root.extend(sys_entry(0x81, 3, 16));
    let up = upcase_bytes();
    root.extend(sys_entry(0x82, 4, up.len() as u64));
    let mut label = vec![0u8; 32];
    label[0] = 0x83; label[1] = 4;
    for (k, u) in units("LENA").iter().enumerate() {
        label[2 + k * 2..4 + k * 2].copy_from_slice(&u.to_le_bytes());
    }
    root.extend(label);
    root.extend(file_set(&units("hello.txt"), 0x20, 1, 5, 17, 17));
    root.extend(file_set(&units("sub"), 0x10, 1, 6, 512, 512));
    root.extend(file_set(&units("contig.bin"), 0x20, 3, 8, 700, 700));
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
    // Bitmap: exact bits for the used clusters.
    let mut bitmap = [0u8; 16];
    for c in [2u32, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 16, 17, 128, 129] {
        bitmap[((c - 2) as usize) / 8] |= 1 << ((c - 2) % 8);
    }
    img[coff(3)..coff(3) + 16].copy_from_slice(&bitmap);
    img[coff(4)..coff(4) + up.len()].copy_from_slice(&up);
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
fn remount(fs: &ExFatFs) -> ExFatFs { mount(fs.image_snapshot()) }
const FIXED_TS: u32 = (46 << 25) | (12 << 21) | (11 << 16) | (22 << 11);

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        if !ok { println!("FAIL {name}"); } assert!(ok); pass += 1; println!("PASS {name}");
    };

    // Scaffolding sanity + base image is spec-shaped.
    let fs = mount(base_image());
    let img = fs.image_snapshot();
    let hello = root_entry(&img, "hello.txt");
    check("mount-scaffolding-spec-base", fs.volume_label == "LENA"
        && fs.free_cluster_count() == 111
        && fs.read_file("/hello.txt").unwrap() == b"hello exfat world"
        && fs.read_file("/contig.bin").unwrap().len() == 700
        && hello.flags == 1 && hello.csum_stored == hello.csum_calc
        && hello.hash_stored == spec_name_hash(&img, &hello.units)
        && hello.hash_stored != raw_name_hash(&hello.units));

    // New file: ghost run reused, cluster 12, checksum,
    // up-cased NameHash and AllocationPossible all spec.
    let fs = mount(base_image());
    fs.write_file("/new.txt", b"abc").unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "new.txt");
    check("write-new-file-spec-valid", e.off == 672 && e.first == 12
        && e.data == 3 && e.valid == 3 && e.attrs == 0x20 && e.flags == 1
        && e.timestamps == [FIXED_TS; 3]
        && e.csum_stored == e.csum_calc
        && e.hash_stored == spec_name_hash(&img, &e.units)
        && e.hash_stored != raw_name_hash(&e.units)
        && bitmap_bit(&img, 12) && fat(&img, 12) == 0xFFFFFFFF
        && fat2(&img, 12) == 0xFFFFFFFF
        && img[24 * 512..25 * 512] == img[32 * 512..33 * 512]
        && img[33 * 512..34 * 512].iter().all(|&b| b == 0xFF)
        && remount(&fs).read_file("/new.txt").unwrap() == b"abc"
        && read_chain(&img, e.first, 3, false) == b"abc");
    // All-uppercase name hashes correctly even raw.
    let fs = mount(base_image());
    fs.write_file("/ABC.TXT", b"x").unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "ABC.TXT");
    check("write-uppercase-hash-correct", e.hash_stored == spec_name_hash(&img, &e.units)
        && e.flags == 1 && e.csum_stored == e.csum_calc);

    // Multi-cluster chain 12 -> 18 -> 19, zero-padded tail.
    let fs = mount(base_image());
    let data: Vec<u8> = (0..1500u32).map(|i| (i % 251) as u8).collect();
    fs.write_file("/big.bin", &data).unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "big.bin");
    check("write-multicluster-chain", chain(&img, e.first) == [12, 18, 19]
        && read_chain(&img, e.first, 1500, false) == data
        && img[coff(19) + 476..coff(19) + 512].iter().all(|&b| b == 0)
        && remount(&fs).read_file("/big.bin").unwrap() == data
        && fs.free_cluster_count() == 108);

    // Empty / exact-cluster / one-over.
    let fs = mount(base_image());
    fs.write_file("/zero.txt", b"").unwrap();
    fs.write_file("/exact.bin", &vec![7u8; 512]).unwrap();
    fs.write_file("/over.bin", &vec![8u8; 513]).unwrap();
    let img = fs.image_snapshot();
    let (z, x, o) = (root_entry(&img, "zero.txt"), root_entry(&img, "exact.bin"),
                     root_entry(&img, "over.bin"));
    check("write-empty-exact-over", z.first == 0 && z.flags == 0 && z.data == 0
        && z.hash_stored == spec_name_hash(&img, &z.units)
        && x.flags == 1 && o.flags == 1
        && chain(&img, x.first).len() == 1 && chain(&img, o.first).len() == 2
        && remount(&fs).read_file("/zero.txt").unwrap().is_empty()
        && remount(&fs).read_file("/over.bin").unwrap().len() == 513);

    // Overwrite: in place, case as given, old cluster freed.
    let fs = mount(base_image());
    fs.write_file("/HELLO.TXT", b"hi").unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "HELLO.TXT");
    check("overwrite-in-place", e.off == 96 && e.first == 12 && e.data == 2
        && !bitmap_bit(&img, 5) && fat(&img, 5) == 0 && fat2(&img, 5) == 0
        && fs.read_file("/hello.txt").unwrap() == b"hi"
        && fs.list_dir("").unwrap().iter().filter(|n| n.eq_ignore_ascii_case("hello.txt")).count() == 1);
    // Overwrite resets attrs/timestamps.
    let mut img0 = base_image();
    write_root(&mut img0, 96, &file_set(&units("hello.txt"), 0x27, 1, 5, 17, 17));
    let fs = mount(img0);
    fs.write_file("/hello.txt", b"hi").unwrap();
    let e = root_entry(&fs.image_snapshot(), "hello.txt");
    check("overwrite-resets-attrs-timestamps", e.attrs == 0x20
        && e.timestamps == [FIXED_TS; 3]);

    // Write over a directory: refused, directory intact, the
    // chain allocated first is freed again.
    let fs = mount(base_image());
    check("write-over-directory-refused",
        fs.write_file("/sub", &vec![1u8; 600]) == Err(FsError::IsDirectory)
        && fs.free_cluster_count() == 111
        && fs.read_file("/sub/nested.txt").unwrap() == b"nest\n");
    // Full volume: overwrite and copy-onto-itself fail NoSpace
    // (new chain is allocated before the old is freed).
    let mut img0 = base_image();
    for b in &mut img0[coff(3)..coff(3) + 16] { *b = 0xFF; }
    let fs = mount(img0);
    check("full-volume-overwrite-nospace", fs.free_cluster_count() == 0
        && fs.write_file("/hello.txt", b"hi") == Err(FsError::NoSpace)
        && fs.copy_file("/hello.txt", "/hello.txt") == Err(FsError::NoSpace)
        && fs.create_dir("/d") == Err(FsError::NoSpace)
        && fs.read_file("/hello.txt").unwrap() == b"hello exfat world");
    // Set-length mismatch (extra vendor secondary) cannot be
    // overwritten.
    let mut img0 = base_image();
    let mut vendor = file_set(&units("vendor.txt"), 0x20, 1, 14, 4, 4);
    vendor[1] = 3; // SecondaryCount: stream + name + vendor
    let mut vent = vec![0u8; 32]; vent[0] = 0xA0;
    vendor.extend(vent);
    let c = spec_set_checksum(&vendor);
    vendor[2..4].copy_from_slice(&c.to_le_bytes());
    append_root(&mut img0, &vendor);
    let fs = mount(img0);
    check("overwrite-vendor-set-refused", fs.read_file("/vendor.txt").unwrap() == b"long"
        && fs.write_file("/vendor.txt", b"new!") == Err(FsError::InvalidArgument)
        && fs.free_cluster_count() == 111
        && fs.read_file("/vendor.txt").unwrap() == b"long");

    // Delete: types cleared, chain freed in both FATs + bitmap.
    let fs = mount(base_image());
    fs.delete_file("/chain.bin").unwrap();
    let img = fs.image_snapshot();
    let stream = dir_stream(&img, 2);
    check("delete-file", stream[384] == 0x05 && stream[416] == 0x40 && stream[448] == 0x41
        && !bitmap_bit(&img, 10) && !bitmap_bit(&img, 11)
        && fat(&img, 10) == 0 && fat(&img, 11) == 0 && fat2(&img, 10) == 0
        && fs.delete_file("/chain.bin") == Err(FsError::NotFound)
        && fs.delete_file("/sub") == Err(FsError::IsDirectory)
        && fs.delete_file("/empty.txt").is_ok()
        && !fs.list_dir("").unwrap().contains(&"chain.bin".to_string()));
    // Delete a NoFatChain file: whole tail freed (round 34;
    // was: only cluster 8 freed, 9 leaked).
    let fs = mount(base_image());
    fs.delete_file("/contig.bin").unwrap();
    let img = fs.image_snapshot();
    check("delete-contig-frees-tail", !bitmap_bit(&img, 8) && !bitmap_bit(&img, 9)
        && fat(&img, 8) == 0 && fat(&img, 9) == 0 && fs.free_cluster_count() == 113);
    // Overwrite a NoFatChain file: same.
    let fs = mount(base_image());
    fs.write_file("/contig.bin", b"new").unwrap();
    let img = fs.image_snapshot();
    check("overwrite-contig-frees-tail", root_entry(&img, "contig.bin").first == 12
        && !bitmap_bit(&img, 8) && !bitmap_bit(&img, 9));
    // Shared chain: deleting one set must not free the
    // other's data (26 Dec 2026); deleting the last
    // reference frees it.
    let mut img0 = base_image();
    append_root(&mut img0, &file_set(&units("alias.txt"), 0x20, 1, 5, 17, 17));
    let fs = mount(img0);
    fs.delete_file("/hello.txt").unwrap();
    let img = fs.image_snapshot();
    let kept = find(&img, 2, "alias.txt").unwrap().first == 5
        && bitmap_bit(&img, 5) && fat(&img, 5) == 0xFFFFFFFF
        && fs.read_file("/alias.txt").unwrap() == b"hello exfat world";
    fs.delete_file("/alias.txt").unwrap();
    let img = fs.image_snapshot();
    check("delete-shared-chain", kept
        && !bitmap_bit(&img, 5) && fat(&img, 5) == 0);

    // Cyclic chain delete terminates (cycle entry freed
    // twice, bitmap clear idempotent); an entry pointing at
    // the root cluster is refused (round 34).
    let mut img0 = base_image();
    fat_set(&mut img0, 11, 10);
    let fs = mount(img0);
    fs.delete_file("/chain.bin").unwrap();
    let img = fs.image_snapshot();
    check("delete-cyclic-chain", !bitmap_bit(&img, 10) && !bitmap_bit(&img, 11)
        && fat(&img, 10) == 0 && fat(&img, 11) == 0);
    let mut img0 = base_image();
    append_root(&mut img0, &file_set(&units("rootptr.bin"), 0x20, 1, 2, 512, 512));
    let fs = mount(img0);
    let r = fs.delete_file("/rootptr.bin");
    let img = fs.image_snapshot();
    check("delete-root-pointer-refused", r == Err(FsError::InvalidFilesystem)
        && bitmap_bit(&img, 2)
        && bitmap_bit(&img, 16) && bitmap_bit(&img, 17)
        && fat(&img, 2) == 16 && fat(&img, 16) == 17
        && fs.list_dir("").unwrap().contains(&"rootptr.bin".to_string())
        && fs.read_file("/hello.txt").unwrap() == b"hello exfat world");
    // Rename basic: new set in the ghost run, old set deleted,
    // chain/attrs/timestamps rebuilt, flags/hash spec.
    let fs = mount(base_image());
    fs.rename_file("/hello.txt", "/greeting.txt").unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "greeting.txt");
    let stream = dir_stream(&img, 2);
    check("rename-basic", e.off == 672 && e.first == 5 && e.data == 17
        && e.flags == 1 && e.hash_stored == spec_name_hash(&img, &e.units)
        && e.csum_stored == e.csum_calc && e.timestamps == [FIXED_TS; 3]
        && stream[96] == 0x05
        && remount(&fs).read_file("/greeting.txt").unwrap() == b"hello exfat world"
        && fs.read_file("/hello.txt") == Err(FsError::NotFound));
    // Rename a NoFatChain file preserves the flag (round
    // 34; was stripped, renamed file unreadable).
    let fs = mount(base_image());
    fs.rename_file("/contig.bin", "/moved.bin").unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "moved.bin");
    check("rename-contig-preserves-nofatchain", e.flags == 3 && e.first == 8 && e.data == 700
        && fs.read_file("/moved.bin").unwrap().len() == 700);
    // Rename preserves valid_len.
    let fs = mount(base_image());
    fs.rename_file("/valid.bin", "/v2.bin").unwrap();
    let e = root_entry(&fs.image_snapshot(), "v2.bin");
    check("rename-preserves-valid-len", e.data == 10 && e.valid == 3 && e.flags == 1
        && fs.read_file("/v2.bin").unwrap() == b"0123456789");
    // Case-only / self / existing / missing renames.
    let fs = mount(base_image());
    check("rename-refusals", fs.rename_file("/hello.txt", "/HELLO.TXT") == Err(FsError::AlreadyExists)
        && fs.rename_file("/hello.txt", "/hello.txt") == Err(FsError::AlreadyExists)
        && fs.rename_file("/hello.txt", "/chain.bin") == Err(FsError::AlreadyExists)
        && fs.rename_file("/nope.txt", "/x.txt") == Err(FsError::NotFound)
        && fs.rename_file("/hello.txt", "/chain.bin/x.txt") == Err(FsError::NotDirectory)
        && fs.rename_file("/sub", "/sub/inner") == Err(FsError::InvalidArgument));
    // Subtree refusal is case-insensitive (round 34; was
    // /sub -> /SUB/inner orphaning the subtree).
    let fs = mount(base_image());
    check("rename-subtree-case-refused",
        fs.rename_file("/sub", "/SUB/inner") == Err(FsError::InvalidArgument)
        && fs.rename_file("/sub", "/Sub/Inner") == Err(FsError::InvalidArgument)
        && fs.read_file("/sub/nested.txt").unwrap() == b"nest\n");
    // Move a directory across parents works.
    let fs = mount(base_image());
    fs.create_dir("/dest").unwrap();
    fs.rename_file("/sub", "/dest/sub").unwrap();
    check("rename-dir-across", fs.read_file("/dest/sub/nested.txt").unwrap() == b"nest\n"
        && fs.list_dir("/dest").unwrap() == ["sub"]);

    // create_dir: zeroed cluster, DataLength = one
    // cluster, AllocationPossible set, spec NameHash.
    let mut img0 = base_image();
    for b in &mut img0[coff(12)..coff(12) + 512] { *b = 0xFF; }
    let fs = mount(img0);
    fs.create_dir("/newdir").unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "newdir");
    check("create-dir", e.first == 12 && e.attrs == 0x10 && e.data == 512 && e.valid == 512
        && e.flags == 1 && e.hash_stored == spec_name_hash(&img, &e.units)
        && e.csum_stored == e.csum_calc
        && img[coff(12)..coff(12) + 512].iter().all(|&b| b == 0)
        && fs.list_dir("/newdir").unwrap().is_empty()
        && fs.create_dir("/newdir") == Err(FsError::AlreadyExists)
        && fs.create_dir("/hello.txt") == Err(FsError::AlreadyExists)
        && fs.delete_file("/newdir") == Err(FsError::IsDirectory));
    // Directory extension: 6 files in a fresh dir; the dir
    // entry's lengths track the chain (2 clusters).
    let fs = mount(base_image());
    fs.create_dir("/d").unwrap();
    for i in 1..=6 {
        fs.write_file(&format!("/d/f{i}.txt"), b"x").unwrap();
    }
    let img = fs.image_snapshot();
    let e = root_entry(&img, "d");
    check("dir-extension-datalength-synced", chain(&img, e.first) == [12, 24]
        && e.data == 1024 && e.valid == 1024 && e.flags == 1
        && e.csum_stored == e.csum_calc
        && fs.list_dir("/d").unwrap().len() == 6
        && remount(&fs).read_file("/d/f6.txt").unwrap() == b"x");
    // Deleted-run reuse, exact and partial with leftover.
    let fs = mount(base_image());
    fs.delete_file("/hello.txt").unwrap();
    fs.write_file("/zz.txt", b"z").unwrap();
    check("deleted-run-reuse-exact",
        root_entry(&fs.image_snapshot(), "zz.txt").off == 96);
    let fs = mount(base_image());
    fs.write_file("/g.txt", b"g").unwrap(); // consumes the ghost run
    fs.delete_file("/a-very-long-file-name.txt").unwrap();
    fs.write_file("/a.txt", b"a").unwrap();
    let img = fs.image_snapshot();
    let stream = dir_stream(&img, 2);
    fs.write_file("/b.txt", b"b").unwrap();
    check("deleted-run-reuse-partial", root_entry(&img, "a.txt").off == 768
        && stream[768 + 96] == 0x41
        && root_entry(&fs.image_snapshot(), "b.txt").off == 992
        && fs.list_dir("").unwrap().contains(&"a.txt".to_string()));
    // Long name appends at the end marker (ghost run too small).
    let fs = mount(base_image());
    let long = "x".repeat(40) + ".txt";
    fs.write_file(&format!("/{long}"), b"L").unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, &long);
    check("write-long-name-append", e.off == 992 && e.entries == 5
        && fs.read_file(&format!("/{}", long.to_uppercase())).unwrap() == b"L");

    // Path/name handling.
    let fs = mount(base_image());
    fs.write_file("/sub/deep.txt", b"d").unwrap();
    check("split-parent-quirks", fs.read_file("/sub/deep.txt").unwrap() == b"d"
        && fs.write_file("/hello.txt/x.txt", b"x") == Err(FsError::NotDirectory)
        && fs.write_file("/nope/x.txt", b"x") == Err(FsError::NotFound)
        && fs.write_file("/", b"x") == Err(FsError::InvalidArgument)
        && fs.write_file("/sub/", b"x") == Err(FsError::IsDirectory));
    let fs = mount(base_image());
    fs.write_file("trail/", b"t").unwrap();
    check("trailing-slash-creates-file", fs.read_file("/trail").unwrap() == b"t"
        && root_entry(&fs.image_snapshot(), "trail").attrs == 0x20);
    let fs = mount(base_image());
    let illegal = ["a:b.txt", "a*b.txt", "a?b.txt", "a\\b.txt", "a|b.txt",
                   "a<b.txt", "a>b.txt", "a\"b.txt", "a\u{1}b.txt", ".", ".."];
    let all_illegal = illegal.iter()
        .all(|n| fs.write_file(&format!("/sub/{n}"), b"x") == Err(FsError::InvalidArgument));
    check("validate-name-illegal", all_illegal && fs.free_cluster_count() == 111
        && fs.write_file(&format!("/{}", "y".repeat(256)), b"x") == Err(FsError::InvalidArgument));
    let fs = mount(base_image());
    let max_name = "y".repeat(255);
    fs.write_file(&format!("/{max_name}"), b"m").unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, &max_name);
    check("validate-name-255-ok", e.entries == 19 && e.off == 992
        && fs.read_file(&format!("/{max_name}")).unwrap() == b"m");
    let fs = mount(base_image());
    check("validate-name-odd-accepted", fs.write_file("/foo.", b"1").is_ok()
        && fs.write_file("/foo ", b"2").is_ok()
        && fs.write_file("/...", b"3").is_ok()
        && fs.write_file("/a\u{7f}b.txt", b"4").is_ok()
        && fs.list_dir("").unwrap().len() == 12);
    // Illegal existing name: path ops refuse, trait remove works.
    let mut img0 = base_image();
    append_root(&mut img0, &file_set(&units("a:b.txt"), 0x20, 1, 14, 4, 4));
    let fs = mount(img0);
    check("illegal-existing-name", fs.list_dir("").unwrap().contains(&"a:b.txt".to_string())
        && fs.delete_file("/a:b.txt") == Err(FsError::InvalidArgument)
        && fs.rename_file("/a:b.txt", "/c.txt") == Err(FsError::InvalidArgument)
        && fs.write_file("/a:b.txt", b"x") == Err(FsError::InvalidArgument)
        && fs.fs_remove(INode::new(2), "a:b.txt").is_ok()
        // Cluster 14 is shared with a-very-long-file-name.txt:
        // removing one reference must not free it.
        && bitmap_bit(&fs.image_snapshot(), 14)
        && fs.read_file("/a-very-long-file-name.txt").unwrap() == b"long");
    // Unicode name: lookup follows the volume's upcase table.
    let fs = mount(base_image());
    fs.write_file("/na\u{ef}ve.txt", b"n").unwrap();
    check("unicode-name-upcase-table",
        fs.read_file("/NA\u{ef}VE.TXT").unwrap() == b"n"
        && fs.read_file("/NA\u{cf}VE.TXT") == Err(FsError::NotFound));

    // copy_file, including onto itself (rewrites, new cluster)
    // and from a NoFatChain source (fresh chained copy).
    let fs = mount(base_image());
    fs.copy_file("/hello.txt", "/copy.txt").unwrap();
    let img = fs.image_snapshot();
    check("copy-file", root_entry(&img, "copy.txt").first == 12
        && fs.read_file("/copy.txt").unwrap() == b"hello exfat world"
        && fs.copy_file("/sub", "/x") == Err(FsError::IsDirectory)
        && fs.copy_file("/hello.txt", "/sub") == Err(FsError::IsDirectory)
        && fs.copy_file("/nope", "/x") == Err(FsError::NotFound));
    let fs = mount(base_image());
    fs.copy_file("/contig.bin", "/copy2.bin").unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "copy2.bin");
    check("copy-contig-source", chain(&img, e.first) == [12, 18] && e.flags == 1
        && fs.read_file("/copy2.bin").unwrap().len() == 700
        && bitmap_bit(&img, 8) && bitmap_bit(&img, 9));
    let fs = mount(base_image());
    fs.copy_file("/hello.txt", "/hello.txt").unwrap();
    let img = fs.image_snapshot();
    check("copy-onto-itself-rewrites", root_entry(&img, "hello.txt").first == 12
        && !bitmap_bit(&img, 5)
        && fs.read_file("/hello.txt").unwrap() == b"hello exfat world");

    // Stream writer: batched chain, chunk boundaries.
    let fs = mount(base_image());
    let data: Vec<u8> = (0..1500u32).map(|i| (i % 253) as u8).collect();
    let mut w = fs.create_stream_writer("/stream.bin", 1500).unwrap();
    w.write_chunk(&data[..600]).unwrap();
    w.write_chunk(&data[600..1200]).unwrap();
    w.write_chunk(&data[1200..]).unwrap();
    w.finish().unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "stream.bin");
    check("stream-writer-basic", chain(&img, e.first) == [12, 18, 19]
        && e.flags == 1 && e.hash_stored == spec_name_hash(&img, &e.units)
        && e.csum_stored == e.csum_calc
        && remount(&fs).read_file("/stream.bin").unwrap() == data);
    let fs = mount(base_image());
    let mut w = fs.create_stream_writer("/s.bin", 513).unwrap();
    w.write_chunk(&vec![9u8; 512]).unwrap();
    w.write_chunk(&[10]).unwrap();
    w.finish().unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "s.bin");
    check("stream-chunk-boundary", chain(&img, e.first).len() == 2
        && img[coff(chain(&img, e.first)[1]) + 1..coff(chain(&img, e.first)[1]) + 512]
            .iter().all(|&b| b == 0)
        && fs.read_file("/s.bin").unwrap().len() == 513);
    // Stream overwrite frees the old chain; over a directory
    // is refused before allocating.
    let fs = mount(base_image());
    let mut w = fs.create_stream_writer("/hello.txt", 2).unwrap();
    w.write_chunk(b"hi").unwrap();
    w.finish().unwrap();
    let img = fs.image_snapshot();
    check("stream-overwrite", root_entry(&img, "hello.txt").first == 12
        && !bitmap_bit(&img, 5) && fs.read_file("/hello.txt").unwrap() == b"hi"
        && matches!(fs.create_stream_writer("/sub", 10), Err(FsError::IsDirectory))
        && fs.free_cluster_count() == 111);
    // Over-size chunk refused without consuming; short finish
    // aborts; abort/drop free; zero-size stream.
    let fs = mount(base_image());
    let mut w = fs.create_stream_writer("/s.txt", 4).unwrap();
    let over = w.write_chunk(b"12345");
    w.write_chunk(b"1234").unwrap();
    w.finish().unwrap();
    check("stream-oversize-retry", over == Err(FsError::InvalidArgument)
        && fs.read_file("/s.txt").unwrap() == b"1234");
    let fs = mount(base_image());
    let mut w = fs.create_stream_writer("/hello.txt", 100).unwrap();
    w.write_chunk(b"short").unwrap();
    check("stream-short-finish-aborts", w.finish() == Err(FsError::InvalidArgument)
        && fs.free_cluster_count() == 111
        && fs.read_file("/hello.txt").unwrap() == b"hello exfat world");
    let fs = mount(base_image());
    let mut w = fs.create_stream_writer("/a.bin", 1000).unwrap();
    w.write_chunk(&vec![1u8; 600]).unwrap();
    w.abort();
    let w2 = fs.create_stream_writer("/b.bin", 1000).unwrap();
    drop(w2);
    let mut w3 = fs.create_stream_writer("/zero.bin", 0).unwrap();
    w3.write_chunk(b"").unwrap();
    w3.finish().unwrap();
    let img = fs.image_snapshot();
    check("stream-abort-drop-zero", fs.free_cluster_count() == 111
        && find(&img, 2, "a.bin").is_none() && find(&img, 2, "b.bin").is_none()
        && root_entry(&img, "zero.bin").first == 0
        && img[coff(12)..coff(12) + 512].iter().any(|&b| b == 1));
    // Directory created while the writer is open: finish
    // refuses and frees its chain.
    let fs = mount(base_image());
    let mut w = fs.create_stream_writer("/x", 10).unwrap();
    w.write_chunk(b"0123456789").unwrap();
    fs.create_dir("/x").unwrap();
    check("stream-finish-dir-meanwhile", w.finish() == Err(FsError::IsDirectory)
        && fs.free_cluster_count() == 110
        && fs.list_dir("/x").unwrap().is_empty());
    // NoSpace is refused upfront (round 34): the image,
    // second FAT garbage included, is byte-identical.
    let mut img0 = base_image();
    for b in &mut img0[coff(3)..coff(3) + 16] { *b = 0xFF; }
    img0[coff(3) + 2] &= !(1 << 0); // cluster 18 free
    img0[coff(3) + 2] &= !(1 << 1); // cluster 19 free
    let fs = mount(img0.clone());
    let before = fs.image_snapshot();
    let r = fs.write_file("/big.bin", &vec![1u8; 1500]);
    let after = fs.image_snapshot();
    check("write-nospace-rollback", r == Err(FsError::NoSpace)
        && fs.free_cluster_count() == 2
        && after == before);
    let fs = mount(img0);
    check("stream-nospace-rollback",
        matches!(fs.create_stream_writer("/big.bin", 1500), Err(FsError::NoSpace))
        && fs.free_cluster_count() == 2);

    // Alloc hint: a just-freed low cluster is not reused
    // until the search wraps.
    let fs = mount(base_image());
    fs.write_file("/one.txt", b"1").unwrap();
    fs.delete_file("/one.txt").unwrap();
    fs.write_file("/two.txt", b"2").unwrap();
    let img = fs.image_snapshot();
    check("alloc-hint-skips-freed", root_entry(&img, "two.txt").first == 18
        && !bitmap_bit(&img, 12));
    // Clear bitmap: mount reconciles it against every
    // live chain (26 Dec 2026), so alloc gets a genuinely
    // free cluster and no live file is overwritten.
    let mut img0 = base_image();
    for b in &mut img0[coff(3)..coff(3) + 16] { *b = 0; }
    let fs = mount(img0);
    let reconciled_free = fs.free_cluster_count();
    fs.write_file("/x.txt", b"destroy").unwrap();
    let img = fs.image_snapshot();
    // 113, not 111: clusters 128/129 were allocated in
    // bitmap/FAT but referenced by no entry, so they are
    // genuinely free once the bitmap is rebuilt from the
    // live tree.
    check("alloc-bitmap-reconciled", reconciled_free == 113
        && fs.free_cluster_count() == 112
        && fat(&img, 2) == 16
        && root_entry(&img, "x.txt").first == 12
        && fs.read_file("/x.txt").unwrap() == b"destroy"
        && fs.read_file("/hello.txt").unwrap() == b"hello exfat world"
        && fs.read_file("/contig.bin").unwrap().len() == 700);
    // NoFatChain tail bit clear: reconciliation marks the
    // whole contiguous span, not just the first cluster.
    let mut img0 = base_image();
    img0[coff(3) + ((9 - 2) / 8)] &= !(1 << ((9 - 2) % 8));
    let fs = mount(img0);
    check("bitmap-reconcile-contig-tail",
        bitmap_bit(&fs.image_snapshot(), 9)
        && fs.free_cluster_count() == 111);
    // Short FAT: allocating past the cached FAT is
    // NoSpace, cache and disk in agreement (round 34).
    let mut img0 = base_image();
    wr32(&mut img0, 84, 1); // fat_length 1 sector = 128 entries
    for b in &mut img0[coff(3)..coff(3) + 16] { *b = 0xFF; }
    img0[coff(3) + 15] = 0x7F; // only cluster 129 free
    let fs = mount(img0);
    let before_free = fs.free_cluster_count();
    let r = fs.write_file("/x.txt", b"x");
    let img = fs.image_snapshot();
    check("short-fat-alloc-nospace-clean", before_free == 1
        && r == Err(FsError::NoSpace)
        && fs.free_cluster_count() == 1
        && !bitmap_bit(&img, 129));

    // Trait create/write/remove.
    let fs = mount(base_image());
    let inode = fs.fs_create(INode::new(2), "trait.txt", FileType::Regular).unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "trait.txt");
    fs.fs_write(inode, 0, b"hello").unwrap();
    fs.fs_write(inode, 10, b"xy").unwrap();
    let img = fs.image_snapshot();
    let e2 = root_entry(&img, "trait.txt");
    check("trait-create-write", inode.as_u64() == 12 && e.first == 12
        && e.data == 0 && e.flags == 1
        && e2.data == 12 && e2.valid == 12 && e2.csum_stored == e2.csum_calc
        && e2.hash_stored == e.hash_stored
        && fs.read_file("/trait.txt").unwrap() == b"hello\0\0\0\0\0xy"
        && fs.fs_create(INode::new(2), "trait.txt", FileType::Regular) == Err(FsError::AlreadyExists));
    let fs = mount(base_image());
    let d = fs.fs_create(INode::new(2), "tdir", FileType::Directory).unwrap();
    let s = fs.fs_create(INode::new(2), "link", FileType::Symlink).unwrap();
    let img = fs.image_snapshot();
    check("trait-create-types", root_entry(&img, "tdir").attrs == 0x10
        && root_entry(&img, "link").attrs == 0x20
        && fs.fs_remove(INode::new(2), "tdir") == Err(FsError::IsDirectory)
        && fs.fs_remove(INode::new(2), "link").is_ok()
        && !bitmap_bit(&fs.image_snapshot(), s.as_u64() as u32)
        && d.as_u64() == 12
        && fs.fs_write_metadata(INode::new(5), &Metadata {
            file_type: FileType::Regular, size: 0,
            permissions: Permissions { owner_read: true, owner_write: true,
                owner_execute: true, group_read: true, group_write: true,
                group_execute: true, other_read: true, other_write: true,
                other_execute: true },
            created: 0, modified: 0, accessed: 0, uid: 0, gid: 0,
            nlink: 1, block_size: 512, blocks: 1,
        }) == Err(FsError::ReadOnly));
    // fs_write sparse extension: stale bytes become content,
    // ValidDataLength claimed over the gap; empty write at a
    // large offset still extends and grows the size.
    let mut img0 = base_image();
    for c in [12u32, 18, 19, 20, 21] {
        for b in &mut img0[coff(c)..coff(c) + 512] { *b = 0xEE; }
    }
    let fs = mount(img0);
    let inode = fs.fs_create(INode::new(2), "sparse.bin", FileType::Regular).unwrap();
    fs.fs_write(inode, 600, b"end").unwrap();
    let data = fs.read_file("/sparse.bin").unwrap();
    let n = fs.fs_write(inode, 2000, b"").unwrap();
    let img = fs.image_snapshot();
    let e = root_entry(&img, "sparse.bin");
    check("trait-write-sparse-stale", data.len() == 603
        && data[512..600].iter().all(|&b| b == 0xEE)
        && &data[600..603] == b"end"
        && n == 0 && e.data == 2000 && e.valid == 2000
        && chain(&img, e.first).len() == 4);
    // fs_write size update is root-only, first match wins.
    let fs = mount(base_image());
    fs.fs_write(INode::new(7), 5, b"more!").unwrap();
    let img = fs.image_snapshot();
    check("trait-write-subdir-size-stale",
        find(&img, 6, "nested.txt").unwrap().data == 5
        && &img[coff(7)..coff(7) + 10] == b"nest\nmore!"
        && fs.read_file("/sub/nested.txt").unwrap() == b"nest\n");
    let mut img0 = base_image();
    append_root(&mut img0, &file_set(&units("alias.txt"), 0x20, 1, 5, 17, 17));
    let fs = mount(img0);
    fs.fs_write(INode::new(5), 17, b"!").unwrap();
    let img = fs.image_snapshot();
    check("trait-write-first-root-match", root_entry(&img, "hello.txt").data == 18
        && root_entry(&img, "alias.txt").data == 17
        && root_entry(&img, "hello.txt").csum_stored
            == root_entry(&img, "hello.txt").csum_calc);
    // fs_write trusts the inode for directory clusters
    // (pinned), but invalid/system clusters are refused
    // (round 34).
    let fs = mount(base_image());
    fs.fs_write(INode::new(6), 0, b"XXXX").unwrap();
    check("trait-write-directory-cluster", fs.list_dir("/sub").unwrap().is_empty()
        && fs.read_file("/sub/nested.txt") == Err(FsError::NotFound));
    let fs = mount(base_image());
    let before = fs.image_snapshot();
    let r = fs.fs_write(INode::new(999), 512, b"hi");
    let img = fs.image_snapshot();
    check("trait-write-invalid-inode", r == Err(FsError::InvalidArgument)
        && fat(&img, 999) == 0 && img == before
        && fs.fs_write(INode::new(130), 0, b"x") == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(129), 0, b"Z").unwrap() == 1
        && fs.fs_write(INode::new(0), 0, b"x") == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(1), 0, b"x") == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(2), 0, b"x") == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(3), 0, b"x") == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(4), 0, b"x") == Err(FsError::InvalidArgument));
    // Zero/invalid parent refused clean (round 34; was
    // FAT[0] clobber + leaked clusters).
    let fs = mount(base_image());
    let before = fs.image_snapshot();
    let r = fs.fs_create(INode::new(0), "x.txt", FileType::Regular);
    let img = fs.image_snapshot();
    check("trait-create-zero-parent-refused", r == Err(FsError::InvalidArgument)
        && img == before && fat(&img, 0) == 0xFFFFFFF8
        && fs.fs_create(INode::new(999), "x.txt", FileType::Regular)
            == Err(FsError::InvalidArgument)
        && fs.fs_remove(INode::new(0), "hello.txt") == Err(FsError::InvalidArgument)
        && fs.image_snapshot() == before);
    // Same via a crafted zero-cluster directory entry.
    let mut img0 = base_image();
    append_root(&mut img0, &file_set(&units("zdir"), 0x10, 0, 0, 0, 0));
    let fs = mount(img0);
    let before = fs.image_snapshot();
    let r = fs.write_file("/zdir/x.txt", b"x");
    let img = fs.image_snapshot();
    check("write-into-zero-cluster-dir", r.is_err()
        && img == before && fat(&img, 0) == 0xFFFFFFF8);
    // Oversized SecondaryCount: writing a new file is
    // refused (round 34; was Ok but invisible).
    let mut img0 = base_image();
    let mut swallow = file_set(&units("swallow.txt"), 0x20, 1, 14, 4, 4);
    swallow[1] = 20;
    append_root(&mut img0, &swallow);
    let fs = mount(img0);
    let long = "z".repeat(40) + ".txt";
    let r = fs.write_file(&format!("/{long}"), b"z");
    check("oversized-secondary-write-refused", r == Err(FsError::InvalidFilesystem)
        && fs.read_file(&format!("/{long}")) == Err(FsError::NotFound)
        && fs.list_dir("").unwrap().contains(&"hello.txt".to_string())
        && fs.free_cluster_count() == 111);

    // Boot sector never written: PercentInUse and the whole
    // sector byte-identical after a pile of writes; reserved
    // FAT entries preserved in both copies.
    let base = base_image();
    let fs = mount(base.clone());
    fs.write_file("/a.txt", &vec![1u8; 2000]).unwrap();
    fs.create_dir("/d").unwrap();
    fs.delete_file("/chain.bin").unwrap();
    fs.rename_file("/hello.txt", "/h.txt").unwrap();
    let img = fs.image_snapshot();
    check("boot-sector-untouched", img[0..512] == base[0..512] && img[112] == 50
        && fat(&img, 0) == 0xFFFFFFF8 && fat(&img, 1) == 0xFFFFFFFF
        && fat2(&img, 0) == 0xFFFFFFF8 && fat2(&img, 1) == 0xFFFFFFFF);

    // Many-ops round trip: remount reads everything back;
    // every live set's SetChecksum verifies independently,
    // and every set this component wrote is spec-valid
    // (AllocationPossible set, up-cased NameHash).
    let fs = mount(base_image());
    fs.create_dir("/work").unwrap();
    fs.write_file("/work/one.txt", b"one").unwrap();
    fs.write_file("/work/two.bin", &vec![2u8; 1200]).unwrap();
    fs.rename_file("/work/one.txt", "/work/uno.txt").unwrap();
    fs.copy_file("/hello.txt", "/work/hello-copy.txt").unwrap();
    let mut w = fs.create_stream_writer("/work/stream.bin", 700).unwrap();
    w.write_chunk(&vec![3u8; 700]).unwrap();
    w.finish().unwrap();
    fs.delete_file("/chain.bin").unwrap();
    let img = fs.image_snapshot();
    let work = root_entry(&img, "work");
    let all: Vec<Parsed> = [parse_dir(&img, 2), parse_dir(&img, work.first)].concat();
    let fs2 = remount(&fs);
    check("many-ops-roundtrip", fs2.read_file("/work/uno.txt").unwrap() == b"one"
        && fs2.read_file("/work/two.bin").unwrap().len() == 1200
        && fs2.read_file("/work/hello-copy.txt").unwrap() == b"hello exfat world"
        && fs2.read_file("/work/stream.bin").unwrap().len() == 700
        && fs2.list_dir("").unwrap().iter().all(|n| n != "chain.bin")
        && all.iter().all(|p| p.csum_stored == p.csum_calc)
        && all.iter().filter(|p| ["work", "uno.txt", "two.bin",
            "hello-copy.txt", "stream.bin"].contains(&p.name.as_str()))
            .all(|p| p.flags == 1
                && p.hash_stored == spec_name_hash(&img, &p.units)
                && (p.name != "work" || p.data == 512)));

    // Round 34: huge INode must not alias a low cluster
    // in write/create/remove (u32 limit-1/limit/limit+1,
    // type extremes).
    let fs = mount(base_image());
    let before = fs.image_snapshot();
    check("huge-inode-write-create-remove",
        fs.fs_write(INode::new(4294967295), 0, b"x") == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(4294967296 + 5), 0, b"evil") == Err(FsError::InvalidArgument)
        && fs.fs_write(INode::new(u64::MAX), 0, b"x") == Err(FsError::InvalidArgument)
        && fs.fs_create(INode::new(4294967296 + 2), "evil.txt", FileType::Regular)
            == Err(FsError::InvalidArgument)
        && fs.fs_remove(INode::new(4294967296 + 2), "hello.txt")
            == Err(FsError::InvalidArgument)
        && fs.image_snapshot() == before
        && fs.read_file("/hello.txt").unwrap() == b"hello exfat world");

    // Round 34: bitmap/upcase aliasing system clusters
    // refuses mount (flush_bitmap would overwrite root).
    let mut img0 = base_image();
    write_root(&mut img0, 0, &sys_entry(0x81, 2, 16));
    let a = ExFatFs::new(img0, 512, 1 << 30).err();
    let mut img0 = base_image();
    write_root(&mut img0, 32, &sys_entry(0x82, 3, 100));
    let b = ExFatFs::new(img0, 512, 1 << 30).err();
    let mut img0 = base_image();
    write_root(&mut img0, 0, &sys_entry(0x81, 0, 16));
    let c = ExFatFs::new(img0, 512, 1 << 30).err();
    let mut img0 = base_image();
    write_root(&mut img0, 32, &sys_entry(0x82, 130, 100));
    let d = ExFatFs::new(img0, 512, 1 << 30).err();
    check("bitmap-upcase-alias-mount-refused",
        a == Some(FsError::InvalidFilesystem) && b == Some(FsError::InvalidFilesystem)
        && c == Some(FsError::InvalidFilesystem) && d == Some(FsError::InvalidFilesystem));

    // Round 34: fs_write span boundaries (volume 128
    // clusters, 111 free, hello chain 1): past-volume and
    // past-free refused with the image untouched, cyclic
    // chain refused at any offset including u64 extremes.
    let fs = mount(base_image());
    let before = fs.image_snapshot();
    check("fs-write-offset-boundaries",
        fs.fs_write(INode::new(5), 128 * 512, b"x") == Err(FsError::NoSpace)
        && fs.fs_write(INode::new(5), 112 * 512, b"x") == Err(FsError::NoSpace)
        && fs.fs_write(INode::new(5), u64::MAX - 10, b"0123456789abcdef")
            == Err(FsError::NoSpace)
        && fs.fs_write(INode::new(5), u64::MAX, b"") == Err(FsError::NoSpace)
        && fs.image_snapshot() == before
        && fs.fs_write(INode::new(5), 511, b"xy").unwrap() == 2
        && fs.read_file("/hello.txt").unwrap().len() == 513);
    let mut img0 = base_image();
    fat_set(&mut img0, 11, 10);
    let fs = mount(img0);
    let before = fs.image_snapshot();
    check("fs-write-cyclic-chain-refused",
        fs.fs_write(INode::new(10), u64::MAX - 512, b"x") == Err(FsError::NoSpace)
        && fs.fs_write(INode::new(10), 512 * 5, &vec![9u8; 600])
            == Err(FsError::InvalidFilesystem)
        && fs.image_snapshot() == before);

    // Round 34: stream size boundaries (free 111 clusters,
    // volume 128) and type extremes, image untouched on
    // upfront NoSpace.
    let fs = mount(base_image());
    let before = fs.image_snapshot();
    check("stream-size-boundaries",
        matches!(fs.create_stream_writer("/big.bin", u64::MAX / 2), Err(FsError::NoSpace))
        && matches!(fs.create_stream_writer("/big.bin", 128 * 512 + 1), Err(FsError::NoSpace))
        && matches!(fs.create_stream_writer("/big.bin", 112 * 512), Err(FsError::NoSpace))
        && fs.image_snapshot() == before);
    let mut w = fs.create_stream_writer("/full.bin", 111 * 512).unwrap();
    w.write_chunk(&vec![1u8; 111 * 512]).unwrap();
    w.abort();
    check("stream-free-exact-abort", fs.free_cluster_count() == 111
        && fs.write_file("/after.txt", b"ok").is_ok());

    // Round 34: path/name caps at the boundaries.
    let fs = mount(base_image());
    check("path-name-caps",
        fs.write_file(&format!("/{}", "y".repeat(254)), b"m").is_ok()
        && fs.write_file(&format!("/{}", "y".repeat(5000)), b"m")
            == Err(FsError::InvalidArgument)
        && fs.fs_remove(INode::new(2), &"y".repeat(5000))
            == Err(FsError::InvalidArgument)
        && fs.rename_file("/hello.txt", &format!("/{}", "y".repeat(5000)))
            == Err(FsError::InvalidArgument));

    // Legacy directory set (DataLength 0, flags 0, as
    // written before 26 Dec 2026): writing into it and
    // renaming it both repair the lengths/flags.
    let mut img0 = base_image();
    write_root(&mut img0, 192, &file_set(&units("sub"), 0x10, 0, 6, 0, 0));
    let fs = mount(img0);
    fs.write_file("/sub/new.txt", b"n").unwrap();
    let e = root_entry(&fs.image_snapshot(), "sub");
    let legacy_repaired = e.data == 512 && e.valid == 512 && e.flags == 1
        && e.csum_stored == e.csum_calc;
    let mut img0 = base_image();
    write_root(&mut img0, 192, &file_set(&units("sub"), 0x10, 0, 6, 0, 0));
    let fs = mount(img0);
    fs.rename_file("/sub", "/moved").unwrap();
    let e = root_entry(&fs.image_snapshot(), "moved");
    check("legacy-dir-length-repaired", legacy_repaired
        && e.data == 512 && e.valid == 512 && e.flags == 1
        && fs.read_file("/moved/nested.txt").unwrap() == b"nest\n");
    // Legacy file set with AllocationPossible clear:
    // trait write growth re-syncs the flag.
    let mut img0 = base_image();
    write_root(&mut img0, 96, &file_set(&units("hello.txt"), 0x20, 0, 5, 17, 17));
    let fs = mount(img0);
    fs.fs_write(INode::new(5), 17, b"!").unwrap();
    let e = root_entry(&fs.image_snapshot(), "hello.txt");
    check("legacy-allocationpossible-resynced",
        e.flags == 1 && e.data == 18 && e.csum_stored == e.csum_calc);
    // Overwrite one of two shared-chain sets: the other
    // keeps its data and cluster.
    let mut img0 = base_image();
    append_root(&mut img0, &file_set(&units("alias.txt"), 0x20, 1, 5, 17, 17));
    let fs = mount(img0);
    fs.write_file("/hello.txt", b"hi").unwrap();
    let img = fs.image_snapshot();
    check("overwrite-shared-chain", bitmap_bit(&img, 5)
        && fs.read_file("/alias.txt").unwrap() == b"hello exfat world"
        && fs.read_file("/hello.txt").unwrap() == b"hi");

    // Seeded-random op sequence against a model, boundary
    // sizes mixed in (Jeff method).
    let fs = mount(base_image());
    let mut model: std::collections::BTreeMap<String, Vec<u8>> = Default::default();
    let mut s = 0x2545F491u32;
    let mut rnd = move || { s = s.wrapping_mul(1664525).wrapping_add(1013904223); s >> 8 };
    let sizes = [0usize, 1, 511, 512, 513, 1024, 1500];
    let mut ok = true;
    for step in 0..120 {
        let name = format!("/r{}.bin", rnd() % 6);
        match rnd() % 3 {
            0 => {
                let n = sizes[(rnd() as usize) % sizes.len()];
                let data: Vec<u8> = (0..n).map(|i| ((i + step) % 251) as u8).collect();
                if fs.write_file(&name, &data).is_ok() { model.insert(name, data); }
            }
            1 => {
                if fs.delete_file(&name).is_ok() { model.remove(&name); }
            }
            _ => {
                let dst = format!("/r{}.bin", rnd() % 6);
                if dst != name && fs.rename_file(&name, &dst).is_ok() {
                    if let Some(v) = model.remove(&name) { model.insert(dst, v); }
                }
            }
        }
        for (n, v) in &model {
            ok &= fs.read_file(n).map_or(false, |got| &got == v);
        }
    }
    check("seeded-random-ops", ok
        && fs.read_file("/hello.txt").unwrap() == b"hello exfat world"
        && remount(&fs).list_dir("").unwrap().contains(&"hello.txt".to_string()));

    println!("ALL {pass} PASS");
}
