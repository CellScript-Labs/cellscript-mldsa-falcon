//! One node run per upstream verifier family. Each of the three groups
//! has an independent key, even when a profile is used twice.
use super::*;

pub const BAD_SIGNATURE: i64 = 46;
pub const BAD_FORMAT: i64 = 43;
pub const TRIALS: [Family; 3] = [Family::RustCrypto, Family::Fips204, Family::Falcon];

#[derive(Clone, Copy, PartialEq)]
pub enum Family {
    RustCrypto,
    Fips204,
    Falcon,
}

impl Family {
    pub fn receipt(self) -> &'static str {
        match self {
            Self::RustCrypto => "signed.json",
            Self::Fips204 => "signed-fips204.json",
            Self::Falcon => "signed-falcon.json",
        }
    }
    pub fn suffixes(self) -> &'static [&'static str] {
        match self {
            Self::RustCrypto => &["44", "", "87"],
            Self::Fips204 => &["F44", "F65", "F87"],
            Self::Falcon => &["512", "1024"],
        }
    }
    pub fn paths(self) -> Vec<String> {
        ["target/upstream", "target/artifacts/policy"]
            .iter()
            .flat_map(|base| self.suffixes().iter().map(move |v| format!("{base}{v}.elf")))
            .collect()
    }
    pub fn index(self, group: usize, translated: bool) -> usize {
        let n = self.suffixes().len();
        group % n + if translated { n } else { 0 }
    }
    fn flag(self, group: usize) -> u8 {
        if self == Self::Falcon { [126, 128, 126][group] } else { [120, 122, 124][group] }
    }
    pub fn domain(self) -> &'static [u8] {
        if self == Self::Falcon { b"ckb-falcon-msg" } else { b"ckb-mldsa-msg" }
    }
    pub fn arguments(self, group: usize, public: &[Vec<u8>]) -> Vec<u8> {
        let mut args = vec![128, 1, 1, 1, self.flag(group)];
        args.extend(digest(if self == Self::Falcon { b"ckb-falcon-sct" } else { b"ckb-mldsa-sct" }, &public[group]));
        args
    }
    pub fn keys(self) -> Result<Vec<Key>> {
        (0..3)
            .map(|i| {
                let mut seed = [0; 32];
                getrandom::fill(&mut seed)?;
                Ok(signers::signer(self.suffixes()[self.index(i, false)], seed))
            })
            .collect()
    }
    pub fn sign(self, group: usize, keys: &[Key], msg: &[u8]) -> Vec<u8> {
        let mut bytes = vec![self.flag(group) + 1];
        bytes.extend(&keys[group].public);
        bytes.extend((keys[group].sign)(msg));
        bytes
    }

    #[cfg(test)]
    pub fn verify(self, group: usize, public: &[Vec<u8>], msg: &[u8], lock: &[u8]) -> Result<()> {
        use fips204::{
            ml_dsa_44, ml_dsa_65, ml_dsa_87,
            traits::{SerDes, Verifier},
        };
        use fn_dsa_vrfy::{DOMAIN_NONE, HASH_ID_RAW, VerifyingKey as _, VerifyingKeyStandard};
        use ml_dsa::{EncodedVerifyingKey, MlDsa44, MlDsa65, MlDsa87, Signature, VerifyingKey};
        let key = &public[group];
        ensure!(lock.first() == Some(&(self.flag(group) + 1)) && lock.get(1..1 + key.len()) == Some(key.as_slice()));
        let signature = &lock[1 + key.len()..];
        macro_rules! rust_crypto {
            ($p:ty) => {{
                let encoded = EncodedVerifyingKey::<$p>::try_from(key.as_slice()).map_err(|_| anyhow::anyhow!("public key"))?;
                let vk = VerifyingKey::<$p>::decode(&encoded);
                let sig = Signature::<$p>::try_from(signature).map_err(|_| anyhow::anyhow!("signature"))?;
                ensure!(vk.verify_with_context(msg, signers::DOMAIN, &sig));
            }};
        }
        macro_rules! fips {
            ($p:ident) => {{
                let vk = $p::PublicKey::try_from_bytes(key.as_slice().try_into()?).map_err(anyhow::Error::msg)?;
                ensure!(vk.verify(&signers::framed(msg), signature.try_into()?, &[]));
            }};
        }
        match self.suffixes()[self.index(group, false)] {
            "44" => rust_crypto!(MlDsa44),
            "" => rust_crypto!(MlDsa65),
            "87" => rust_crypto!(MlDsa87),
            "F44" => fips!(ml_dsa_44),
            "F65" => fips!(ml_dsa_65),
            "F87" => fips!(ml_dsa_87),
            "512" | "1024" => {
                let vk = VerifyingKeyStandard::decode(key).context("Falcon public key")?;
                ensure!(vk.verify(signature, &DOMAIN_NONE, &HASH_ID_RAW, msg));
            }
            _ => bail!("unknown scheme"),
        }
        Ok(())
    }
}

pub struct Scripts {
    pub family: Family,
    pub hashes: Vec<String>,
}

impl Scripts {
    pub fn new(family: Family, files: &[Vec<u8>]) -> Self {
        Self { family, hashes: files.iter().map(|f| ckb_hash_hex(f)).collect() }
    }
    pub fn code(&self, group: usize, translated: bool) -> &str {
        &self.hashes[self.family.index(group, translated)]
    }
}
