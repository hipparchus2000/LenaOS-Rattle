// Differential vectors for src/lib.rt. UNVERIFIED as Rattle;
// expected values computed 20 Dec 2026 with Python integers
// (independent implementation; A/B below are SHA-512-derived
// constants, products/quotients/powers are Python's), NOT
// from this translation. Stripped-Rust run recipe:
//   grep -v -E '^\s*(ensures|requires) \{|^\s*#\[(total|derive\(Drop\))\]|^#!\[targets' \
//     src/lib.rt | sed 's/, Drop)\]/)]/' > tests/lib.rs
//   rustc --edition 2021 -O tests/differential.rs -o /tmp/diff-bignum && /tmp/diff-bignum
// (rustc on this machine: ~/.cargo/bin/rustc.) Since the
// 26 Dec 2026 fix, sub() underflow saturates and zero
// divisor/modulus fail closed in both -O and debug (the
// old wrap/panic pins are inverted below). Rattle verification
// is still outstanding (next VM session) — a stripped-Rust
// pass proves the bodies, not the contracts.
#[path = "lib.rs"]
mod lib;
use lib::*;
use std::cmp::Ordering;

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}
fn big(s: &str) -> BigUint { BigUint::from_be_bytes(&unhex(s)) }

// A: 2048-bit, B: 1024-bit (Python: sha512(b"bignum A")*4 /
// sha512(b"bignum B")*2 as big-endian integers).
const A: &str = "980279d3350aa0f9c04560f4c696f65ff8e0af27d7dc6f1f777eb83c04d6b50d497b09518bb8ea96844a59676851e2e168d4d2becb62936996a8f31c5c0c171e980279d3350aa0f9c04560f4c696f65ff8e0af27d7dc6f1f777eb83c04d6b50d497b09518bb8ea96844a59676851e2e168d4d2becb62936996a8f31c5c0c171e980279d3350aa0f9c04560f4c696f65ff8e0af27d7dc6f1f777eb83c04d6b50d497b09518bb8ea96844a59676851e2e168d4d2becb62936996a8f31c5c0c171e980279d3350aa0f9c04560f4c696f65ff8e0af27d7dc6f1f777eb83c04d6b50d497b09518bb8ea96844a59676851e2e168d4d2becb62936996a8f31c5c0c171e";
const B: &str = "e4a8771322d37cfa6066d802e19063eb934f3c137f20eb0b05a09afacea22eef176f1ddcc026b4d2cc24bb5ce73d07799a7aa076ed10d554e19dea919e5bb3e9e4a8771322d37cfa6066d802e19063eb934f3c137f20eb0b05a09afacea22eef176f1ddcc026b4d2cc24bb5ce73d07799a7aa076ed10d554e19dea919e5bb3e9";

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut pass = 0;
    let mut check = |name: &str, ok: bool| {
        assert!(ok, "FAIL {name}"); pass += 1; println!("PASS {name}");
    };
    let (a, b) = (big(A), big(B));

    check("zero-one-from-u32", BigUint::zero().is_zero()
        && BigUint::from_u32(0).is_zero() && !BigUint::one().is_zero()
        && BigUint::zero().bit_len() == 0 && BigUint::one().bit_len() == 1
        && !BigUint::zero().is_odd() && BigUint::one().is_odd()
        && !BigUint::from_u32(2).is_odd() && BigUint::from_u32(3).is_odd()
        && !a.is_odd() && b.is_odd());
    // Leading zero bytes tolerated; normalisation makes the
    // derived PartialEq value equality.
    check("from-be-leading-zeros-normalise",
        big("00000001") == BigUint::one()
        && BigUint::from_be_bytes(&[]).is_zero()
        && BigUint::from_be_bytes(&[0, 0, 0]).is_zero()
        && a.clone() == a && a != b);
    check("be-roundtrip-and-pad", a.to_be_bytes(256) == unhex(A)
        && a.to_be_bytes(260)[..4] == [0, 0, 0, 0]
        && a.to_be_bytes(260)[4..] == unhex(A)[..]);
    // Truncation quirk: too-small len drops high bytes
    // silently (value mod 256^len); len 0 gives empty.
    check("to-be-truncates-silently",
        BigUint::from_u32(0x12345678).to_be_bytes(2) == vec![0x56, 0x78]
        && a.to_be_bytes(255) == unhex(A)[1..]
        && a.to_be_bytes(0).is_empty());
    check("bit-len-and-bit", a.bit_len() == 2048 && b.bit_len() == 1024
        && a.bit(2047) && !a.bit(2048) && !a.bit(0) && a.bit(4)
        && BigUint::from_u32(0x80000000).bit_len() == 32
        && BigUint::from_u32(0x80000000).bit(31)
        && !BigUint::from_u32(0x80000000).bit(32));
    check("cmp-abs", a.cmp_abs(&b) == Ordering::Greater
        && b.cmp_abs(&a) == Ordering::Less
        && a.cmp_abs(&a.clone()) == Ordering::Equal
        && BigUint::zero().cmp_abs(&BigUint::one()) == Ordering::Less);

    check("add-big", a.add(&b) == big("980279d3350aa0f9c04560f4c696f65ff8e0af27d7dc6f1f777eb83c04d6b50d497b09518bb8ea96844a59676851e2e168d4d2becb62936996a8f31c5c0c171e980279d3350aa0f9c04560f4c696f65ff8e0af27d7dc6f1f777eb83c04d6b50d497b09518bb8ea96844a59676851e2e168d4d2becb62936996a8f31c5c0c171f7caaf0e657de1df420ac38f7a8275a4b8c2feb3b56fd5a2a7d1f5336d378e3fc60ea272e4bdf9f69506f14c44f8eea5b034f7335b87368be7846ddadfa67cb087caaf0e657de1df420ac38f7a8275a4b8c2feb3b56fd5a2a7d1f5336d378e3fc60ea272e4bdf9f69506f14c44f8eea5b034f7335b87368be7846ddadfa67cb07"));
    check("add-carry-chain-and-zero",
        big("ffffffffffffffff").add(&BigUint::one()) == big("010000000000000000")
        && a.add(&BigUint::zero()) == a);
    check("sub-big", a.sub(&b) == big("980279d3350aa0f9c04560f4c696f65ff8e0af27d7dc6f1f777eb83c04d6b50d497b09518bb8ea96844a59676851e2e168d4d2becb62936996a8f31c5c0c171e980279d3350aa0f9c04560f4c696f65ff8e0af27d7dc6f1f777eb83c04d6b50d497b09518bb8ea96844a59676851e2e168d4d2becb62936996a8f31c5c0c171db35a02c0123723ff5fde88f1e50692746591731458bb841471de1d413634861e320beb74cb9235c3b8259e0a8114db67ce5a3247de51be14b50b088abdb06334b35a02c0123723ff5fde88f1e50692746591731458bb841471de1d413634861e320beb74cb9235c3b8259e0a8114db67ce5a3247de51be14b50b088abdb06335"));
    check("sub-borrow-chain-and-self",
        big("010000000000000000").sub(&BigUint::one()) == big("ffffffffffffffff")
        && a.sub(&a.clone()).is_zero());
    // Underflow (fixed 26 Dec 2026): the length-only
    // contract admits sub([0],[1]) / sub(3,5), which used
    // to wrap modulo 2^32. sub now saturates at zero and
    // checked_sub returns None; neither panics, in -O or
    // debug. Boundaries: equal, one less, one more.
    check("sub-underflow-saturates",
        BigUint::zero().sub(&BigUint::one()).is_zero()
        && BigUint::from_u32(3).sub(&BigUint::from_u32(5)).is_zero()
        && BigUint::from_u32(5).sub(&BigUint::from_u32(5)).is_zero()
        && BigUint::from_u32(6).sub(&BigUint::from_u32(5)) == BigUint::one()
        && BigUint::from_u32(4).sub(&BigUint::from_u32(5)).is_zero());
    check("checked-sub-boundaries",
        BigUint::zero().checked_sub(&BigUint::zero()) == Some(BigUint::zero())
        && BigUint::one().checked_sub(&BigUint::one()) == Some(BigUint::zero())
        && BigUint::one().checked_sub(&BigUint::zero()) == Some(BigUint::one())
        && BigUint::zero().checked_sub(&BigUint::one()).is_none()
        && BigUint::from_u32(3).checked_sub(&BigUint::from_u32(5)).is_none()
        && a.checked_sub(&b) == Some(a.sub(&b))
        && b.checked_sub(&a).is_none());
    // Higher limbs of `other` are no longer ignored:
    // 5 - (2^32 + 3) saturates / None, it is not 5 - 3 = 2.
    check("sub-higher-limbs-of-other-not-ignored",
        BigUint::from_u32(5).sub(&big("0100000003")).is_zero()
        && BigUint::from_u32(5).checked_sub(&big("0100000003")).is_none()
        && big("0100000003").checked_sub(&BigUint::from_u32(5))
            == Some(big("fffffffe")));

    check("mul-big", a.mul(&b) == big("87c63cd49156671b488d68d17d3fcede0a0114109119dba864e22786164d4d304267f75551ba48bc914374420a2be385a78ba9fb69badf02d6c78249bf6ca3df4ea8f8efd296a7fd362a04e05099abebfde87b803038e11684d036123013e9e79c45d49645bd293f24ad1572fd8f5b4a37444c87b30dd0589695d04e75ae4c0b8dc57836828081c3db39381da6b3ba1be7cecedf3e3e0adc3fdc1d18338d396eb3bbba81e805c10526d34261e6c6ef891f71451892a5e2ab7f9c9c096c8350598dc57836828081c3db39381da6b3ba1be7cecedf3e3e0adc3fdc1d18338d396eb3bbba81e805c10526d34261e6c6ef891f71451892a5e2ab7f9c9c096c83505905ff3b61f12a1aa892abcf4c2973eb3dddcdbacead242f33daf9f5921d3fec3e7153c32c964b7848958fce1fdc9b0c0377e59b1d28eb03a8a8d519bfad16ac7a3f1c7f46afe9d9c6a50f333d561a0e2fe9e6535f0e0529c5bb0be70603794f871775e5eba24897c602262ceee937943ee82cf890df981252e906cbbaf6d5044e"));
    check("mul-zero-one-and-square-pattern",
        a.mul(&BigUint::zero()).is_zero() && a.mul(&BigUint::one()) == a
        && big("ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff").mul(&big("ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff")) == big("fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001"));

    let (q, r) = a.divmod(&b);
    check("divmod-big", q == big("aa2fb2ef0834aecda6f6ae892a5aa73f2833c4669acef417c2fda6385d09c7e00192609c2cdb92923b50d93b12a8c532fd859b0eb63eb0f03787894a1a61da1c06d59af5a0db3167476209bd6e670d18de0a78e579407c9bb9ab6f0cc585061c0e5b6f0d09747a85708085c9b1d1bbe0c91f2b479f0ab720c1cea13892deecda") && r == big("94519052b2567598b567fb4f84b47d22491e368e22e4b217d4ecc49f398e64e8b409b0ff97f4fbdbb6c3d1039ea49e9afd921df0b24d716baca67106120c16b494519052b2567598b567fb4f84b47d22491e368e22e4b217d4ecc49f398e64e8b409b0ff97f4fbdbb6c3d1039ea49e9afd921df0b24d716baca67106120c16b4"));
    check("divmod-identity-and-rem",
        q.mul(&b).add(&r) == a && a.rem(&b) == r
        && b.divmod(&a) == (BigUint::zero(), b.clone())
        && a.divmod(&a.clone()) == (BigUint::one(), BigUint::zero()));
    // Zero divisor (fixed 26 Dec 2026): fail closed
    // (0, 0) / 0, no panic. The limbs-[0] representation
    // that the length-only requires admits cannot be
    // constructed through the public API (limbs is
    // private, constructors normalize), so it is covered
    // by normalize-on-entry in the body, not directly
    // here; from_be_bytes(&[0]) is the closest public
    // zero. Boundaries: divisor 1, self == divisor,
    // self one less than divisor.
    check("divmod-by-zero-fails-closed",
        a.divmod(&BigUint::zero()) == (BigUint::zero(), BigUint::zero())
        && a.rem(&BigUint::zero()).is_zero()
        && BigUint::zero().divmod(&BigUint::zero())
            == (BigUint::zero(), BigUint::zero())
        && a.divmod(&BigUint::from_be_bytes(&[0]))
            == (BigUint::zero(), BigUint::zero()));
    check("divmod-boundaries",
        a.divmod(&BigUint::one()) == (a.clone(), BigUint::zero())
        && a.divmod(&a.clone()) == (BigUint::one(), BigUint::zero())
        && BigUint::from_u32(4).divmod(&BigUint::from_u32(5))
            == (BigUint::zero(), BigUint::from_u32(4))
        && BigUint::from_u32(5).divmod(&BigUint::from_u32(5))
            == (BigUint::one(), BigUint::zero())
        && BigUint::from_u32(6).divmod(&BigUint::from_u32(5))
            == (BigUint::one(), BigUint::one()));

    // The source's own in-kernel vector (testing/mod.rs).
    check("modpow-source-vector-2-10-1000",
        BigUint::from_u32(2).modpow(&BigUint::from_u32(10),
            &BigUint::from_u32(1000)) == BigUint::from_u32(24));
    check("modpow-2048-rsa-shaped",
        a.modpow(&BigUint::from_u32(65537), &big("9b384cdaac0821e872c9b1df984befe672a56d86044208aaafac54d80bfacd58f86ab50fe3f21790359e74427a8eb1c8327ac487ab4e67874fe014eb3d34dade3bc07bbc77ba4e046262c2b532a3c684eaf42dbae34d4ef3f6b46ff22eb099d23c2d27a5c8c1d3fb64f4eac417f3821e9269603ae7263965f43e4cdf42cbbb5acef7562b7035e7a60d9be9908f25d3251ae9b4516f1845b0e0a0d9b5e470945e291b8e1c4c25d86a55dda198113c0fc81e2fbf2742a8f1383689b05c1f431ec4b5768e4966057840cffe677c5faf14a12dae14b93ef6a6b5636c1b0b09cbe5d9ed950482427ed2189023d45bd363469e0f0106b561190a4d2508f5d23df2d09f"))
            == big("1e6b178db8a31355fae7e6625f5b29b4296760099716e5dcd64cd23217be53683593e70770be31ec6587a17bdab9be77dc968a861ce4ce1be9c1932cc7ee1086740df6e179b2091a4c39bde16dd1d6cf13ec8cacecbd2cd80dbc21943a3099e26d2d9058d1090f744db2274174c659e12d57ddb2d104e281b7f31b20fe258f7d948ddfea595a0968b5c15a987597e6c59279054473fd2cd60d70f59729275c27a8af163d31812ed65c53eeaa558ea7ca4cfd875f5115a43afc4de84b5e4b7781f6d6fe5941e586de4ade62a1715fc847c23d6a615b321609eacee73cc25f6e1b8a7234c0a5d38c1ef93a29f82d13e24af33581bd7b9479f621b3a9e476d41157"));
    check("modpow-python-vector",
        BigUint::from_u32(123456789).modpow(&big("3ade68b1"), &big("0c9f2c9cd04674edea40000039"))
            == big("02d2c2578c71e1189e10ff9b7a"));
    check("modpow-edges",
        a.modpow(&BigUint::zero(), &BigUint::one()).is_zero()
        && BigUint::zero().modpow(&BigUint::zero(),
            &BigUint::from_u32(7)) == BigUint::one()
        && a.modpow(&BigUint::zero(), &b) == BigUint::one()
        && BigUint::zero().modpow(&BigUint::from_u32(5), &b).is_zero()
        && big("010000000000000000").modpow(&BigUint::one(), &b)
            == big("010000000000000000").rem(&b));
    // Zero modulus: fail closed with zero, no panic
    // (was an assert). Modulus 1 boundary stays zero.
    check("modpow-zero-modulus-fails-closed",
        a.modpow(&BigUint::one(), &BigUint::zero()).is_zero()
        && a.modpow(&BigUint::zero(), &BigUint::zero()).is_zero()
        && BigUint::zero().modpow(&BigUint::zero(), &BigUint::zero()).is_zero()
        && a.modpow(&BigUint::one(), &BigUint::one()).is_zero()
        && a.modpow(&BigUint::one(), &BigUint::from_u32(2)).is_zero()
        && b.modpow(&BigUint::one(), &BigUint::from_u32(2)) == BigUint::one());

    println!("{pass} passed");
}
