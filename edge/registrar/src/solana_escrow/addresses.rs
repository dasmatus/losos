//! The addresses the program derives.

use curve25519_dalek::edwards::CompressedEdwardsY;

/// The addresses the program derives.
pub struct Addresses;

impl Addresses {
    /// Whether 32 bytes are a point on the curve, which no program address is.
    /// The runtime's own test.
    #[must_use]
    pub fn on_curve(bytes: &[u8; 32]) -> bool {
        CompressedEdwardsY(*bytes).decompress().is_some()
    }

    /// `Pubkey::find_program_address`.
    #[must_use]
    pub fn find_program_address(seeds: &[&[u8]], program: &[u8; 32]) -> ([u8; 32], u8) {
        let candidate = |bump: u8| {
            let mut h = ring::digest::Context::new(&ring::digest::SHA256);
            for s in seeds {
                h.update(s);
            }
            h.update(&[bump]);
            h.update(program);
            h.update(b"ProgramDerivedAddress");
            let mut out = [0u8; 32];
            out.copy_from_slice(h.finish().as_ref());
            out
        };
        // Bump 0 stands for the last try: all 256 on the curve is about 2^-256.
        (1..=255u8)
            .rev()
            .map(|bump| (candidate(bump), bump))
            .find(|(out, _)| !Self::on_curve(out))
            .unwrap_or_else(|| (candidate(0), 0))
    }
}
