# Slice 0 — toolchain spike

Goal: go/no-go evidence before committing the stream.

Steps, on a machine with >=32 GiB RAM, x86-64 Linux, AVX2:
1. Bootstrap Rattle (anthropics/rattle, Apache-2.0). Record wall-clock,
   peak RAM, disk.
2. Run the `cat` demo proved.
3. Compile one small LenaOS module in the Rust dialect, unproved.
4. Same module proved. Record proof time.
5. Report token burn for the slice.

Blocked 19 Dec 2026: Muse VM is 4 cores / 7.8 GiB. Machine decision
needed from Jeff (PC specs / rented VM / AnTT-only learning first).
