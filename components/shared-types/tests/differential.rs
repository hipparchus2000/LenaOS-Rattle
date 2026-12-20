// Differential tests for src/lib.rt. UNVERIFIED as Rattle;
// run against the contract-stripped Rust. Expected values are
// the source definitions themselves (discriminants, floor
// divisions, round-trips) plus the boundary findings pinned
// as-is: Err(Error::Success) is constructible, Pid/Tid accept
// 0 and values beyond pid_t, PAGE_SIZE is a hard-coded 4096.
// The dropped boot/physical types (PhysAddr, VirtAddr,
// MemoryRegion, bootinfo, kernel layout constants) are
// absent by design -- see README; nothing here stubs them.
//
// Strip recipe:
//   { echo 'pub mod shared_types {';
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-shared-types
//   /tmp/diff-shared-types
// (rustc on this machine: ~/.cargo/bin/rustc.) Rattle
// verification is still outstanding (next VM session) -- a
// stripped-Rust pass proves the bodies, not the contracts.
#[path = "lib.rs"]
mod lib;
use lib::shared_types::*;

fn main() {
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}");
        pass += 1;
        println!("PASS {name}");
    };

    check("bytesize-roundtrip", ByteSize::new(0).as_u64() == 0
        && ByteSize::new(123456789).as_u64() == 123456789
        && ByteSize::new(u64::MAX).as_u64() == u64::MAX
        && ByteSize::new(4096).as_usize() == 4096);
    check("bytesize-floor-divisions", ByteSize::new(1023).to_kb() == 0
        && ByteSize::new(1024).to_kb() == 1
        && ByteSize::new(1536).to_kb() == 1
        && ByteSize::new(1024 * 1024 - 1).to_mb() == 0
        && ByteSize::new(5 * 1024 * 1024).to_mb() == 5
        && ByteSize::new(3 * 1024 * 1024 * 1024).to_gb() == 3);
    check("bytesize-ordering", ByteSize::new(1) < ByteSize::new(2)
        && ByteSize::new(2) == ByteSize::new(2)
        && ByteSize::new(2) != ByteSize::new(3));
    check("pid-tid-roundtrip", Pid::new(42).as_u64() == 42
        && Tid::new(43).as_u64() == 43
        && Pid::new(1) < Pid::new(2) && Tid::new(2) > Tid::new(1));
    // FINDING pins: no validation at the boundary. 0 and
    // values no Linux pid_t can hold are accepted as-is.
    check("pid-tid-unvalidated-finding", Pid::new(0).as_u64() == 0
        && Tid::new(0).as_u64() == 0
        && Pid::new(u64::MAX).as_u64() == u64::MAX
        && Pid::new((i32::MAX as u64) + 1).as_u64() == (i32::MAX as u64) + 1);
    check("error-discriminants", Error::Success as u32 == 0
        && Error::InvalidArgument as u32 == 1
        && Error::OutOfMemory as u32 == 2
        && Error::NotFound as u32 == 3
        && Error::AlreadyExists as u32 == 4
        && Error::PermissionDenied as u32 == 5
        && Error::InvalidOperation as u32 == 6
        && Error::NotSupported as u32 == 7
        && Error::IoError as u32 == 8
        && Error::Timeout as u32 == 9
        && Error::Busy as u32 == 10
        && Error::BufferTooSmall as u32 == 11
        && Error::InvalidPointer as u32 == 12
        && Error::Unknown as u32 == 0xFFFF_FFFF);
    check("error-is-ok-is-err", Error::Success.is_ok()
        && !Error::Success.is_err()
        && Error::NotFound.is_err() && !Error::NotFound.is_ok()
        && Error::Unknown.is_err());
    // FINDING pin: the success value lives in the error type,
    // so Err(Success) is a well-formed Result.
    let weird: Result<u32> = Err(Error::Success);
    check("err-success-constructible-finding", weird == Err(Error::Success)
        && weird.unwrap_err().is_ok());
    let ok: Result<u32> = Ok(7);
    check("result-ok", ok == Ok(7));
    check("page-constants", PAGE_SIZE == 4096 && PAGE_SHIFT == 12
        && (1usize << PAGE_SHIFT) == PAGE_SIZE);
    // const-evaluable, as in the source.
    const SIZE: ByteSize = ByteSize::new(2048);
    const PID: Pid = Pid::new(9);
    check("const-construction", SIZE.to_kb() == 2 && PID.as_u64() == 9);
    check("copy-semantics", {
        let a = ByteSize::new(10);
        let b = a;
        a.as_u64() == 10 && b.as_u64() == 10
            && Error::Busy == Error::Busy
    });

    println!("{pass} checks passed");
}
