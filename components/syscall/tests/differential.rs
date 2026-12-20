// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected results are hand-worked from the source policy
// (34 numbered syscalls, 7 implemented, rest -1) plus
// as-is behaviour. The D3 host boundary (thread table,
// current-thread, recording yield/sleep) is inside
// src/lib.rt itself. Tests are one sequential main: the
// boundary state is global, as in the source. init(),
// the MSR setup and the naked entry are NEVER called
// (they would fault in userspace); they are compile-
// carried only, via this crate's naked_functions feature
// gate, as kernel main.rs gates it. The entry/MSR
// findings are therefore pinned by reading, not by
// execution, and are labelled as such in the README:
// the naked entry's argument shuffle overwrites each
// source register before reading it, so the handler
// would receive the syscall number as arg1/arg2/arg3
// and arg4 again as arg5; the EFER write zeroes the
// high 32 bits. Findings pinned by execution:
// sys_exit does not exit (returns 0, thread table and
// current-thread untouched, with or without a pid);
// sys_write does no pointer validation (a valid host
// pointer is read and printed; invalid UTF-8 is
// silently dropped yet the full count is returned;
// only fd 1/2 write, everything else -1); sys_read
// always -1; unimplemented and unknown numbers -1;
// getpid/gettid -1 with no current thread or a current
// thread missing from the table; sleep ticks pass
// through unbounded; no permission check anywhere.
// NOT run against Rattle.
//   { echo 'pub mod syscall {'; \
//     grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^//!' \
//       src/lib.rt; echo '}'; } > tests/lib.rs
//   ~/.cargo/bin/rustc --edition 2021 -O \
//     tests/differential.rs -o /tmp/diff-syscall \
//     && timeout 60 /tmp/diff-syscall
// (Delete tests/lib.rs afterwards; it is generated.)
#![feature(naked_functions)]
#[path = "lib.rs"]
mod lib;
pub use lib::syscall;
use lib::syscall::host;
use lib::syscall::*;

static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;
macro_rules! check {
    ($name:expr, $cond:expr) => {
        if $cond { unsafe { PASS += 1 } } else {
            unsafe { FAIL += 1 }
            println!("FAIL {}", $name);
        }
    };
}

fn main() {
    // ---- numbering: 0..=33 round-trip, rest Unknown ----
    let all = [
        Syscall::Exit, Syscall::Write, Syscall::Read, Syscall::Open,
        Syscall::Close, Syscall::Mmap, Syscall::Munmap, Syscall::Fork,
        Syscall::Exec, Syscall::Wait, Syscall::GetPid, Syscall::GetTime,
        Syscall::Yield, Syscall::Sleep, Syscall::Socket, Syscall::Connect,
        Syscall::Bind, Syscall::Listen, Syscall::Accept, Syscall::Send,
        Syscall::Recv, Syscall::Ioctl, Syscall::Fcntl, Syscall::Poll,
        Syscall::Sigaction, Syscall::Kill, Syscall::GetCwd, Syscall::Chdir,
        Syscall::Mkdir, Syscall::Unlink, Syscall::Stat, Syscall::GetTid,
        Syscall::CreateThread, Syscall::ExitThread,
    ];
    check!("34 numbered", all.len() == 34);
    for (i, s) in all.iter().enumerate() {
        check!("from_number roundtrip", Syscall::from_number(i as u64) == *s);
        check!("discriminant", *s as u64 == i as u64);
    }
    check!("34 unknown", Syscall::from_number(34) == Syscall::Unknown);
    check!("255 unknown", Syscall::from_number(255) == Syscall::Unknown);
    check!("huge unknown", Syscall::from_number(u64::MAX) == Syscall::Unknown);
    check!("unknown disc 0xff", Syscall::Unknown as u64 == 0xFF);
    // SyscallArgs is repr(C) 7 x u64 and otherwise unused.
    check!("args size", std::mem::size_of::<SyscallArgs>() == 56);
    let a = SyscallArgs { num: 1, arg1: 2, arg2: 3, arg3: 4, arg4: 5, arg5: 6, arg6: 7 };
    check!("args fields", a.num + a.arg6 == 8);

    // ---- no current thread: getpid/gettid -1, exit 0 ----
    host::process::reset();
    check!("getpid none", syscall_handler(10, 0, 0, 0, 0, 0) == -1);
    check!("gettid none", syscall_handler(31, 0, 0, 0, 0, 0) == -1);
    check!("exit no pid 0", syscall_handler(0, 42, 0, 0, 0, 0) == 0);

    // ---- current thread in table ----
    host::process::set_thread(7, 100);
    host::process::scheduler::set_current_thread(Some(7));
    check!("getpid", syscall_handler(10, 0, 0, 0, 0, 0) == 100);
    check!("gettid", syscall_handler(31, 0, 0, 0, 0, 0) == 7);
    // sys_exit does not exit: returns 0, state untouched.
    check!("exit code ignored", syscall_handler(0, 3, 0, 0, 0, 0) == 0);
    check!("exit negative code", syscall_handler(0, u64::MAX, 0, 0, 0, 0) == 0);
    check!("still current after exit", syscall_handler(31, 0, 0, 0, 0, 0) == 7);
    check!("still pid after exit", syscall_handler(10, 0, 0, 0, 0, 0) == 100);

    // ---- current thread missing from table ----
    host::process::scheduler::set_current_thread(Some(99));
    check!("getpid missing thread", syscall_handler(10, 0, 0, 0, 0, 0) == -1);
    check!("gettid missing thread", syscall_handler(31, 0, 0, 0, 0, 0) == 99);
    check!("exit missing thread 0", syscall_handler(0, 1, 0, 0, 0, 0) == 0);

    // ---- write: fd 1/2 only, raw pointer, count returned ----
    let msg = b"hello from sys_write\n";
    let p = msg.as_ptr() as u64;
    check!("write stdout", syscall_handler(1, 1, p, msg.len() as u64, 0, 0) == msg.len() as i64);
    check!("write stderr", syscall_handler(1, 2, p, 5, 0, 0) == 5);
    check!("write fd0 -1", syscall_handler(1, 0, p, 5, 0, 0) == -1);
    check!("write fd3 -1", syscall_handler(1, 3, p, 5, 0, 0) == -1);
    check!("write fd-1 -1", syscall_handler(1, u64::MAX, p, 5, 0, 0) == -1);
    check!("write zero count", syscall_handler(1, 1, p, 0, 0, 0) == 0);
    // Invalid UTF-8: silently dropped, count still returned.
    let bad: [u8; 3] = [0xFF, 0xFE, 0x41];
    check!("write bad utf8 count", syscall_handler(1, 1, bad.as_ptr() as u64, 3, 0, 0) == 3);
    // No permission check: write works with no current thread.
    host::process::scheduler::set_current_thread(None);
    check!("write no thread", syscall_handler(1, 1, p, 5, 0, 0) == 5);

    // ---- read: always -1 ----
    let mut buf = [0u8; 8];
    check!("read -1", syscall_handler(2, 0, buf.as_mut_ptr() as u64, 8, 0, 0) == -1);
    check!("read fd1 -1", syscall_handler(2, 1, buf.as_mut_ptr() as u64, 8, 0, 0) == -1);

    // ---- yield / sleep pass through, unbounded ----
    host::process::reset();
    check!("yield 0", syscall_handler(12, 0, 0, 0, 0, 0) == 0);
    check!("yield recorded", host::process::scheduler::yields() == 1);
    check!("sleep 0", syscall_handler(13, 0, 0, 0, 0, 0) == 0);
    check!("sleep huge", syscall_handler(13, u64::MAX, 0, 0, 0, 0) == 0);
    check!("sleeps recorded", host::process::scheduler::sleeps() == vec![0, u64::MAX]);

    // ---- unimplemented + unknown: -1, args ignored ----
    for n in [3u64, 4, 5, 6, 7, 8, 9, 11, 14, 15, 16, 17, 18, 19, 20,
              21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 32, 33, 34, 255,
              u64::MAX] {
        check!("unimplemented -1", syscall_handler(n, 1, 2, 3, 4, 5) == -1);
    }
    // arg4/arg5 never affect implemented calls.
    host::process::set_thread(7, 100);
    host::process::scheduler::set_current_thread(Some(7));
    check!("arg45 ignored", syscall_handler(10, 0, 0, 0, 999, 888) == 100);

    print_stats();

    unsafe { println!("syscall differential: {}/{} passed", PASS, PASS + FAIL) };
    if unsafe { FAIL } > 0 { std::process::exit(1); }
}
