// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: global mount/open tables shared, state persists.
//   { echo 'pub mod fs_vfs {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[(targets|total)' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/#\[derive(Drop)\]//' -e 's/Arc<dyn FileSystem + Drop>/Arc<dyn FileSystem>/g' -e 's/Send + Sync + Drop/Send + Sync/' -e 's/ where fn() -> T: Unconditional//' -e 's/self\.0\.lock()$/self.0.lock().unwrap_or_else(|e| e.into_inner())/' -e 's/INITS\.lock()/INITS.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O -C overflow-checks=on tests/differential.rs -o /tmp/diff-fs-vfs && timeout 60 /tmp/diff-fs-vfs
// Delete tests/lib.rs afterwards.
//
// 26 Dec 2026: finding pins inverted. open() resolves for
// real (longest boundary mount, lookup walk, create only
// final, truncate NotImplemented), fds from a bounded
// table with close/read/write/seek, mount paths normalised,
// unmount refused with open files.
#[path = "lib.rs"]
mod lib;
pub use lib::fs_vfs;
use lib::fs_vfs::host;
use lib::fs_vfs::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }

// In-memory filesystem: (parent, name) -> inode, inode ->
// (type, data). Honest metadata, so VFS type checks bite.
struct FakeFs {
    name: &'static str,
    root: u64,
    entries: Mutex<HashMap<(u64, String), u64>>,
    nodes: Mutex<HashMap<u64, (FileType, Vec<u8>)>>,
    next: Mutex<u64>,
}
impl FakeFs {
    fn new(name: &'static str, root: u64) -> Self {
        let mut nodes = HashMap::new();
        nodes.insert(root, (FileType::Directory, Vec::new()));
        Self { name, root, entries: Mutex::new(HashMap::new()),
               nodes: Mutex::new(nodes), next: Mutex::new(root + 100) }
    }
    fn add(&self, parent: u64, name: &str, ty: FileType, data: &[u8]) -> u64 {
        let inode = { let mut n = self.next.lock().unwrap(); *n += 1; *n };
        self.entries.lock().unwrap().insert((parent, name.to_string()), inode);
        self.nodes.lock().unwrap().insert(inode, (ty, data.to_vec()));
        inode
    }
}
impl FileSystem for FakeFs {
    fn name(&self) -> &str { self.name }
    fn root(&self) -> INode { INode::new(self.root) }
    fn read_metadata(&self, i: INode) -> FsResult<Metadata> {
        let nodes = self.nodes.lock().unwrap();
        let (ty, data) = nodes.get(&i.as_u64()).ok_or(FsError::NotFound)?;
        let mut m = if *ty == FileType::Directory { Metadata::directory() }
                    else { Metadata::file(data.len() as u64) };
        m.file_type = *ty;
        Ok(m)
    }
    fn write_metadata(&self, _i: INode, _m: &Metadata) -> FsResult<()> { Ok(()) }
    fn read(&self, i: INode, o: u64, b: &mut [u8]) -> FsResult<usize> {
        let nodes = self.nodes.lock().unwrap();
        let (ty, data) = nodes.get(&i.as_u64()).ok_or(FsError::NotFound)?;
        if *ty == FileType::Directory { return Err(FsError::IsDirectory); }
        let start = (o as usize).min(data.len());
        let n = b.len().min(data.len() - start);
        b[..n].copy_from_slice(&data[start..start + n]);
        Ok(n)
    }
    fn write(&self, i: INode, o: u64, b: &[u8]) -> FsResult<usize> {
        let mut nodes = self.nodes.lock().unwrap();
        let (ty, data) = nodes.get_mut(&i.as_u64()).ok_or(FsError::NotFound)?;
        if *ty == FileType::Directory { return Err(FsError::IsDirectory); }
        let end = o as usize + b.len();
        if end > data.len() { data.resize(end, 0); }
        data[o as usize..end].copy_from_slice(b);
        Ok(b.len())
    }
    fn lookup(&self, p: INode, n: &str) -> FsResult<INode> {
        // Parent must be a directory, like a real driver.
        {
            let nodes = self.nodes.lock().unwrap();
            match nodes.get(&p.as_u64()) {
                Some((FileType::Directory, _)) => {}
                Some(_) => return Err(FsError::NotDirectory),
                None => return Err(FsError::NotFound),
            }
        }
        self.entries.lock().unwrap()
            .get(&(p.as_u64(), n.to_string()))
            .map(|&i| INode::new(i)).ok_or(FsError::NotFound)
    }
    fn create(&self, p: INode, n: &str, t: FileType) -> FsResult<INode> {
        if self.lookup(p, n).is_ok() { return Err(FsError::AlreadyExists); }
        Ok(INode::new(self.add(p.as_u64(), n, t, &[])))
    }
    fn remove(&self, p: INode, n: &str) -> FsResult<()> {
        self.entries.lock().unwrap()
            .remove(&(p.as_u64(), n.to_string()))
            .map(|_| ()).ok_or(FsError::NotFound)
    }
    fn read_dir(&self, i: INode) -> FsResult<Vec<(String, INode)>> {
        Ok(self.entries.lock().unwrap().iter()
            .filter(|((p, _), _)| *p == i.as_u64())
            .map(|((_, n), &v)| (n.clone(), INode::new(v))).collect())
    }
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

    // Root mounted FIRST: longest-prefix must still route
    // /data to datafs (was: first mount wins, / shadowed).
    let rootfs = Arc::new(FakeFs::new("rootfs", 1));
    rootfs.add(1, "etcfile", FileType::Regular, b"root-data");
    let etc = rootfs.add(1, "etc", FileType::Directory, &[]);
    rootfs.add(etc, "passwd", FileType::Regular, b"pw");
    let datafs = Arc::new(FakeFs::new("datafs", 2));
    datafs.add(2, "real.txt", FileType::Regular, b"hello");
    let sub = datafs.add(2, "sub", FileType::Directory, &[]);
    datafs.add(sub, "deep.txt", FileType::Regular, b"deep");

    check!("open unmounted notfound",
        open("/nothing/x", OpenFlags::RDONLY).err() == Some(FsError::NotFound));
    check!("mount root first", mount("/", rootfs.clone()).is_ok());
    check!("mount data", mount("/data", datafs.clone()).is_ok());
    check!("mount duplicate exact",
        mount("/data", datafs.clone()).err() == Some(FsError::AlreadyExists));
    check!("mount slash normalised duplicate",
        mount("/data/", datafs.clone()).err() == Some(FsError::AlreadyExists));
    check!("mount relative refused",
        mount("relative", datafs.clone()).err() == Some(FsError::InvalidArgument));
    check!("mount dotdot refused",
        mount("/a/../b", datafs.clone()).err() == Some(FsError::InvalidArgument));

    // Existence is real now.
    check!("open nonexistent notfound",
        open("/data/does-not-exist.txt", OpenFlags::RDONLY).err() == Some(FsError::NotFound));
    check!("open nonexistent nested notfound",
        open("/data/sub/nope.txt", OpenFlags::RDONLY).err() == Some(FsError::NotFound));
    check!("open through file notdir",
        open("/data/real.txt/inner", OpenFlags::RDONLY).err() == Some(FsError::NotDirectory));
    // Path boundary: /database is on rootfs, not datafs,
    // and does not exist there.
    check!("prefix boundary", open("/database/secret", OpenFlags::RDONLY).err()
        == Some(FsError::NotFound));
    check!("relative notfound",
        open("relative/path", OpenFlags::RDONLY).err() == Some(FsError::NotFound));
    check!("dotdot refused",
        open("/data/../etc/passwd", OpenFlags::RDONLY).err() == Some(FsError::InvalidArgument));

    let h1 = open("/data/real.txt", OpenFlags::RDONLY).unwrap();
    check!("first fd is 3", h1.fd() == 3);
    let mut buf = [0u8; 16];
    let n = read(h1.fd(), &mut buf).unwrap();
    check!("read real content", &buf[..n] == b"hello");
    check!("read at eof zero", read(h1.fd(), &mut buf).unwrap() == 0);
    check!("seek start", seek(h1.fd(), SeekFrom::Start(1)).unwrap() == 1);
    let n = read(h1.fd(), &mut buf).unwrap();
    check!("read after seek", &buf[..n] == b"ello");
    check!("seek before start refused",
        seek(h1.fd(), SeekFrom::Current(-100)).err() == Some(FsError::InvalidArgument));
    check!("seek end", seek(h1.fd(), SeekFrom::End(-2)).unwrap() == 3);
    check!("write rdonly refused",
        write(h1.fd(), b"x").err() == Some(FsError::PermissionDenied));

    // Second open of same file gets a different fd while
    // the first is live; close frees exactly that slot.
    let h2 = open("/data/sub/deep.txt", OpenFlags::RDWR).unwrap();
    check!("second fd distinct", h2.fd() == 4);
    check!("write rdwr", write(h2.fd(), b"DEEP!").unwrap() == 5);
    check!("close h1", close(h1.fd()).is_ok());
    check!("double close refused", close(h1.fd()).err() == Some(FsError::InvalidArgument));
    check!("read closed refused", read(h1.fd(), &mut buf).err() == Some(FsError::InvalidArgument));
    let h3 = open("/etc/passwd", OpenFlags::RDONLY).unwrap();
    check!("fd reused only after close", h3.fd() == 3);
    let n = read(h3.fd(), &mut buf).unwrap();
    check!("root mount nested read", &buf[..n] == b"pw");
    check!("close reserved refused", close(0).err() == Some(FsError::InvalidArgument)
        && close(2).err() == Some(FsError::InvalidArgument));
    check!("close huge refused",
        close(u32::MAX).err() == Some(FsError::InvalidArgument));

    // Mount point itself and root open as directories
    // read-only; write-open of a directory is refused.
    let hd = open("/data", OpenFlags::RDONLY).unwrap();
    check!("open mountpoint dir", hd.fd() >= 3);
    check!("write-open dir refused",
        open("/data/sub", OpenFlags::WRONLY).err() == Some(FsError::IsDirectory));
    check!("open root dir", open("/", OpenFlags::RDONLY).is_ok());

    // Create: final component only.
    let mut create_flags = OpenFlags::RDWR;
    create_flags.create = true;
    let hc = open("/data/new.txt", create_flags).unwrap();
    check!("create new file", write(hc.fd(), b"new").unwrap() == 3);
    check!("create intermediate refused",
        open("/data/no-dir/new.txt", create_flags).err() == Some(FsError::NotFound));
    check!("created file persists", {
        let h = open("/data/new.txt", OpenFlags::RDONLY).unwrap();
        let mut b = [0u8; 8];
        let n = read(h.fd(), &mut b).unwrap();
        close(h.fd()).unwrap();
        &b[..n] == b"new"
    });
    // Truncate of an existing file: fail closed, data intact.
    let mut trunc_flags = OpenFlags::WRONLY;
    trunc_flags.truncate = true;
    check!("truncate existing notimplemented",
        open("/data/real.txt", trunc_flags).err() == Some(FsError::NotImplemented));
    // Append writes at end.
    let mut append_flags = OpenFlags::WRONLY;
    append_flags.append = true;
    let ha = open("/data/real.txt", append_flags).unwrap();
    write(ha.fd(), b"!").unwrap();
    close(ha.fd()).unwrap();
    check!("append at end", {
        let h = open("/data/real.txt", OpenFlags::RDONLY).unwrap();
        let mut b = [0u8; 16];
        let n = read(h.fd(), &mut b).unwrap();
        close(h.fd()).unwrap();
        &b[..n] == b"hello!"
    });
    check!("no read no write refused",
        open("/data/real.txt", OpenFlags { read: false, write: false,
            create: false, truncate: false, append: false }).err()
            == Some(FsError::InvalidArgument));

    // Unmount refused while files are open on it.
    check!("unmount busy refused",
        unmount("/data").err() == Some(FsError::InvalidArgument));
    for fd in [h2.fd(), h3.fd(), hd.fd(), hc.fd()] { close(fd).unwrap(); }
    // One root-dir handle from "open root dir" is still live
    // on rootfs; find it by trying fds (only one remains).
    let mut closed_root = false;
    for fd in 3..16 { if close(fd).is_ok() { closed_root = true; } }
    check!("root handle closed", closed_root);
    check!("unmount data", unmount("/data/").is_ok());
    check!("unmount again notfound", unmount("/data").err() == Some(FsError::NotFound));
    // After unmount, /data/real.txt resolves on rootfs,
    // where it does not exist.
    check!("open after unmount notfound",
        open("/data/real.txt", OpenFlags::RDONLY).err() == Some(FsError::NotFound));
    check!("unmount root", unmount("/").is_ok());

    // Boundary: fill the table to the cap. fds are
    // 3..3+MAX_OPEN_FILES, all distinct, next is
    // TooManyOpenFiles (no wrap, no reuse while open).
    check!("remount data", mount("/data", datafs.clone()).is_ok());
    let mut fds: Vec<u32> = Vec::new();
    for _ in 0..MAX_OPEN_FILES {
        fds.push(open("/data/real.txt", OpenFlags::RDONLY).unwrap().fd());
    }
    let mut sorted = fds.clone();
    sorted.sort_unstable();
    sorted.dedup();
    check!("table cap fds distinct bounded",
        sorted.len() == MAX_OPEN_FILES
        && sorted[0] == 3
        && sorted[MAX_OPEN_FILES - 1] == 3 + MAX_OPEN_FILES as u32 - 1);
    check!("table full too many",
        open("/data/real.txt", OpenFlags::RDONLY).err() == Some(FsError::TooManyOpenFiles));
    // Free the middle slot; exactly that fd is reused.
    let mid = fds[MAX_OPEN_FILES / 2];
    close(mid).unwrap();
    check!("middle slot reused", open("/data/real.txt", OpenFlags::RDONLY)
        .map(|h| h.fd()) == Ok(mid));
    for fd in fds { let _ = close(fd); }
    check!("unmount data final", unmount("/data").is_ok());

    print_stats();
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
