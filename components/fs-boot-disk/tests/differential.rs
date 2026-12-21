// Differential vectors for src/lib.rt. Round 33 local prep
// (21 Dec 2026), not yet proved on the VM.
// Sequential main: global mount slots + caller stack shared;
// sequence is policy -> superfloppy mount/CRUD -> GPT remount ->
// second-drive ext4 -> crafted GPT/remount geometry.
// Host fake filesystems start empty per mount.
//   { echo 'pub mod fs_boot_disk {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/ + Drop//g' -e 's/ where fn() -> T: Unconditional//g' -E -e 's/(self\.0|self\.files|self\.dirs|self\.sectors|MOUNTS|FAT32_FAIL|EXFAT_FAIL|EXT4_FAIL|DEVICES|NORMAL|GUARD_WRITE|GUARD_DELETE|CALLS|files|dirs)\.lock\(\)/\1.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-fs-boot-disk && timeout 60 /tmp/diff-fs-boot-disk
// Delete tests/lib.rs afterwards.
// Boundary method (Jeff): limit-1/limit/limit+1, ~3 seeded
// random in range, 2 above, 2 below, storage-type boundaries
// and halfway points (8.3 stem/ext, GPT entries/entry size,
// LBA u64, wrapper counts, streaming chunk size).
#[path = "lib.rs"]
mod lib;
pub use lib::fs_boot_disk;
use lib::fs_boot_disk::host;
use lib::fs_boot_disk::*;
use std::sync::Arc;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }

fn gpt_disk() -> Arc<host::storage::boot_disk::BootDisk> {
    let disk = host::storage::boot_disk::BootDisk::new("gptdisk", 1000);
    // Protective MBR.
    disk.poke(446 + 4, &[0xEE]);
    disk.poke(510, &[0x55, 0xAA]);
    // GPT header at LBA1.
    disk.poke(512, b"EFI PART");
    disk.poke(512 + 72, &2u64.to_le_bytes()); // entries LBA
    disk.poke(512 + 80, &2u32.to_le_bytes()); // num entries
    disk.poke(512 + 84, &128u32.to_le_bytes()); // entry size
    // Entry 0: ESP at LBA 10, 100 sectors.
    let esp_guid: [u8; 16] = [
        0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11,
        0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E, 0xC9, 0x3B,
    ];
    disk.poke(1024, &esp_guid);
    disk.poke(1024 + 32, &10u64.to_le_bytes());
    disk.poke(1024 + 40, &109u64.to_le_bytes());
    // Entry 1: data at LBA 200, 100 sectors, exFAT signature.
    disk.poke(1024 + 128, &[0xA2, 0xA0, 0xD0, 0xEB, 0xE5, 0xB9, 0x33, 0x44,
                             0x87, 0xC0, 0x68, 0xB6, 0xB7, 0x26, 0x99, 0xC7]);
    disk.poke(1024 + 128 + 32, &200u64.to_le_bytes());
    disk.poke(1024 + 128 + 40, &299u64.to_le_bytes());
    disk.poke(200 * 512 + 3, b"EXFAT   ");
    Arc::new(disk)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.0 = x; x
    }
}

/// GPT disk with caller-chosen geometry; entry 0 is an ESP
/// at 10..=109 when it fits the entry size.
fn gpt_custom(num_entries: u32, entry_size: u32, entries_lba: u64)
    -> Arc<host::storage::boot_disk::BootDisk> {
    let disk = host::storage::boot_disk::BootDisk::new("custom", 1000);
    disk.poke(446 + 4, &[0xEE]);
    disk.poke(510, &[0x55, 0xAA]);
    disk.poke(512, b"EFI PART");
    disk.poke(512 + 72, &entries_lba.to_le_bytes());
    disk.poke(512 + 80, &num_entries.to_le_bytes());
    disk.poke(512 + 84, &entry_size.to_le_bytes());
    let esp_guid: [u8; 16] = [
        0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11,
        0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E, 0xC9, 0x3B,
    ];
    disk.poke(1024, &esp_guid);
    disk.poke(1024 + 32, &10u64.to_le_bytes());
    disk.poke(1024 + 40, &109u64.to_le_bytes());
    Arc::new(disk)
}

fn main() {
    // ---- write policy (pure) ----
    check!("normalize basic", normalize_path("/home/../users.txt") == "/USERS.TXT");
    check!("normalize backslash/dot", normalize_path("\\a\\.\\b\\") == "/A/B");
    check!("normalize root", normalize_path("/") == "/" && normalize_path("") == "/");
    check!("normalize dotdot past root", normalize_path("/../../etc") == "/ETC");
    check!("system root files", is_system_path("/users.txt")
        && is_system_path("/KERNEL.ELF") && is_system_path("/otaKey.txt"));
    check!("system dirs", is_system_path("/efi/boot/bootx64.efi")
        && is_system_path("/system") && is_system_path("/apps/x"));
    check!("user docs allowed", !is_system_path("/home/jeff/notes.txt")
        && !is_system_path("/hello.html"));
    check!("root exe/model system", is_system_path("/anything.efi")
        && is_system_path("/model.gguf") && is_system_path("/disk.img"));
    check!("subdir exe allowed finding", !is_system_path("/home/tool.efi"));
    check!("data partition user", !is_system_path("/data/users.txt")
        && is_system_path("/data"));
    check!("linux system dirs", is_system_path("/linux/etc/passwd")
        && is_system_path("/linux") && !is_system_path("/linux/home/jeff/x"));
    // Round 33: linux root-level files and opt/srv are system.
    check!("linux root file system", is_system_path("/linux/passwd")
        && is_system_path("/linux/vmlinuz")
        && is_system_path("/linux/opt/x")
        && is_system_path("/linux/srv/x")
        && is_system_path("/linux/lost+found/x"));
    // Round 33: FAT 8.3 truncation aliases name the protected
    // entry (stem limit 8, ext limit 3; boundaries either side).
    check!("alias ext boundary", is_system_path("/users.txtx")
        && is_system_path("/users.txt ")
        && !is_system_path("/users.tx"));
    check!("alias stem boundary", is_system_path("/settingsx.cfg")
        && is_system_path("/storekeyx.txt")
        && !is_system_path("/settingx.cfg"));
    check!("alias kernel/vault/knowledge",
        is_system_path("/kernel.elfx")
        && is_system_path("/vault.imgx")
        && is_system_path("/knowledgx/evil.txt")
        && is_system_path("/knowledg.lkbx"));
    check!("alias near names allowed", !is_system_path("/users2.txt")
        && !is_system_path("/home/settingsx.cfg"));
    check!("policy system all", write_allowed_for(WriteCaller::System, "/users.txt"));
    check!("policy user", write_allowed_for(WriteCaller::User, "/home/x.txt")
        && !write_allowed_for(WriteCaller::User, "/users.txt"));
    check!("policy app only storage", write_allowed_for(WriteCaller::App, "/webstor.txt")
        && write_allowed_for(WriteCaller::App, "/cookies.txt")
        && !write_allowed_for(WriteCaller::App, "/home/x.txt")
        && !write_allowed_for(WriteCaller::App, "/users.txt"));
    check!("policy app normalized", write_allowed_for(WriteCaller::App, "/x/../webstor.txt"));
    // Seeded random: alias suffixes always system, /home names
    // never system, normalize always rooted without .. left.
    let mut rng = Rng(0x33BD_2026);
    let mut rand_ok = true;
    for _ in 0..64 {
        let extra = 1 + (rng.next() % 5) as usize;
        let suffix: String = (0..extra)
            .map(|_| (b'a' + (rng.next() % 26) as u8) as char).collect();
        if !is_system_path(&format!("/users.txt{}", suffix)) { rand_ok = false; }
        let name: String = (0..6)
            .map(|_| (b'a' + (rng.next() % 26) as u8) as char).collect();
        if is_system_path(&format!("/home/{}.txt", name)) { rand_ok = false; }
        let n = normalize_path(&format!("/a/{}/../b", name));
        if !n.starts_with('/') || n.contains("..") { rand_ok = false; }
    }
    check!("seeded policy random", rand_ok);

    // Caller context.
    host::users::set_normal_user(false);
    check!("default caller system finding", effective_caller() == WriteCaller::System);
    host::users::set_normal_user(true);
    check!("normal user caller", effective_caller() == WriteCaller::User);
    {
        let _g = as_caller(WriteCaller::App);
        check!("override app", effective_caller() == WriteCaller::App);
        {
            let _g2 = as_caller(WriteCaller::System);
            check!("nested override", effective_caller() == WriteCaller::System);
        }
        check!("guard restores", effective_caller() == WriteCaller::App);
    }
    check!("guard restores session", effective_caller() == WriteCaller::User);
    // Round 33: out-of-order guard drops cannot leak.
    let g1 = as_caller(WriteCaller::App);
    let g2 = as_caller(WriteCaller::System);
    drop(g1);
    check!("out-of-order drop keeps inner",
        effective_caller() == WriteCaller::System);
    drop(g2);
    check!("out-of-order drop no leak",
        effective_caller() == WriteCaller::User);
    host::users::set_normal_user(false);

    // ---- unmounted behaviour ----
    host::storage::boot_disk::set_devices(Vec::new());
    host::fs::reset_mounts();
    host::platform::permissions::reset();
    check!("no disk mount fails", !mount_boot_disk());
    check!("read unmounted none", read_file("/hello.html").is_none());
    check!("write unmounted false", !write_file("/hello.html", b"hi"));
    check!("list unmounted none", list_dir("/").is_none());
    check!("not mounted flags", !data_mounted() && !linux_mounted()
        && root_volume_start().is_none());
    let report = drives_report();
    check!("drives report unmounted", report.len() == 2
        && report[0].contains("not mounted") && report[1].contains("no ext4"));

    // ---- superfloppy mount + CRUD ----
    let disk = Arc::new(host::storage::boot_disk::BootDisk::new("superfloppy", 1000));
    host::storage::boot_disk::set_devices(vec![disk]);
    check!("superfloppy mounts", mount_boot_disk());
    check!("root volume start 0", root_volume_start() == Some(0));
    check!("vfs mount recorded", host::fs::mounts()
        == vec![("/".to_string(), "FAT32".to_string())]);
    check!("write file", write_file("/HELLO.TXT", b"hello world"));
    check!("read file", read_file("/HELLO.TXT") == Some(b"hello world".to_vec()));
    check!("read missing none", read_file("/NOPE.TXT").is_none());
    check!("is_file/is_dir", is_file("/HELLO.TXT") && !is_dir("/HELLO.TXT")
        && is_dir("/") && !is_file("/"));
    check!("list root", list_dir("/") == Some(vec!["HELLO.TXT".to_string()]));
    check!("create dir", create_dir("/DOCS").is_ok());
    check!("write in dir", write_file("/DOCS/NOTE.TXT", b"note"));
    check!("list dir", list_dir("/DOCS") == Some(vec!["NOTE.TXT".to_string()]));
    check!("copy file", copy_file("/HELLO.TXT", "/COPY.TXT").is_ok()
        && read_file("/COPY.TXT") == Some(b"hello world".to_vec()));
    check!("rename file", rename_file("/COPY.TXT", "/MOVED.TXT").is_ok()
        && read_file("/COPY.TXT").is_none()
        && read_file("/MOVED.TXT") == Some(b"hello world".to_vec()));
    check!("delete file", delete_file("/MOVED.TXT") && read_file("/MOVED.TXT").is_none());
    check!("delete missing false", !delete_file("/MOVED.TXT"));

    // Streaming reader/writer + copy.
    let mut reader = open_reader("/HELLO.TXT").unwrap();
    check!("stream size", reader.size() == 11);
    let mut buf = [0u8; 5];
    check!("stream read", reader.read(&mut buf) == Ok(5) && &buf == b"hello");
    reader.seek(6);
    let mut buf2 = [0u8; 5];
    check!("stream seek+read_exact", reader.read_exact(&mut buf2).is_ok()
        && &buf2 == b"world");
    let paged = open_paged("/HELLO.TXT").unwrap();
    check!("paged size", paged.size() == 11);
    let mut writer = create_writer("/STREAM.TXT", 6).unwrap();
    check!("stream write", writer.write_chunk(b"abc").is_ok()
        && writer.write_chunk(b"def").is_ok() && writer.finish().is_ok());
    check!("stream written", read_file("/STREAM.TXT") == Some(b"abcdef".to_vec()));
    check!("streaming copy", copy_file_streaming("/HELLO.TXT", "/STREAM2.TXT")
        == Some(11) && read_file("/STREAM2.TXT") == Some(b"hello world".to_vec()));
    // Chunk-size boundaries + seeded random sizes.
    let mut stream_ok = true;
    let mut sizes = vec![0usize, 1, 65535, 65536, 65537, 131072];
    for _ in 0..3 { sizes.push((rng.next() % 200000) as usize); }
    for size in sizes {
        let data: Vec<u8> = (0..size).map(|i| (i % 251) as u8).collect();
        if !write_file("/BIG.BIN", &data)
            || copy_file_streaming("/BIG.BIN", "/BIG2.BIN")
                != Some(size as u64)
            || read_file("/BIG2.BIN") != Some(data)
        { stream_ok = false; }
    }
    check!("streaming size boundaries+random", stream_ok);
    check!("same-path rename/copy ok",
        rename_file("/HELLO.TXT", "/hello.txt").is_ok()
        && copy_file("/HELLO.TXT", "/HELLO.TXT").is_ok()
        && read_file("/HELLO.TXT") == Some(b"hello world".to_vec()));
    check!("same-path missing rename err",
        rename_file("/NOPE.TXT", "/NOPE.TXT").is_err());

    // Policy enforcement at the choke point.
    host::users::set_normal_user(true);
    check!("user blocked system write", !write_file("/users.txt", b"x"));
    check!("user allowed doc write", write_file("/home-note.txt", b"x"));
    // Reads are unrestricted by the write policy (finding).
    check!("user reads system path finding", read_file("/HELLO.TXT").is_some());
    {
        let _g = as_caller(WriteCaller::App);
        check!("app blocked doc write", !write_file("/home-note.txt", b"y"));
        check!("app allowed webstor", write_file("/WEBSTOR.TXT", b"{}"));
    }
    host::users::set_normal_user(false);
    host::platform::permissions::set_guard_write(false);
    check!("guard_write denial", !write_file("/HELLO.TXT", b"z"));
    host::platform::permissions::set_guard_write(true);
    host::platform::permissions::set_guard_delete(false);
    check!("guard_delete denial", !delete_file("/HELLO.TXT"));
    host::platform::permissions::reset();

    // /data with no data partition routes to root (preserved
    // pre-Stage-77 behaviour): writes land in the root fs.
    check!("data path falls to root", write_file("/data/FILE.TXT", b"rooted")
        && read_file("/data/FILE.TXT") == Some(b"rooted".to_vec()));

    // OffsetDiskWrapper bounds.
    let raw = Arc::new(host::storage::boot_disk::BootDisk::new("raw", 100));
    let wrapper = OffsetDiskWrapper { disk: raw.clone(), start_lba: 10, sector_count: 5 };
    use host::storage::BlockDevice;
    check!("wrapper count/name/size", wrapper.block_count() == 5
        && wrapper.name() == "raw" && wrapper.block_size() == 512);
    check!("wrapper inherent count = trait count = sector_count",
        wrapper.partition_block_count() == 5
        && wrapper.partition_block_count() == wrapper.block_count());
    let mut sector = [0u8; 512];
    check!("wrapper read in bounds", wrapper.read_blocks(4, 1, &mut sector).is_ok());
    check!("wrapper read out of bounds",
        wrapper.read_blocks(5, 1, &mut sector).err()
            == Some(host::storage::StorageError::InvalidArgument));
    check!("wrapper write overflow",
        wrapper.write_blocks(4, 2, &sector).err()
            == Some(host::storage::StorageError::InvalidArgument));
    check!("wrapper flush", wrapper.flush().is_ok());
    // Round 33: disk-size bound, buffer length, u64 extremes.
    let w2 = OffsetDiskWrapper { disk: raw.clone(), start_lba: 90, sector_count: 1000 };
    check!("wrapper past disk via count",
        w2.read_blocks(20, 1, &mut sector).is_err()
        && w2.read_blocks(9, 1, &mut sector).is_ok());
    check!("wrapper short buf",
        wrapper.read_blocks(0, 2, &mut sector).is_err()
        && wrapper.write_blocks(0, 2, &sector).is_err());
    check!("wrapper zero count",
        wrapper.read_blocks(5, 0, &mut []).is_ok());
    let mut huge_ok = true;
    for start_lba in [u64::MAX, u64::MAX - 1, u64::MAX / 2, 1u64 << 63] {
        let w = OffsetDiskWrapper {
            disk: raw.clone(), start_lba, sector_count: 10 };
        if w.read_blocks(1, 1, &mut sector).is_ok()
            || w.write_blocks(1, 1, &sector).is_ok()
        { huge_ok = false; }
    }
    check!("wrapper huge start_lba refused", huge_ok);
    check!("wrapper count usize max refused",
        wrapper.read_blocks(0, usize::MAX, &mut sector).is_err());
    // Seeded random wrapper probes vs exact expected bounds.
    let mut wrap_ok = true;
    for _ in 0..128 {
        let start_lba = rng.next() % 200;
        let sector_count = rng.next() % 200;
        let start = rng.next() % 200;
        let count = (rng.next() % 4) as usize;
        let w = OffsetDiskWrapper {
            disk: raw.clone(), start_lba, sector_count };
        let mut buf = vec![0u8; count * 512];
        let ok = w.read_blocks(start, count, &mut buf).is_ok();
        let expect = start + count as u64 <= sector_count
            && start_lba + start + count as u64 <= 100;
        if ok != expect { wrap_ok = false; }
    }
    check!("seeded wrapper random", wrap_ok);

    // ---- GPT remount: ESP root + exFAT /data ----
    host::storage::boot_disk::set_devices(vec![gpt_disk()]);
    host::fs::reset_mounts();
    check!("gpt mounts", mount_boot_disk());
    check!("data mounted", data_mounted());
    check!("vfs mounts gpt", host::fs::mounts() == vec![
        ("/".to_string(), "FAT32".to_string()),
        ("/data".to_string(), "exFAT".to_string()),
    ]);
    // Round 33: records replace on remount; root start is the
    // current ESP, not the earlier superfloppy entry.
    check!("root volume start current after remount",
        root_volume_start() == Some(10));
    check!("write root esp", write_file("/KERNEL.ELF", b"elf"));
    check!("write data", write_file("/data/PHOTO.JPG", b"jpg"));
    check!("read data routed", read_file("/data/PHOTO.JPG") == Some(b"jpg".to_vec()));
    check!("data not in root", read_file("/PHOTO.JPG").is_none());
    check!("list root shows data mount", list_dir("/")
        .map(|n| n.contains(&"data".to_string())) == Some(true));
    check!("is_dir data", is_dir("/data"));
    check!("cross-mount copy", copy_file("/KERNEL.ELF", "/data/KERNEL.ELF").is_ok()
        && read_file("/data/KERNEL.ELF") == Some(b"elf".to_vec()));
    check!("cross-mount rename", rename_file("/data/PHOTO.JPG", "/PHOTO.JPG").is_ok()
        && read_file("/PHOTO.JPG") == Some(b"jpg".to_vec())
        && read_file("/data/PHOTO.JPG").is_none());
    check!("cross-mount dir rename refused",
        create_dir("/data/DIR1").is_ok()
        && rename_file("/data/DIR1", "/DIR1").err()
            == Some(host::fs::FsError::InvalidArgument));
    // Case-sensitive routing vs case-insensitive policy (finding):
    // /DATA/... is policy-allowed as data but routes to root fs.
    host::users::set_normal_user(true);
    check!("uppercase data routes root finding",
        write_file("/DATA/USERS.TXT", b"sneaky"));
    host::users::set_normal_user(false);
    check!("uppercase data landed root", read_file("/DATA/USERS.TXT")
        == Some(b"sneaky".to_vec()));
    let report = drives_report();
    check!("drives report data", report.iter().any(|l| l.starts_with("/data")));

    // ---- second-drive ext4 ----
    // Round 33: MBR partition extending beyond the disk is
    // refused even with ext magic at its start.
    let mbr_linux = host::storage::boot_disk::BootDisk::new("mbrlinux", 8192);
    mbr_linux.poke(510, &[0x55, 0xAA]);
    mbr_linux.poke(446 + 4, &[0x83]);
    mbr_linux.poke(446 + 8, &100u32.to_le_bytes());
    mbr_linux.poke(446 + 12, &1_000_000u32.to_le_bytes());
    mbr_linux.poke(102 * 512 + 56, &[0x53, 0xEF]);
    host::storage::boot_disk::set_devices(
        vec![gpt_disk(), Arc::new(mbr_linux)]);
    check!("mbr beyond-disk ext4 refused",
        !mount_second_drive() && !linux_mounted());
    let linux = host::storage::boot_disk::BootDisk::new("linuxdisk", 8192);
    linux.poke(2 * 512 + 56, &[0x53, 0xEF]); // ext magic
    host::storage::boot_disk::set_devices(vec![gpt_disk(), Arc::new(linux)]);
    check!("second drive mounts", mount_second_drive());
    check!("linux mounted", linux_mounted());
    check!("second drive idempotent", mount_second_drive());
    check!("write linux home", write_file("/linux/home/jeff/x.txt", b"x"));
    check!("read linux routed",
        read_file("/linux/home/jeff/x.txt") == Some(b"x".to_vec()));
    host::users::set_normal_user(true);
    check!("user blocked linux etc", !write_file("/linux/etc/passwd", b"x"));
    host::users::set_normal_user(false);
    let report = drives_report();
    check!("drives report linux", report.iter()
        .any(|l| l.starts_with("/linux") && l.contains("ext4")));
    sync_linux();
    check!("list root shows linux mount", list_dir("/")
        .map(|n| n.contains(&"linux".to_string())) == Some(true));

    // ---- crafted GPT / geometry boundaries / remount ----
    // first=0, last=u64::MAX: refused, superfloppy fallback,
    // stale /data cleared.
    let crafted = host::storage::boot_disk::BootDisk::new("crafted", 1000);
    crafted.poke(446 + 4, &[0xEE]);
    crafted.poke(510, &[0x55, 0xAA]);
    crafted.poke(512, b"EFI PART");
    crafted.poke(512 + 72, &2u64.to_le_bytes());
    crafted.poke(512 + 80, &1u32.to_le_bytes());
    crafted.poke(512 + 84, &128u32.to_le_bytes());
    crafted.poke(1024, &[0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11,
                         0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E, 0xC9, 0x3B]);
    crafted.poke(1024 + 32, &0u64.to_le_bytes());
    crafted.poke(1024 + 40, &u64::MAX.to_le_bytes());
    host::storage::boot_disk::set_devices(vec![Arc::new(crafted)]);
    host::fs::reset_mounts();
    check!("gpt huge partition refused, data cleared",
        mount_boot_disk() && root_volume_start() == Some(0)
        && !data_mounted());
    // Geometry boundaries: implausible geometry falls back to
    // superfloppy (root start 0); plausible mounts the ESP.
    for (num, size, lba, expect_root) in [
        (0u32, 128u32, 2u64, 0u64),
        (1, 128, 2, 10),
        (1024, 128, 2, 10),
        (1025, 128, 2, 0),
        (u32::MAX, 128, 2, 0),
        (1, 55, 2, 0),
        (1, 56, 2, 10),
        (1, 512, 2, 10),
        (1, 513, 2, 0),
        (1, 128, 0, 0),
        (1, 128, 1, 0),
        (1, 128, u64::MAX, 0),
        (1, 128, u64::MAX / 2, 0),
    ] {
        host::storage::boot_disk::set_devices(
            vec![gpt_custom(num, size, lba)]);
        host::fs::reset_mounts();
        check!("gpt geometry boundary",
            mount_boot_disk()
            && root_volume_start() == Some(expect_root));
    }
    // Superfloppy remount after GPT clears /data for good.
    host::storage::boot_disk::set_devices(vec![gpt_disk()]);
    check!("gpt again data mounted",
        mount_boot_disk() && data_mounted());
    host::storage::boot_disk::set_devices(vec![Arc::new(
        host::storage::boot_disk::BootDisk::new("super2", 1000))]);
    check!("superfloppy remount clears data",
        mount_boot_disk() && !data_mounted()
        && root_volume_start() == Some(0));

    // R33 iteration 3 host-stub bounds: device_disk is
    // total (out-of-range idx -> empty disk, reads fail,
    // like the real storage edge) and write_sector's
    // base + n cannot overflow at the largest idx whose
    // base fits (usize::MAX / 512 -> base = MAX - 511).
    {
        use host::storage::BlockDevice;
        let mut one = [0u8; 512];
        check!("device_disk out of range empty",
            host::storage::boot_disk::device_disk(1).block_count() == 0
            && host::storage::boot_disk::device_disk(usize::MAX)
                .read_blocks(0, 1, &mut one).is_err());
        let stub = host::storage::boot_disk::BootDisk::new("stub", 2);
        stub.write_sector(usize::MAX / 512, &[7u8; 512]);
        stub.write_sector(usize::MAX, &[7u8; 512]);
        stub.write_sector(2, &[7u8; 512]);
        check!("write_sector huge idx no-op",
            stub.block_count() == 2
            && stub.read_blocks(0, 1, &mut one).is_ok()
            && one == [0u8; 512]);
        stub.write_sector(1, &[9u8; 512]);
        check!("write_sector in range still writes",
            stub.read_blocks(1, 1, &mut one).is_ok()
            && one == [9u8; 512]);
    }

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
