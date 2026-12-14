use super::*;
#[path = "../../src/signers.rs"]
mod signers;
use ckb_testtool::ckb_types::core::ScriptHashType;
use signers::{Key, signer};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
enum Change {
    Signed,
    InvalidSignature,
    OtherBackend,
    OtherKeyHash,
    BadHeader,
    Unsigned,
    Extra,
    MissingLock,
    NoDelegate,
    WrongVariant,
    Short,
}

fn digest(personal: &[u8], data: &[u8]) -> [u8; 32] {
    blake2b_simd::Params::new().hash_length(32).personal(personal).hash(data).as_bytes().try_into().unwrap()
}

fn run(program: &[u8], verifier: Option<&[u8]>, change: Change, flag: u8, key: &Key) -> Value {
    let pk = &key.public;
    let falcon = flag >= 126;
    use Change::*;
    let mut ctx = Context::new_with_deterministic_rng();
    let code = ctx.deploy_cell(Bytes::copy_from_slice(program));
    let mut builder = TransactionBuilder::default().cell_dep(packed::CellDep::new_builder().out_point(code.clone()).build());
    if let Some(data) = verifier.filter(|_| change != NoDelegate) {
        let dep = ctx.deploy_cell(Bytes::copy_from_slice(data));
        builder = builder.cell_dep(packed::CellDep::new_builder().out_point(dep).build());
    }
    let mut args = vec![128, 1, 1, 1, flag];
    args.extend(digest(if falcon { b"ckb-falcon-sct" } else { b"ckb-mldsa-sct" }, pk));
    if change == BadHeader {
        args[0] = 0;
    }
    if change == WrongVariant {
        args[4] = if flag == 120 { 122 } else { 120 };
    }
    if change == OtherKeyHash {
        *args.last_mut().unwrap() ^= 1;
    }
    let lock = ctx.build_script_with_hash_type(&code, ScriptHashType::Data2, Bytes::from(args)).unwrap();
    let input = packed::CellOutput::new_builder().lock(lock.clone()).capacity(50_000_000_000u64).build();
    let prev = packed::OutPoint::new_builder().tx_hash([0x21u8; 32].pack()).build();
    let data = Bytes::from_static(b"post-quantum fixture");
    ctx.create_cell_with_out_point(prev.clone(), input.clone(), data.clone());
    let raw = builder
        .input(packed::CellInput::new_builder().previous_output(prev).build())
        .output(input.clone())
        .output_data(data.pack())
        .build();

    // One input, absent input_type and output_type, no other witnesses.
    let mut transcript = raw.hash().as_slice().to_vec();
    transcript.extend(input.as_slice());
    transcript.extend((data.len() as u32).to_le_bytes());
    transcript.extend(&data);
    transcript.extend([0u8; 8]);
    let message = digest(if falcon { b"ckb-falcon-msg" } else { b"ckb-mldsa-msg" }, &transcript);
    let mut sig = (key.sign)(&message);
    if change == InvalidSignature {
        sig[0] ^= 1;
    }
    let mut bytes = vec![if change == Unsigned { flag } else { flag + 1 }];
    bytes.extend(pk);
    bytes.extend(sig);
    if change == Short {
        bytes.pop();
    }
    if change == Extra {
        bytes.push(0);
    }
    let witness = packed::WitnessArgs::new_builder().lock((change != MissingLock).then(|| Bytes::from(bytes)).pack()).build();
    let tx = raw.as_advanced_builder().witness(witness.as_bytes().pack()).build();
    let limit = 3_500_000_000;
    let result = ctx.verify_tx(&tx, limit);
    let group = cost_trace::measure(&ctx, &tx, &lock, ScriptGroupType::Lock, limit);
    assert_eq!(group.status, "measured", "{:?}", group.unavailable_reason);
    let accept = matches!(change, Signed);
    assert_eq!(result.is_ok(), accept, "{change:?}: {result:?}");
    assert_eq!(group.exit_code == Some(0), accept);
    let delegated = verifier.is_some() && (accept || matches!(change, InvalidSignature | OtherKeyHash | OtherBackend));
    assert_eq!(group.vms.len(), if delegated { 2 } else { 1 });
    let mut generations = vec![];
    for (i, vm) in group.vms.iter().enumerate() {
        let elf = if i == 0 { program } else { verifier.unwrap() };
        assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(elf)));
        assert_eq!(vm.generation, i as u64);
        generations.push(json!({"generation":i,"sha256":vm.program_sha256,"elf_bytes":elf.len(),
            "code_cell_shannons":(elf.len() as u64+61)*100_000_000,"stack_bytes":vm.observed_stack_bytes,"touched_bytes":vm.touched_guest_page_bytes}));
    }
    json!({"exit":group.exit_code,"group_cycles":group.authoritative_cycles,"generations":generations,
        "signing_digest":hex::encode(message),"script_hash":hex::encode(lock.calc_script_hash().as_slice()),
        "witness_digest":hex::encode(Sha256::digest(tx.data().witnesses().as_slice())),"tx_bytes":tx.data().as_slice().len()})
}

macro_rules! variant {
    ($test:ident, $flag:expr, $suffix:expr, $other:expr) => {
        #[test]
        fn $test() {
            replay($suffix, $flag, $other);
        }
    };
}
variant!(signed_lock_replay, 122, "", Some("F65"));
variant!(signed_lock_replay_44, 120, "44", Some("F44"));
variant!(signed_lock_replay_87, 124, "87", Some("F87"));
variant!(signed_lock_replay_fips44, 120, "F44", Some("44"));
variant!(signed_lock_replay_fips65, 122, "F65", Some(""));
variant!(signed_lock_replay_fips87, 124, "F87", Some("87"));
variant!(signed_lock_replay_falcon512, 126, "512", None);
variant!(signed_lock_replay_falcon1024, 128, "1024", None);

fn replay(suffix: &str, flag: u8, other: Option<&str>) {
    use Change::*;
    // Public deterministic fixtures. Never use for real funds.
    let key = signer(suffix, [0x29; 32]);
    let alternate = other.map(|s| signer(s, [0x29; 32]));
    if let Some(second) = &alternate {
        assert_eq!(key.public, second.public);
    }
    let built = cellscript::compile_path_with_executable_surface_policy(
        format!("policy{suffix}").as_str(),
        cellscript::CompileOptions {
            target: Some("riscv64-elf".into()),
            target_profile: Some("ckb".into()),
            ..Default::default()
        },
        Some(cellscript::CompileEntryScope::Lock("unlock".into())),
        cellscript::ExecutableSurfacePolicy::DenyFailClosed,
    )
    .unwrap();
    built.validate().unwrap();
    let translated = cellscript::strip_vm_abi_trailer(&built.artifact_bytes);
    let original = std::fs::read(format!("target/upstream{suffix}.elf")).unwrap();
    let runtime = serde_json::to_value(&built.metadata.runtime).unwrap();
    let verifier = &runtime["trusted_external_verifiers"][0];
    assert_eq!(verifier["code_hash"], hex::encode(ckb_testtool::ckb_hash::blake2b_256(&original)));
    assert_eq!(verifier["compiler_proves_internal_semantics"], false);
    let mut rows = vec![];
    for (change, exit) in [
        (Signed, 0),
        (InvalidSignature, 46),
        (OtherKeyHash, 45),
        (BadHeader, 44),
        (WrongVariant, 40),
        (Unsigned, 43),
        (Short, 43),
        (Extra, 43),
        (MissingLock, 43),
    ]
    .into_iter()
    .chain(other.map(|_| (OtherBackend, 46)))
    {
        let key = if change == OtherBackend { alternate.as_ref().unwrap() } else { &key };
        eprintln!("{change:?} original");
        let a = run(&original, None, change, flag, key);
        assert_eq!(a["exit"], exit, "{change:?}");
        eprintln!("{change:?} translated");
        let b = run(translated, Some(&original), change, flag, key);
        assert_eq!(b["exit"], exit, "{change:?}");
        assert_eq!(a["tx_bytes"].as_u64().unwrap() + 37, b["tx_bytes"]);
        assert_ne!(a["signing_digest"], b["signing_digest"]);
        rows.push(json!({"case":change,"upstream":a,"cellscript":b}));
    }
    let missing = run(translated, Some(&original), NoDelegate, flag, &key);
    let data = json!({"pairs":rows,"missing_delegate":missing});
    std::fs::write(format!("target/policy{suffix}.json"), serde_json::to_string_pretty(&data).unwrap() + "\n").unwrap();
    let recorded = std::fs::read_to_string(format!("docs/policy{suffix}.json")).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&recorded).unwrap(), data);
}
