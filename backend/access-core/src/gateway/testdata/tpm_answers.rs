//! What the same TPM answered: a credential for its attestation key, and a
//! `tpm2_quote -l sha256:4,11,15 -q 00112233…eeff` after extending PCR 15
//! with sha256("hello"). Public values only.

use alloc::vec::Vec;

/// One of the values, by what it is.
#[derive(Debug, Clone, Copy)]
pub(crate) enum TpmAnswers {
    AkName,
    CredentialFile,
    Attest,
    Sig,
    PcrValues,
    Qualifying,
}

impl TpmAnswers {
    pub(crate) fn bytes(self) -> Vec<u8> {
        hex::decode(self.hex()).unwrap()
    }

    pub(crate) const fn hex(self) -> &'static str {
        match self {
            TpmAnswers::AkName => "000bb1f1440b83198c2c350cc2141554488ced6ec914b0116453c5fc7b306a70e7f1",
            TpmAnswers::CredentialFile => "badcc0de0000000100440020f527c84e897e785a727e16993fc5ff7aabe38a7880fdd71156215b87db11e7b6186a7892941e8ef2099463a316053a63638a645ad419c35b8f6397071f05848120be0100a4aa3bd9348a1b5a2b7700dbd0da2d0635c4506c18ddda8393186cf7b2db71d6389c4b74efaed0b7f6bfd5671bbe4df81754a641b4564443ce254d536e9d034abbc51a53cac84e0ff1105e17bbe867cde3bb0f272b5b526babeb2f2ddd3e9a7defcac70b76fb1c30b6d16bb3f6e6e5e4e1b1ee7edf2b843170368f95aca0b3d2528053441f4cf97334633458879d05594d0b97bf5e4e9a81f47fd1ba57aaf9b7e8f5f7156342121c89c021aff7ff3f2d31d1f3f011a7d217822a38d7060834ba453a026be80b1ff639d4f2d806b5d938c669d02ed50575c3782ad29bd7da179aeb9e80cb8a32f768747ad500ab2dcf66dd6315a04abf3666954962a37bf86900",
            TpmAnswers::Attest => "ff54434780180022000b78b1ea4a9ee3ce8acb392f20da87a11788a11aeb6592a594298aa1f0abb2ca5f002000112233445566778899aabbccddeeff00112233445566778899aabbccddeeff0000000000000358000000010000000001202401250012000000000001000b0310880000201efb4cb68f1f1eaf554fc90d45fbb5b567461716e2ff2ff094fc38e4099fd213",
            TpmAnswers::Sig => "0018000b0020b77c4e6134f4ace121dd712cdebf919aa94877413ba5eb5bf08d5631b4a8b81a0020e63e76eaedb27d12dc1423a2abe69537b435fd253b29e1f2e0d3cc639f398f4a",
            TpmAnswers::PcrValues => "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000009851312028952521510e8eaab5be94e7dc24b5fc292b2e9781173cf11ffa9878",
            TpmAnswers::Qualifying => "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff",
        }
    }
}
