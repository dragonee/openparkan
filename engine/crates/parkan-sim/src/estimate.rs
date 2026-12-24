//! The processor's estimate of a reciprocal square root, which the game leaves as it comes where
//! `g_FastProc`'s slot `+0x34` makes a vector unit (docs/11, "The disc's plane is off by the
//! normalise's error").
//!
//! `Ngi32.dll` fills that slot, on a processor with SSE, with `0x1001d7b0` or `0x1001d7f0`: the
//! three squares summed, held to `0x02200000` from below, `rsqrtss`, and the vector times what it
//! answers. Slot `+0x30`'s builds go on to a Newton step; these do not. So the vector comes out up
//! to 1.5 / 4096 longer or shorter than 1, by its square alone.
//!
//! **What `rsqrtss` answers is the processor's own**: the instruction promises that error and no
//! more, and Intel's and AMD's differ. This is AMD's, as the recording of *The Epilogue* has it: the
//! ground its lamp leaves dark is the face AMD's estimate sinks the disc under, where Intel's would
//! lift it there and sink others the recording has lit. It takes the exponent's
//! parity and the mantissa's top 12 bits, and answers 12 bits: an entry is a coarse part, of the
//! top 8 of the 12, less a fine one, of the top 4 and the last 4. That was found by splitting two
//! published dumps of the instruction, of a Zen 2 and of a Zen 4, which agree on all 8192 entries.

use glam::Vec3;

/// The coarse parts for an odd biased exponent, a mantissa of 1 to 2: three hexadecimal digits each.
const ODD_COARSE: [&[u8; 48]; 16] = [
    b"ffffeffdffd0fc0fb0fa1f92f82f73f64f55f46f37f28f1a",
    b"f0befceeeedfed1ec3eb5ea7e99e8be7de6fe61e54e46e39",
    b"e2be1ee10e03df6de9ddcdcfdc2db5da9d9cd8fd83d76d6a",
    b"d5dd51d44d38d2cd20d14d08cfccf0ce5cd9ccdcc2cb6cab",
    b"c9ec93c88c7cc71c66c5bc50c45c3ac2fc24c19c0ec04bf9",
    b"beebe4bd9bcfbc4bbabafba5b9bb91b86b7cb72b68b5eb54",
    b"b4ab40b36b2cb22b19b0fb05afcaf2ae9adfad6accac3aba",
    b"ab0aa7a9ea94a8ba82a79a70a67a5ea55a4ca43a3ba32a29",
    b"a21a18a0fa079fe9f69ed9e59dc9d49cb9c39bb9b29aa9a2",
    b"99999198998197997196996195995194994193993292a922",
    b"91a91290b9038fb8f48ec8e58dd8d68ce8c78bf8b88b18a9",
    b"8a289b89488d88587e87787086986285b85484d84683f838",
    b"83082982281c81580e8078007fa7f37ec7e67df7d87d27cb",
    b"7c57be7b87b17ab7a479e79779178b78477e77877176b765",
    b"75e75875274c74674073a73372d72772171b71570f709703",
    b"6fd6f76f16eb6e56e06da6d46ce6c86c36bd6b76b16ac6a6",
];

/// What each of the last four bits takes off, a digit each, a row for the top four.
const ODD_FINE: [&[u8; 16]; 16] = [
    b"01234567789abcde",
    b"01233456789aabcd",
    b"012234566789abbc",
    b"0122344567789aab",
    b"001223455677899a",
    b"011233455667889a",
    b"0012233445667889",
    b"0011223445566788",
    b"0112233445566778",
    b"0011223344556677",
    b"0011223334455667",
    b"0112223344556667",
    b"0011122333445566",
    b"0011222334445556",
    b"0011122333445556",
    b"0001112233344455",
];

/// The coarse parts for an even biased exponent, 2 to 4.
const EVEN_COARSE: [&[u8; 48]; 16] = [
    b"6a069568a67e67366965e65364863d63362861d6136085fe",
    b"5f35e95df5d45ca5c05b65ac5a259958f58557b57256855f",
    b"55554b54253952f52651d51450b5024f94f04e74de4d54cc",
    b"4c34bb4b24a94a149849048747f47746e46645e45544d445",
    b"43d43542d42541d41540d4053fd3f53ee3e63de3d73cf3c8",
    b"3c03b93b13aa3a239b39438c38537e37736f36836135a353",
    b"34c34533e33733032932231b31530e3073002fa2f32ec2e6",
    b"2df2d92d22cc2c52bf2b82b22ac2a529f29929228c286280",
    b"27927326d26726125b25524f24924323d23723122b225220",
    b"21a21420e2092031fd1f71f21ec1e71e11db1d61d01cb1c5",
    b"1c01bb1b51b01aa1a51a019a19519018a18518017b176170",
    b"16b16616115c15715214d14814313e13913412f12a125120",
    b"11a11611110c1071020fd0f90f40ef0ea0e60e10dc0d80d3",
    b"0ce0ca0c50c10bc0b70b30ae0aa0a50a109c09809308f08b",
    b"08608207d07907507006c06806305f05b05705204e04a046",
    b"04103d03903503102d02902402001c01801401000c008004",
];

/// And its fine ones.
const EVEN_FINE: [&[u8; 16]; 16] = [
    b"011233455677899a",
    b"0012233455677899",
    b"0012233445667788",
    b"0012233445566778",
    b"0011223344556677",
    b"0111223344556667",
    b"0011222334455566",
    b"0011222334445566",
    b"0001122233344555",
    b"0011122233344455",
    b"0011122233344455",
    b"0111222333444455",
    b"0001112222333444",
    b"0001112222333444",
    b"0011112222333344",
    b"0011112222333344",
];

/// The least square the slot takes the root of (`Ngi32.dll:0x10037214`).
const LEAST_SQUARE: f32 = f32::from_bits(0x0220_0000);

fn digit(c: u8) -> u32 {
    char::from(c).to_digit(16).expect("the tables are hexadecimal")
}

/// `rsqrtss` of a positive, finite, normal `x`, as AMD's processors answer it.
pub fn rsqrt(x: f32) -> f32 {
    let bits = x.to_bits();
    let exponent = bits >> 23;
    let index = (bits & 0x007f_ffff) >> 11;
    let (top, middle, last) = ((index >> 8) as usize, (index >> 4 & 15) as usize, (index & 15) as usize);
    let (coarse, fine) =
        if exponent & 1 == 1 { (&ODD_COARSE, &ODD_FINE) } else { (&EVEN_COARSE, &EVEN_FINE) };
    let entry = coarse[top][3 * middle..3 * middle + 3].iter().fold(0, |n, &c| n << 4 | digit(c));
    let mantissa = entry - digit(fine[top][last]);
    // 126 less half the exponent past 127, rounded down.
    let half = (exponent as i32 - 127) >> 1;
    f32::from_bits(((126 - half) as u32) << 23 | mantissa << 11)
}

/// `v` made unit as slot `+0x34` makes it: times the estimate, with nothing done about its error.
pub fn normalize(v: Vec3) -> Vec3 {
    let square = (v.z * v.z + v.x * v.x) + v.y * v.y;
    v * rsqrt(square.max(LEAST_SQUARE))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dumps' own first entries and three between: 1 and 2 come out short, and so does 3.
    #[test]
    fn the_estimate_is_the_processors() {
        for (x, bits) in [
            (1.0f32, 0x3f7f_f800),
            (2.0, 0x3f35_0000),
            (3.0, 0x3f13_c800),
            (4.0, 0x3eff_f800),
            (0.25, 0x3fff_f800),
        ] {
            assert_eq!(rsqrt(x).to_bits(), bits, "{x}: {:08x}", rsqrt(x).to_bits());
        }
    }

    /// It keeps the instruction's promise, 1.5 / 4096 of the root, over both octaves and far from
    /// them.
    #[test]
    fn the_estimate_is_within_what_the_instruction_promises() {
        for step in 0..8192u32 {
            for exponent in [3, 127, 147, 220] {
                let x = f32::from_bits((exponent + (step >> 12)) << 23 | (step & 4095) << 11 | 0x3ff);
                let error = f64::from(rsqrt(x)) * f64::from(x).sqrt() - 1.0;
                assert!(error.abs() <= 1.5 / 4096.0, "{x}: {error}");
            }
        }
    }

    /// A vector is left up to that much off unit, and one of no length as it is.
    #[test]
    fn a_vector_is_left_a_little_off_unit() {
        // The cross of FINAL's landscape face 1699, whose lamp's disc sinks under it.
        let n = normalize(Vec3::new(0.0, 0.0, 1261.5475));
        assert!((n.z - 1.0 - 8.1e-5).abs() < 2e-6, "{}", n.z - 1.0);
        assert_eq!(normalize(Vec3::ZERO), Vec3::ZERO);
    }
}
