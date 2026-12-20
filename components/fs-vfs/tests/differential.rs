// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global mount table shared, mounts persist.
//   { echo 'pub mod fs_vfs {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-fs-vfs && timeout 60 /tmp/diff-fs-vfs
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::fs_vfs;
use lib::fs_vfs::host;
use lib::fs_vfs::*;
use std::sync::Arc;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }

struct FakeFs { name: &'static str, root: u64 }
impl FileSystem for FakeFs {
    fn name(&self) -> &str { self.name }
    fn root(&self) -> INode { INode::new(self.root) }
    fn read_metadata(&self, _i: INode) -> FsResult<Metadata> { Ok(Metadata::directory()) }
    fn write_metadata(&self, _i: INode, _m: &Metadata) -> FsResult<()> { Ok(()) }
    fn read(&self, _i: INode, _o: u64, _b: &mut [u8]) -> FsResult<usize> { Ok(0) }
    fn write(&self, _i: INode, _o: u64, b: &[u8]) -> FsResult<usize> { Ok(b.len()) }
    fn lookup(&self, _p: INode, _n: &str) -> FsResult<INode> { Err(FsError::NotFound) }
    fn create(&self, _p: INode, _n: &str, _t: FileType) -> FsResult<INode> { Ok(INode::new(9)) }
    fn remove(&self, _p: INode, _n: &str) -> FsResult<()> { Ok(()) }
    fn read_dir(&self, _i: INode) -> FsResult<Vec<(String, INode)>> { Ok(Vec::new()) }
}
fn fake(name: &'static str, root: u64) -> Arc<dyn FileSystem> {
    Arc::new(FakeFs { name, root })
}

fn main() {
    check!("default mode 644", Permissions::default().to_mode() == 0o644);
    let mut p = Permissions::default();
    p.owner_execute = true; p.group_write = true; p.other_write = true;
    check!("mode bits", p.to_mode() == 0o766);
    let none = Permissions {
        owner_read: false, owner_write: false, owner_execute: false,
        group_read: false, group_write: false, group_execute: false,
        other_read: false, other_write: false, other_execute: false,
    };
    check!("mode zero", none.to_mode() == 0);
    check!("dir metadata", Metadata::directory().nlink == 2
        && Metadata::directory().file_type == FileType::Directory);
    check!("file blocks ceil", Metadata::file(4097).blocks == 2
        && Metadata::file(0).blocks == 0 && Metadata::file(4096).blocks == 1);
    check!("inode roundtrip", INode::new(42).as_u64() == 42);
    check!("fserror success", FsError::Success.is_ok() && !FsError::Success.is_err()
        && FsError::NotFound.is_err());
    check!("openflags rdonly", OpenFlags::RDONLY.read && !OpenFlags::RDONLY.write
        && OpenFlags::WRONLY.write && OpenFlags::RDWR.read && OpenFlags::RDWR.write);

    host::ext2::reset(); host::ext4::reset();
    host::fat32::reset(); host::exfat::reset();
    init();
    check!("init drivers once", host::ext2::inits() == 1 && host::ext4::inits() == 1
        && host::fat32::inits() == 1 && host::exfat::inits() == 1);
    init();
    check!("init not idempotent finding", host::ext2::inits() == 2);

    check!("open unmounted notfound",
        open("/nothing/x", OpenFlags::RDONLY).err() == Some(FsError::NotFound));
    check!("mount data", mount("/data", fake("datafs", 2)).is_ok());
    check!("mount duplicate exact",
        mount("/data", fake("datafs", 2)).err() == Some(FsError::AlreadyExists));
    // Finding: trailing slash is a different mount point.
    check!("mount slash distinct finding", mount("/data/", fake("slashfs", 3)).is_ok());
    check!("mount root", mount("/", fake("rootfs", 1)).is_ok());

    // First mount wins, existence never checked (stub finding).
    let h1 = open("/data/does-not-exist.txt", OpenFlags::RDONLY);
    check!("open nonexistent ok finding", h1.is_ok());
    check!("first fd is 3", h1.map(|h| h.fd()) == Ok(3));
    // Finding: prefix match has no path boundary: /database hits /data.
    let h2 = open("/database/secret", OpenFlags::RDWR);
    check!("prefix boundary finding", h2.is_ok() && h2.map(|h| h.fd()) == Ok(4));
    // Root mount catches everything else; flags ignored.
    let h3 = open("/etc/passwd", OpenFlags::WRONLY);
    check!("root catchall", h3.map(|h| h.fd()) == Ok(5));
    let h4 = open("relative/path", OpenFlags::RDONLY);
    check!("relative notfound", h4.err() == Some(FsError::NotFound));

    print_stats();
    check!("unmount data", unmount("/data").is_ok());
    check!("unmount again notfound", unmount("/data").err() == Some(FsError::NotFound));
    // After unmount, /data/... falls through to /data/ then / mounts;
    // still opens (existence unchecked).
    check!("open after unmount still ok", open("/data/x", OpenFlags::RDONLY).is_ok());
    check!("unmount root allowed finding", unmount("/").is_ok());

    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
