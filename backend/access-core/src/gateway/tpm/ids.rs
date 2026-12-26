//! The numbers TPM 2.0 gives its algorithms, curves, structures and key
//! attributes, as far as a gateway's TPM may use them.

/// `TPM_ALG_ID`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Algorithm {
    Rsa = 0x0001,
    Aes = 0x0006,
    Sha256 = 0x000b,
    Null = 0x0010,
    Ecdsa = 0x0018,
    Ecc = 0x0023,
    Cfb = 0x0043,
}

impl Algorithm {
    #[must_use]
    pub const fn id(self) -> u16 {
        self as u16
    }

    /// Whether `id` names this algorithm.
    pub(super) const fn is(self, id: u16) -> bool {
        self.id() == id
    }
}

/// `TPM_ECC_CURVE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Curve {
    NistP256 = 0x0003,
}

impl Curve {
    #[must_use]
    pub const fn id(self) -> u16 {
        self as u16
    }
}

/// The words a structure starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    /// `TPM_GENERATED_VALUE`: the first word of anything the TPM itself
    /// made. A restricted signing key refuses to sign data that starts with
    /// it, which is why a quote signed by one can only have come from
    /// `TPM2_Quote`.
    Generated,
    /// The magic and then the version `tpm2_activatecredential -i` expects
    /// in front of the two blobs.
    CredentialFile,
    CredentialVersion,
}

impl Tag {
    #[must_use]
    pub const fn word(self) -> u32 {
        match self {
            Tag::Generated => 0xff54_4347,
            Tag::CredentialFile => 0xbadc_c0de,
            Tag::CredentialVersion => 1,
        }
    }

    /// `TPM_ST_ATTEST_QUOTE`, half a word.
    #[must_use]
    pub const fn attest_quote() -> u16 {
        0x8018
    }
}

/// `TPMA_OBJECT`: one bit of what a key may do and where it may live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum KeyAttribute {
    FixedTpm = 1 << 1,
    FixedParent = 1 << 4,
    SensitiveDataOrigin = 1 << 5,
    Restricted = 1 << 16,
    Decrypt = 1 << 17,
    Sign = 1 << 18,
}

impl KeyAttribute {
    #[must_use]
    pub const fn bit(self) -> u32 {
        self as u32
    }

    /// What an attestation key must be: born in this TPM, never leaving it,
    /// and restricted to signing what the TPM itself produced.
    #[must_use]
    pub const fn attestation_key() -> u32 {
        Self::FixedTpm.bit()
            | Self::FixedParent.bit()
            | Self::SensitiveDataOrigin.bit()
            | Self::Restricted.bit()
            | Self::Sign.bit()
    }
}
