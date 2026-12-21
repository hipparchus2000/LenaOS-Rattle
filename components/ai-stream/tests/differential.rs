// Differential vectors for src/lib.rt. UNVERIFIED as Rattle.
// Sequential main: host FS/gguf boundary shared.
//   { echo 'pub mod ai_stream {'; grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|unconfined|derive\(Drop\))\]|^//!|^#!\[targets' src/lib.rt | sed -e 's/, Drop)/)/g' -e 's/\.lock()/.lock().unwrap()/g'; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-ai-stream && timeout 60 /tmp/diff-ai-stream
// Delete tests/lib.rs afterwards.
#[path = "lib.rs"]
mod lib;
pub use lib::ai_stream;
use lib::ai_stream::host;
use lib::ai_stream::*;
static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check { ($n:expr,$c:expr) => { if $c { unsafe{PASS+=1} } else { unsafe{FAIL+=1} println!("FAIL {}",$n); } }; }
fn parsed(data_offset: u64) -> host::gguf::GgufFile {
    host::gguf::GgufFile {
        version: 3, metadata: Vec::new(), alignment: 32, data_offset,
        tensors: vec![
            host::gguf::TensorInfo { name: "w".into(), dims: vec![4], ty: 0, offset: 0 },
            host::gguf::TensorInfo { name: "q".into(), dims: vec![32, 2], ty: 2, offset: 16 },
            host::gguf::TensorInfo { name: "bad".into(), dims: vec![4], ty: 99, offset: 52 },
            host::gguf::TensorInfo { name: "zero".into(), dims: vec![0], ty: 0, offset: 52 },
        ],
    }
}
fn reset() {
    host::fs::boot_disk::reset(); host::gguf::reset();
    host::mm::allocator::reset(); host::drivers::timer::reset();
}
fn main() {
    reset();
    check!("page size", STREAM_PAGE == 4096);
    check!("heap_free boundary", heap_free() == 64 * 1024 * 1024);
    host::mm::allocator::set_free_heap(12345);
    check!("heap_free settable", heap_free() == 12345);
    check!("open missing", matches!(GgufStream::open("/NOPE.GGUF"), Err(StreamError::NotFound)));
    // File present but parser boundary has no scripted header.
    host::fs::boot_disk::seed("/M.GGUF", &[0u8; 100]);
    check!("open parse error", matches!(GgufStream::open("/M.GGUF"),
        Err(StreamError::Parse(host::gguf::GgufError::BadMagic))));
    // Header at data_offset 32; tensor w = 16 bytes at 32..48,
    // q = 36 bytes at 48..84.
    let mut data = vec![0u8; 100];
    for i in 0..16 { data[32 + i] = i as u8; }
    for i in 0..36 { data[48 + i] = 100 + i as u8; }
    host::fs::boot_disk::seed("/M.GGUF", &data);
    host::gguf::set_parsed(Some(parsed(32)));
    let mut s = GgufStream::open("/M.GGUF").unwrap();
    check!("open capture false", host::gguf::captures() == vec![false, false]);
    check!("file_size", s.file_size == 100);
    check!("parsed tensors", s.parsed.tensors.len() == 4);
    check!("tensor_size f32", s.tensor_size(0) == Ok(16));
    check!("tensor_size q4_0", s.tensor_size(1) == Ok(36));
    check!("tensor_size bad index", s.tensor_size(9) == Err(StreamError::BadTensorIndex));
    check!("tensor_size unknown type", s.tensor_size(2) == Err(StreamError::UnknownTensorType));
    check!("tensor_size zero dims product", s.tensor_size(3) == Ok(0));
    let mut buf = [0u8; 16];
    check!("read whole", s.read_tensor(0, 0, &mut buf) == Ok(16) && buf[0] == 0 && buf[15] == 15);
    let mut buf4 = [0u8; 4];
    check!("read offset", s.read_tensor(0, 4, &mut buf4) == Ok(4) && buf4 == [4, 5, 6, 7]);
    check!("read at end zero", s.read_tensor(0, 16, &mut buf4) == Ok(0));
    check!("read past end zero", s.read_tensor(0, 999, &mut buf4) == Ok(0));
    check!("read empty buf zero", s.read_tensor(0, 0, &mut []) == Ok(0));
    check!("read bad index", s.read_tensor(9, 0, &mut buf4) == Err(StreamError::BadTensorIndex));
    check!("read unknown type", s.read_tensor(2, 0, &mut buf4) == Err(StreamError::UnknownTensorType));
    check!("read zero-size tensor zero", s.read_tensor(3, 0, &mut buf4) == Ok(0));
    // Short file: tensor claims bytes past EOF.
    host::fs::boot_disk::seed("/SHORT.GGUF", &data[..40]);
    let mut s2 = GgufStream::open("/SHORT.GGUF").unwrap();
    let mut big = [0u8; 16];
    // Finding: a short read returns n<want with no error.
    check!("short read partial no error finding", s2.read_tensor(0, 0, &mut big) == Ok(8));
    check!("read fully past EOF truncated", s2.read_tensor(1, 0, &mut big) == Err(StreamError::TensorTruncated));
    // Cache
    check!("not cached initially", !s.is_cached() && s.cache_bytes() == 0);
    check!("cached_range uncached none", s.cached_range(0, 0, 4).is_none());
    check!("load_cache budget too small", !s.load_cache(99) && !s.is_cached());
    check!("load_cache exact budget", s.load_cache(100) && s.is_cached() && s.cache_bytes() == 100);
    check!("load_cache again true", s.load_cache(0));
    check!("watchdog kicked during cache", host::drivers::timer::kicks() >= 1);
    let mut buf4 = [0u8; 4];
    check!("cached read", s.read_tensor(0, 4, &mut buf4) == Ok(4) && buf4 == [4, 5, 6, 7]);
    check!("cached_range", s.cached_range(0, 4, 4) == Some(&[4u8, 5, 6, 7][..]));
    check!("cached_range past tensor none", s.cached_range(0, 14, 4).is_none());
    check!("cached_range bad index none", s.cached_range(9, 0, 1).is_none());
    check!("cached_range zero len at end some finding", s.cached_range(0, 16, 0) == Some(&[][..]));
    // Stream checksum: fold over w bytes 0..16.
    let (bytes, pages, sum, xor) = s.stream_tensor(0).unwrap();
    let w0 = u64::from_le_bytes([0, 1, 2, 3, 4, 5, 6, 7]);
    let w1 = u64::from_le_bytes([8, 9, 10, 11, 12, 13, 14, 15]);
    check!("stream bytes/pages", bytes == 16 && pages == 1);
    check!("stream checksum", sum == w0.wrapping_add(w1) && xor == (w0 ^ w1));
    check!("stream bad index", s.stream_tensor(9) == Err(StreamError::BadTensorIndex));
    check!("stream zero tensor", s.stream_tensor(3) == Ok((0, 0, 0, 0)));
    // open_with_arrays capture flag
    let _ = GgufStream::open_with_arrays("/M.GGUF").unwrap();
    check!("open_with_arrays capture true", host::gguf::captures().last() == Some(&true));
    // ByteSource impl on PagedFile (via host type + trait in scope)
    {
        use host::gguf::ByteSource;
        let mut pf = host::fs::fat32::PagedFile::new(vec![1, 2, 3, 4]);
        let mut b = [0u8; 2];
        check!("bytesource read_exact", <host::fs::fat32::PagedFile as ByteSource>::read_exact(&mut pf, &mut b).is_ok() && b == [1, 2]);
        check!("bytesource skip to eof", pf.skip(2).is_ok() && pf.pos() == 4);
        check!("bytesource skip past eof truncated",
            pf.skip(1) == Err(host::gguf::GgufError::Truncated));
        check!("bytesource read past eof truncated",
            <host::fs::fat32::PagedFile as ByteSource>::read_exact(&mut pf, &mut b) == Err(host::gguf::GgufError::Truncated));
    }
    // Error display / From
    check!("display notfound", format!("{}", StreamError::NotFound) == "cannot open file");
    check!("display parse", format!("{}", StreamError::Parse(host::gguf::GgufError::Truncated))
        == "GGUF parse failed: truncated file");
    check!("from fs notfound", StreamError::from(host::fs::FsError::NotFound) == StreamError::NotFound);
    check!("from fs other io finding", StreamError::from(host::fs::FsError::Invalid) == StreamError::Io);
    check!("from gguf", StreamError::from(host::gguf::GgufError::BadMagic)
        == StreamError::Parse(host::gguf::GgufError::BadMagic));
    // Overflow data_offset: checked arithmetic -> TensorTruncated.
    host::gguf::set_parsed(Some(parsed(u64::MAX - 4)));
    let mut s3 = GgufStream::open("/M.GGUF").unwrap();
    let mut b = [0u8; 4];
    check!("offset overflow truncated", s3.read_tensor(0, 0, &mut b) == Err(StreamError::TensorTruncated));

    // Round 18: cached read with data_offset near u64::MAX
    // overflowed start+want (panic); now TensorTruncated.
    // Boundary: end exactly at cache len ok, one past errors.
    host::gguf::set_parsed(Some(parsed(u64::MAX - 2)));
    let mut s4 = GgufStream::open("/M.GGUF").unwrap();
    check!("cache loads for overflow case", s4.load_cache(1000));
    let mut b16 = [0u8; 16];
    check!("cached offset overflow truncated, no panic",
        s4.read_tensor(0, 0, &mut b16) == Err(StreamError::TensorTruncated));
    host::gguf::set_parsed(Some(parsed(84)));
    let mut s5 = GgufStream::open("/M.GGUF").unwrap();
    check!("cache loads boundary", s5.load_cache(1000));
    check!("cached end == len ok", s5.read_tensor(0, 0, &mut b16) == Ok(16));
    host::gguf::set_parsed(Some(parsed(85)));
    let mut s6 = GgufStream::open("/M.GGUF").unwrap();
    let _ = s6.load_cache(1000);
    check!("cached end == len+1 truncated",
        s6.read_tensor(0, 0, &mut b16) == Err(StreamError::TensorTruncated));
    println!("PASS {} FAIL {}", unsafe{PASS}, unsafe{FAIL});
    if unsafe{FAIL}>0 { std::process::exit(1); }
}
