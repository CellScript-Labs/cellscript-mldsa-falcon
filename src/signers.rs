//! Host-only fixture signers. Inputs are disposable test seeds.
//! Each backend consumes its own format, even when public keys coincide.
use fips204::{
    ml_dsa_44, ml_dsa_65, ml_dsa_87,
    traits::{KeyGen as _, SerDes, Signer as _},
};
use fn_dsa_kgen::{KeyPairGenerator, KeyPairGeneratorStandard, sign_key_size, vrfy_key_size};
use fn_dsa_sign::{DOMAIN_NONE, HASH_ID_RAW, SigningKey, SigningKeyStandard, signature_size};
use ml_dsa::{B32, KeyGen, MlDsa44, MlDsa65, MlDsa87, signature::Keypair};
use rand_chacha::{ChaCha20Rng, rand_core::SeedableRng};

pub const DOMAIN: &[u8] = b"CKB-MLDSA-LOCK";
type SignatureFn = Box<dyn Fn(&[u8]) -> Vec<u8>>;
pub struct Key {
    pub public: Vec<u8>,
    pub sign: SignatureFn,
}

pub fn framed(digest: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0, DOMAIN.len() as u8];
    bytes.extend(DOMAIN);
    bytes.extend(digest);
    bytes
}

fn falcon(logn: u32, seed: [u8; 32]) -> Key {
    let mut sk = vec![0; sign_key_size(logn)];
    let mut public = vec![0; vrfy_key_size(logn)];
    let mut rng = ChaCha20Rng::from_seed(seed);
    KeyPairGeneratorStandard::default().keygen(logn, &mut rng, &mut sk, &mut public);
    Key {
        public,
        sign: Box::new(move |msg| {
            // Deterministic experiment randomness, separated from the keygen stream.
            let bytes = blake2b_simd::Params::new().hash_length(32).key(&seed).personal(b"fixture-sign").hash(msg);
            let mut rng = ChaCha20Rng::from_seed(bytes.as_bytes().try_into().unwrap());
            let mut key = SigningKeyStandard::decode(&sk).expect("test key");
            let mut sig = vec![0; signature_size(logn)];
            key.sign(&mut rng, &DOMAIN_NONE, &HASH_ID_RAW, msg, &mut sig);
            sig
        }),
    }
}

pub fn signer(suffix: &str, seed: [u8; 32]) -> Key {
    macro_rules! rust_crypto {
        ($scheme:ty) => {{
            let key = <$scheme as KeyGen>::from_seed(&B32::from(seed));
            Key {
                public: key.verifying_key().encode().to_vec(),
                sign: Box::new(move |msg| {
                    key.signing_key().sign_deterministic(msg, DOMAIN).expect("fixture signing").encode().to_vec()
                }),
            }
        }};
    }
    macro_rules! fips {
        ($scheme:ident) => {{
            let (pk, key) = $scheme::KG::keygen_from_seed(&seed);
            Key {
                public: pk.into_bytes().to_vec(),
                sign: Box::new(move |msg| key.try_sign_with_seed(&[0; 32], &framed(msg), &[]).expect("fixture signing").to_vec()),
            }
        }};
    }
    match suffix {
        "44" => rust_crypto!(MlDsa44),
        "" => rust_crypto!(MlDsa65),
        "87" => rust_crypto!(MlDsa87),
        "F44" => fips!(ml_dsa_44),
        "F65" => fips!(ml_dsa_65),
        "F87" => fips!(ml_dsa_87),
        "512" => falcon(9, seed),
        "1024" => falcon(10, seed),
        _ => panic!("unknown profile {suffix}"),
    }
}
