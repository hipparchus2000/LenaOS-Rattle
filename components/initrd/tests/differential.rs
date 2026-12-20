// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected values are the source's as-is behaviour over
// operation sequences (there is no image format to parse),
// findings included, derived by reading initrd.rs and
// confirmed by running this stripped translation 20 Dec
// 2026. NOT run against Rattle.
//   grep -v -E '^\s*(ensures|requires) \{|^//!' \
//     src/lib.rt > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs \
//     -o /tmp/diff-initrd && /tmp/diff-initrd
// (Delete tests/lib.rs afterwards; it is generated.)
#[path = "lib.rs"]
mod lib;
use lib::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn names(fs: &InitRamFs, ino: u64) -> Vec<String> {
    fs.fs_read_dir(INode::new(ino)).unwrap().into_iter().map(|(n, _)| n).collect()
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        if !ok { println!("FAIL {name}"); } assert!(ok); pass += 1; println!("PASS {name}");
    };

    let basic = create_basic_initrd();
    check("basic-initrd", basic.fs_name() == "initrd" && basic.fs_root().as_u64() == 0
        && names(&basic, 0) == ["bin", "dev", "etc", "home", "proc", "tmp", "var"]
        && basic.read_file("/etc/welcome").unwrap() == b"Welcome to LenaOS 1.0-beta\n"
        && basic.lookup_path("etc/welcome").unwrap().as_u64() == 8
        && basic.lookup_path("").unwrap().as_u64() == 0
        && basic.lookup_path("/").unwrap().as_u64() == 0
        && basic.lookup_path("//etc//welcome/").unwrap().as_u64() == 8);
    print_initrd(&basic); // smoke: verbatim println walk

    let fs = InitRamFs::new("t");
    check("create-and-read", fs.create_dir("/a").is_ok()
        && fs.create_file("/a/f.txt", b"data".to_vec()).is_ok()
        && fs.read_file("a/f.txt").unwrap() == b"data"
        && fs.read_file("/a/nope") == Err(FsError::NotFound)
        && fs.create_file("/missing/f", vec![] ) == Err(FsError::NotFound)
        && fs.create_file("", vec![]) == Err(FsError::InvalidArgument)
        && fs.create_dir("/") == Err(FsError::InvalidArgument));
    let md = fs.fs_read_metadata(fs.lookup_path("/a/f.txt").unwrap()).unwrap();
    check("metadata-defaults", md.file_type == FileType::Regular && md.size == 4
        && md.nlink == 1 && md.block_size == 4096 && md.blocks == 1
        && md.permissions.owner_write && !md.permissions.owner_execute
        && matches!(fs.fs_read_metadata(INode::new(999)), Err(FsError::NotFound)));

    // Duplicate create overwrites and orphans the old inode.
    let old = fs.lookup_path("/a/f.txt").unwrap();
    fs.create_file("/a/f.txt", b"new!".to_vec()).unwrap();
    let new = fs.lookup_path("/a/f.txt").unwrap();
    let mut buf = [0u8; 8];
    check("duplicate-orphans", old != new
        && fs.fs_read(old, 0, &mut buf).unwrap() == 4 && &buf[..4] == b"data"
        && fs.read_file("/a/f.txt").unwrap() == b"new!");
    // Create under a regular file; the file gains entries.
    check("create-under-file", fs.create_file("/a/f.txt/child", b"k".to_vec()).is_ok()
        && fs.read_file("/a/f.txt/child").unwrap() == b"k"
        && names(&fs, new.as_u64()) == ["child"]
        && fs.fs_lookup(new, "child").is_ok());
    // "." and ".." are literal names.
    check("dotdot-literal", fs.create_dir("/a/..").is_ok()
        && fs.create_dir("/a/../b").is_ok()
        && names(&fs, fs.lookup_path("/a").unwrap().as_u64()) == ["..", "f.txt"]
        && fs.lookup_path("/a/../b").is_ok()
        && fs.lookup_path("/b") == Err(FsError::NotFound));
    // Reading/writing directories as files.
    let a = fs.lookup_path("/a").unwrap();
    check("dir-as-file", fs.read_file("/a").unwrap().is_empty()
        && fs.fs_write(a, 0, b"dirdata").unwrap() == 7
        && fs.read_file("/a").unwrap() == b"dirdata"
        && fs.fs_read_metadata(a).unwrap().size == 7
        && fs.fs_read_metadata(a).unwrap().file_type == FileType::Directory);
    // fs_read bounds: at EOF Ok(0), past EOF panics.
    let f = fs.lookup_path("/a/f.txt").unwrap();
    check("read-at-eof", fs.fs_read(f, 4, &mut buf).unwrap() == 0
        && fs.fs_read(f, 2, &mut buf).unwrap() == 2 && &buf[..2] == b"w!");
    check("read-past-eof-panics",
        catch_unwind(AssertUnwindSafe(|| fs.fs_read(f, 5, &mut [0u8; 8]))).is_err()
        && catch_unwind(AssertUnwindSafe(|| fs.fs_read(f, 1_000_000, &mut [0u8; 8]))).is_err());
    // Sparse write zero-fills; metadata.blocks not maintained.
    let g = fs.fs_create(INode::new(0), "g", FileType::Regular).unwrap();
    check("sparse-write", fs.fs_write(g, 6, b"end").unwrap() == 3
        && fs.fs_read(g, 0, &mut buf).unwrap() == 8
        && &buf[..8] == b"\0\0\0\0\0\0en"
        && fs.fs_read_metadata(g).unwrap().size == 9
        && fs.fs_read_metadata(g).unwrap().blocks == 0);
    // write_metadata desyncs size from data.
    let mut fake = fs.fs_read_metadata(g).unwrap();
    fake.size = 12345;
    check("metadata-desync", fs.fs_write_metadata(g, &fake).is_ok()
        && fs.fs_read_metadata(g).unwrap().size == 12345
        && fs.fs_read(g, 0, &mut buf).unwrap() == 8);
    // fs_create: bad parent, odd names, bad type.
    let orphan = fs.fs_create(INode::new(999), "lost", FileType::Regular).unwrap();
    check("create-orphan-ok", fs.fs_read_metadata(orphan).is_ok()
        && fs.lookup_path("/lost") == Err(FsError::NotFound)
        && fs.fs_create(INode::new(0), "s", FileType::Symlink) == Err(FsError::NotImplemented)
        && fs.fs_create(INode::new(0), "a/b", FileType::Regular).is_ok()
        && fs.fs_lookup(INode::new(0), "a/b").is_ok()
        && fs.lookup_path("/a/b") == Err(FsError::NotFound));
    // Remove non-empty directory: children orphaned, still live.
    let child = fs.lookup_path("/a/f.txt/child").unwrap();
    check("remove-nonempty", fs.fs_remove(INode::new(0), "a").is_ok()
        && fs.lookup_path("/a") == Err(FsError::NotFound)
        && fs.fs_read(child, 0, &mut buf).unwrap() == 1 && buf[0] == b'k'
        && fs.fs_remove(INode::new(0), "a") == Err(FsError::NotFound)
        && fs.fs_remove(INode::new(999), "x") == Err(FsError::NotFound));
    // Inode numbers monotonic, never reused.
    let h1 = fs.fs_create(INode::new(0), "h1", FileType::Directory).unwrap();
    fs.fs_remove(INode::new(0), "h1").unwrap();
    let h2 = fs.fs_create(INode::new(0), "h2", FileType::Directory).unwrap();
    check("inode-monotonic", h2.as_u64() == h1.as_u64() + 1
        && matches!(fs.fs_read_metadata(h1), Err(FsError::NotFound))
        && fs.fs_read_metadata(h2).unwrap().nlink == 2);
    // Case-sensitive names.
    check("case-sensitive", fs.create_file("/Case", vec![1]).is_ok()
        && fs.read_file("/case") == Err(FsError::NotFound)
        && fs.read_file("/Case").unwrap() == vec![1]);

    println!("{pass}/{} passed", pass);
}
