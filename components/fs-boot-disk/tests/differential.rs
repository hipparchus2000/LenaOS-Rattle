// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global mount slots + caller override shared;
// sequence is policy -> superfloppy mount/CRUD -> GPT remount ->
// second-drive ext4. Host fake filesystems start empty per mount.
//   { echo 'pub mod fs_boot_disk {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-fs-boot-disk && timeout 60 /tmp/diff-fs-boot-disk
// Delete tests/lib.rs afterwards.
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
    // Finding: linux root-level files outside listed dirs writable.
    check!("linux root file allowed finding", !is_system_path("/linux/passwd"));
    check!("policy system all", write_allowed_for(WriteCaller::System, "/users.txt"));
    check!("policy user", write_allowed_for(WriteCaller::User, "/home/x.txt")
        && !write_allowed_for(WriteCaller::User, "/users.txt"));
    check!("policy app only storage", write_allowed_for(WriteCaller::App, "/webstor.txt")
        && write_allowed_for(WriteCaller::App, "/cookies.txt")
        && !write_allowed_for(WriteCaller::App, "/home/x.txt")
        && !write_allowed_for(WriteCaller::App, "/users.txt"));
    check!("policy app normalized", write_allowed_for(WriteCaller::App, "/x/../webstor.txt"));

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
    let mut paged = open_paged("/HELLO.TXT").unwrap();
    check!("paged size", paged.size() == 11);
    let mut writer = create_writer("/STREAM.TXT", 6).unwrap();
    check!("stream write", writer.write_chunk(b"abc").is_ok()
        && writer.write_chunk(b"def").is_ok() && writer.finish().is_ok());
    check!("stream written", read_file("/STREAM.TXT") == Some(b"abcdef".to_vec()));
    check!("streaming copy", copy_file_streaming("/HELLO.TXT", "/STREAM2.TXT")
        == Some(11) && read_file("/STREAM2.TXT") == Some(b"hello world".to_vec()));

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
    let wrapper = OffsetDiskWrapper { disk: raw, start_lba: 10, sector_count: 5 };
    use host::storage::BlockDevice;
    check!("wrapper count/name/size", wrapper.block_count() == 5
        && wrapper.name() == "raw" && wrapper.block_size() == 512);
    let mut sector = [0u8; 512];
    check!("wrapper read in bounds", wrapper.read_blocks(4, 1, &mut sector).is_ok());
    check!("wrapper read out of bounds",
        wrapper.read_blocks(5, 1, &mut sector).err()
            == Some(host::storage::StorageError::InvalidArgument));
    check!("wrapper write overflow",
        wrapper.write_blocks(4, 2, &sector).err()
            == Some(host::storage::StorageError::InvalidArgument));
    check!("wrapper flush", wrapper.flush().is_ok());

    // ---- GPT remount: ESP root + exFAT /data ----
    host::storage::boot_disk::set_devices(vec![gpt_disk()]);
    host::fs::reset_mounts();
    check!("gpt mounts", mount_boot_disk());
    check!("data mounted", data_mounted());
    check!("vfs mounts gpt", host::fs::mounts() == vec![
        ("/".to_string(), "FAT32".to_string()),
        ("/data".to_string(), "exFAT".to_string()),
    ]);
    // Finding: BOOT_PARTITIONS accumulates across remounts and
    // root_volume_start still reports the first (superfloppy) entry.
    check!("root volume start stale after remount finding",
        root_volume_start() == Some(0));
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

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
