//! Record the bytes actually returned by the pinned CKB VM syscalls.
use super::*;
use cellscript_artifact_checker::{
    code_origin::SuppliedInputCell,
    transcript::resolved::{Frame, Profile, Source, Update, review},
};
use ckb_testtool::{
    ckb_chain_spec::consensus::ConsensusBuilder,
    ckb_script::{
        ROOT_VM_ID, ScriptGroupType, TransactionScriptsVerifier, TxVerifyEnv, generate_ckb_syscalls,
        types::{DebugPrinter, Machine, SgData, VmContext, VmId},
    },
    ckb_types::core::{
        DepType, HeaderBuilder,
        cell::{CellMeta, CellMetaBuilder, ResolvedTransaction},
        hardfork::{CKB2021, CKB2023, HardForks},
    },
};
use ckb_vm::{
    CoreMachine, DefaultMachineRunner, Error, Memory, Syscalls,
    registers::{A0, A1, A2, A3, A4, A5, A7},
};
use std::io::Write;
use std::sync::{Arc, Mutex};

type Core = <Machine as DefaultMachineRunner>::Inner;
type Hooks = Vec<Box<dyn Syscalls<Core>>>;
type Journal = Arc<Mutex<Vec<Observation>>>;

#[derive(Debug, Clone)]
enum Observation {
    Debug,
    Read {
        call: u64,
        offset: u64,
        index: u64,
        source: u64,
        field: u64,
        requested: u64,
        returned: u64,
        status: u64,
        data: Vec<u8>,
    },
    Exec {
        index: u64,
        source: u64,
        place: u64,
        bounds: u64,
        argc: u64,
        arg: Vec<u8>,
    },
}
struct Monitor {
    inner: Hooks,
    journal: Journal,
}

fn syscalls(id: &VmId, data: &SgData<Vm>, context: &VmContext<Vm>, journal: &Journal) -> Hooks {
    assert_eq!(*id, ROOT_VM_ID);
    let printer: DebugPrinter = Arc::new(|_, _| {});
    let inner = generate_ckb_syscalls(id, data, context, &printer);
    vec![Box::new(Monitor { inner, journal: journal.clone() })]
}

impl Syscalls<Core> for Monitor {
    fn initialize(&mut self, vm: &mut Core) -> Result<(), Error> {
        for hook in &mut self.inner {
            hook.initialize(vm)?;
        }
        Ok(())
    }
    fn ecall(&mut self, vm: &mut Core) -> Result<bool, Error> {
        let r = vm.registers();
        let [dst, len, offset, index, source, field, call] = [r[A0], r[A1], r[A2], r[A3], r[A4], r[A5], r[A7]];
        let read = matches!(call, 2052 | 2061 | 2062 | 2071 | 2074 | 2081 | 2092);
        let requested = if read { vm.memory_mut().load64(&len)? } else { 0 };
        let mut arg = vec![];
        if call == 2043 && source == 1 {
            let ptr = vm.memory_mut().load64(&field)?;
            arg = vm.memory_mut().load_bytes(ptr, 2)?.to_vec();
        }
        for hook in &mut self.inner {
            match hook.ecall(vm) {
                Ok(false) => continue,
                Err(Error::Yield) if call == 2043 => {
                    self.journal.lock().unwrap().push(Observation::Exec {
                        index: dst,
                        source: len,
                        place: offset,
                        bounds: index,
                        argc: source,
                        arg,
                    });
                    return Err(Error::Yield);
                }
                Ok(true) if call == 2177 => {
                    self.journal.lock().unwrap().push(Observation::Debug);
                    return Ok(true);
                }
                Ok(true) if read => {
                    let status = vm.registers()[A0];
                    let returned = vm.memory_mut().load64(&len)?;
                    let copied = if status == 0 { requested.min(returned) } else { 0 };
                    let data = if copied == 0 { vec![] } else { vm.memory_mut().load_bytes(dst, copied)?.to_vec() };
                    let (index, source) = if matches!(call, 2052 | 2061 | 2062) { (0, 0) } else { (index, source) };
                    let field = if call == 2081 { field } else { 0 };
                    self.journal.lock().unwrap().push(Observation::Read {
                        call,
                        offset,
                        index,
                        source,
                        field,
                        requested,
                        returned,
                        status,
                        data,
                    });
                    return Ok(true);
                }
                other => panic!("unexpected syscall {call}: {other:?}"),
            }
        }
        Ok(false)
    }
}

// Rebuild the signing authority from the seal delivered to the verifier.
// Its commitment is checked against the resolved Lock, independently of MessageAll.
fn authority(domain: &[u8], script: &packed::Script, head: &packed::WitnessArgs) -> Result<(&'static str, String)> {
    let seal = head.lock().to_opt().context("no seal")?.raw_data();
    let args = script.args().raw_data();
    if domain == b"ckb-sphincs+-msg" {
        let mut policy = seal.get(..4).context("short SLH header")?.to_vec();
        ensure!(policy[0] == 128 && policy[2] > 0 && policy[1] <= policy[2] && policy[2] <= policy[3]);
        let mut offset = 4;
        let mut signed = 0;
        for i in 0..policy[3] {
            let record = seal.get(offset..offset + 33).context("short SLH key")?;
            ensure!(matches!(record[0], 98 | 99 | 110 | 111));
            policy.push(record[0] & !1);
            policy.extend_from_slice(&record[1..]);
            let present = record[0] & 1;
            ensure!(i >= policy[1] || present == 1);
            signed += present;
            offset += 33 + 7856 * usize::from(present);
        }
        ensure!(signed == policy[2] && seal.len() == offset);
        let commitment = digest(b"ckb-sphincs+-sct", &policy);
        ensure!(args.as_ref() == commitment);
        return Ok(("ckb-sphincs+-sct", hex0x(&commitment)));
    }
    let (personal, width) = match (domain, seal.first()) {
        (b"ckb-mldsa-msg", Some(121)) => ("ckb-mldsa-sct", 1312),
        (b"ckb-mldsa-msg", Some(123)) => ("ckb-mldsa-sct", 1952),
        (b"ckb-mldsa-msg", Some(125)) => ("ckb-mldsa-sct", 2592),
        (b"ckb-falcon-msg", Some(127)) => ("ckb-falcon-sct", 897),
        (b"ckb-falcon-msg", Some(129)) => ("ckb-falcon-sct", 1793),
        _ => bail!("unexpected verifier parameter"),
    };
    let commitment = digest(personal.as_bytes(), seal.get(1..=width).context("short key")?);
    ensure!(args.starts_with(&[128, 1, 1, 1, seal[0] - 1]) && args[5..] == commitment);
    Ok((personal, hex0x(&commitment)))
}

// Only the three pinned ELFs and their bounded disposable-chain fixtures are in scope.
const GROUP: u64 = (1 << 56) | 1;
const INPUT: u64 = 1;
const DEP: u64 = 3;
const BUFFER: usize = 32768;

fn hash(bytes: &[u8]) -> [u8; 32] {
    digest(b"ckb-default-hash", bytes)
}

struct Cursor<'a> {
    rows: std::slice::Iter<'a, Observation>,
    stream: Vec<u8>,
    updates: Vec<Update>,
}

impl<'a> Cursor<'a> {
    // Ignore unused registers. For a short buffer CKB reports the *remaining*
    // length. Missing index leaves the length word untouched and returns 1.
    fn read(
        &mut self,
        key: (u64, u64, usize, u64),
        offset: usize,
        capacity: usize,
        expected: Option<&[u8]>,
    ) -> Result<&'a [u8]> {
        let Some(Observation::Read { call, source, index, field, offset: at, requested, returned, status, data }) =
            self.rows.next()
        else {
            bail!("expected read {key:?}")
        };
        ensure!((*call, *source, *index as usize, *field) == key, "wrong coordinate for {key:?}");
        ensure!((*at, *requested) == (offset as u64, capacity as u64), "wrong bounds for {key:?}");
        if let Some(raw) = expected {
            let suffix = raw.get(offset..).context("offset outside field")?;
            ensure!(
                *status == 0 && *returned == suffix.len() as u64 && data == &suffix[..suffix.len().min(capacity)],
                "wrong bytes or length for {key:?}"
            );
        } else {
            ensure!(*status == 1 && *returned == *requested && data.is_empty(), "missing end of source");
        }
        Ok(data)
    }
    fn witness(&mut self, head: &[u8], offset: usize, size: usize) -> Result<&'a [u8]> {
        self.read((2074, GROUP, 0, 0), offset, size, Some(head))
    }
    fn header(&mut self, head: &[u8]) -> Result<()> {
        for (offset, size) in [(0, 0), (0, 16), (16, 4)] {
            self.witness(head, offset, size)?;
        }
        Ok(())
    }

    fn policy_prefix(&mut self, lock: &[u8], head: &[u8], slh: bool) -> Result<()> {
        self.read((2081, GROUP, 0, 2), 0, if slh { 0 } else { 256 }, Some(lock))?;
        self.witness(head, 0, 0)?;
        self.witness(head, 8, 256)?;
        if slh {
            self.witness(head, 4, 256)?;
        }
        Ok(())
    }
    fn policy(&mut self, lock: &[u8], head: &[u8], slh: bool, deps: &[CellMeta], position: usize) -> Result<()> {
        self.policy_prefix(lock, head, slh)?;
        self.header(head)?;
        self.header(head)?;
        self.witness(head, 20, 1)?;
        if slh {
            for off in 21..24 {
                self.header(head)?;
                self.witness(head, off, 1)?;
            }
            let mut off = 24;
            for _ in 0..head[23] {
                self.header(head)?;
                let flag = self.witness(head, off, 1)?[0];
                ensure!(matches!(flag, 98 | 99 | 110 | 111));
                off += 33 + if flag & 1 != 0 { 7856 } else { 0 };
                self.header(head)?;
            }
            self.header(head)?;
            ensure!(off == u32::from_le_bytes(head[8..12].try_into()?) as usize);
        }
        for (i, dep) in deps.iter().enumerate() {
            self.read((2081, DEP, i, 0), 0, 8, Some(dep.cell_output.capacity().as_slice()))?;
        }
        self.read((2081, DEP, deps.len(), 0), 0, 8, None)?;
        for i in (0..=position).chain([position]) {
            let data = deps[i].mem_cell_data.as_deref().context("unresolved dep")?;
            self.read((2081, DEP, i, 1), 0, 32, Some(&hash(data)))?;
        }
        ensure!(
            matches!(self.rows.next(),Some(Observation::Exec{index,source:DEP,place:0,bounds:0,argc:1,arg})
            if *index==position as u64 && arg==b"1\0"),
            "wrong verifier or arguments"
        );
        Ok(())
    }

    fn update(&mut self, source: Source, frame: Frame, payload: &[u8]) -> Result<()> {
        if frame == Frame::U32Le {
            self.stream.extend_from_slice(&u32::try_from(payload.len())?.to_le_bytes());
        } else {
            ensure!(frame == Frame::None);
        }
        self.stream.extend_from_slice(payload);
        self.updates.push(Update {
            source,
            frame,
            bytes: payload.len(),
            payload_hash: hex0x(&hash(payload))[2..].into(),
        });
        Ok(())
    }
    fn full(&mut self, call: u64, source: u64, index: usize, raw: &[u8]) -> Result<&'a [u8]> {
        ensure!(raw.len() <= BUFFER, "outside measured one-buffer scope");
        self.read((call, source, index, 0), 0, BUFFER, Some(raw))
    }

    // Delivery order and digest update order differ. Reassemble the head,
    // then apply the pinned MessageAll framing to bytes returned by CKB.
    fn verifier(
        &mut self,
        tx: &ResolvedTransaction,
        lock: &[u8],
        group: &[usize],
        slh: bool,
        accepted: bool,
    ) -> Result<packed::WitnessArgs> {
        let slots = tx.transaction.witnesses();
        let slot = group[0];
        let first = slots.get(slot).context("missing head")?.raw_data();
        ensure!((slh || first.len() > 256) && first.len() <= BUFFER && lock.len() <= 256);
        if !slh {
            self.read((2052, 0, 0, 0), 0, 256, Some(lock))?;
            self.witness(&first, 0, 256)?;
            self.witness(&first, 256, first.len() - 256)?;
        }
        let mut joined = self.witness(&first, 0, 256)?.to_vec();
        if first.len() > 256 {
            joined.extend_from_slice(self.witness(&first, 256, first.len() - 256)?);
        }
        let head = packed::WitnessArgs::from_slice(&joined)?;
        let raw = self.read((2061, 0, 0, 0), 0, 32, Some(tx.transaction.hash().as_slice()))?;
        self.update(Source::TransactionHash {}, Frame::None, raw)?;
        let inputs = tx.resolved_inputs.len();
        for (index, cell) in tx.resolved_inputs.iter().enumerate() {
            let raw = self.full(2071, INPUT, index, cell.cell_output.as_slice())?;
            self.update(Source::ResolvedCell { index }, Frame::None, raw)?;
            let raw = self.full(2092, INPUT, index, cell.mem_cell_data.as_deref().context("missing data")?)?;
            self.update(Source::InputData { index }, Frame::U32Le, raw)?;
        }
        self.read((2071, INPUT, inputs, 0), 0, BUFFER, None)?;
        self.update(Source::InputType { slot }, Frame::U32Le, head.input_type().as_slice())?;
        self.update(Source::OutputType { slot }, Frame::U32Le, head.output_type().as_slice())?;
        for (index, &slot) in group.iter().enumerate() {
            let raw = self.full(2074, GROUP, index, &slots.get(slot).context("missing group witness")?.raw_data())?;
            if index != 0 {
                self.update(Source::GroupWitness { slot }, Frame::U32Le, raw)?;
            }
        }
        self.read((2074, GROUP, group.len(), 0), 0, BUFFER, None)?;
        let count = slots.len();
        for (slot, wit) in slots.into_iter().enumerate() {
            let raw = self.full(2074, INPUT, slot, &wit.raw_data())?;
            if slot >= inputs {
                self.update(Source::Extra { slot }, Frame::U32Le, raw)?;
            }
        }
        self.read((2074, INPUT, count, 0), 0, BUFFER, None)?;
        // SLH checks the key-set hash against the script only after signature verification.
        if slh && accepted {
            self.read((2052, 0, 0, 0), 0, 256, Some(lock))?;
        }
        ensure!(self.rows.next().is_none(), "trailing observation");
        Ok(head)
    }
}
pub(super) fn check(
    ctx: &Vm,
    raw: &Value,
    head: usize,
    translated: bool,
    domain: &[u8],
    verifier: &str,
    signed: &str,
    kind: &str,
) -> Result<()> {
    let tx = packed_tx(raw)?;
    let cell = |point: packed::OutPoint| {
        let (output, data) = ctx.get_cell(&point).context("missing input or verifier")?;
        Ok(CellMetaBuilder::from_cell_output(output, data).out_point(point).build())
    };
    let view = tx.clone().into_view();
    let resolved = Arc::new(ResolvedTransaction {
        resolved_inputs: view.inputs().into_iter().map(|input| cell(input.previous_output())).collect::<Result<_>>()?,
        resolved_cell_deps: view
            .cell_deps()
            .into_iter()
            .map(|dep| {
                ensure!(dep.dep_type() == DepType::Code.into());
                cell(dep.out_point())
            })
            .collect::<Result<_>>()?,
        resolved_dep_groups: vec![],
        transaction: view,
    });

    let owner = resolved.resolved_inputs[head].cell_output.lock().calc_script_hash();
    let supplied = resolved
        .resolved_inputs
        .iter()
        .map(|cell| {
            Ok(SuppliedInputCell {
                out_point: cell.out_point.as_slice().try_into()?,
                output: cell.cell_output.as_slice(),
                data: cell.mem_cell_data.as_deref().context("unresolved input")?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let mut personalization = [0; 16];
    personalization[..domain.len()].copy_from_slice(domain);
    let review =
        review(tx.as_slice(), &supplied, owner.as_slice().try_into()?, Profile::ResolvedGroup { personalization })?;
    ensure!(review.coverage.group_inputs.first() == Some(&head));
    let unchanged = match kind {
        "accepted" | "absent lock field" | "first group signature" | "second group signature" => true,
        "extra witness" | "different output data" | "later group witness" => false,
        _ => bail!("unexpected case {kind}"),
    };
    ensure!((hex0x(&review.digest) == signed) == unchanged);
    let consensus = Arc::new(
        ConsensusBuilder::default()
            .hardfork_switch(HardForks { ckb2021: CKB2021::new_dev_default(), ckb2023: CKB2023::new_dev_default() })
            .build(),
    );
    let env = Arc::new(TxVerifyEnv::new_submit(&HeaderBuilder::default().number(0).build()));
    let journal = Journal::default();
    let vm = TransactionScriptsVerifier::<_, _, Machine>::new_with_generator(
        resolved.clone(),
        ctx.clone(),
        consensus.clone(),
        env.clone(),
        syscalls,
        journal.clone(),
    );
    let group = vm.find_script_group(ScriptGroupType::Lock, &owner).context("no matching Lock")?;
    ensure!(group.input_indices == review.coverage.group_inputs);
    let seen = vm.detailed_run(group, CEILING)?;
    let oracle = TransactionScriptsVerifier::new(resolved.clone(), ctx.clone(), consensus, env);
    let expected = oracle.detailed_run(
        oracle.find_script_group(ScriptGroupType::Lock, &owner).context("missing original group")?,
        CEILING,
    )?;

    let missing = kind == "absent lock field";
    let exit = if kind == "accepted" {
        0
    } else if missing {
        BAD_FORMAT
    } else {
        BAD_SIGNATURE
    };
    ensure!(
        i64::from(seen.exit_code) == exit
            && seen.exit_code == expected.exit_code
            && expected.consumed_cycles == seen.consumed_cycles
    );
    let rows = journal.lock().unwrap();
    let slh = domain == b"ckb-sphincs+-msg";
    ensure!(slh || matches!(domain, b"ckb-mldsa-msg" | b"ckb-falcon-msg"));
    let lock = resolved.resolved_inputs[head].cell_output.lock();
    ensure!(u8::from(lock.hash_type()) == 4);
    ensure!((hex0x(lock.code_hash().as_slice()) != verifier) == translated);
    let deps = &resolved.resolved_cell_deps;
    let mut positions = vec![];
    for (i, cell) in deps.iter().enumerate() {
        if hex0x(&hash(cell.mem_cell_data.as_deref().context("missing verifier")?)) == verifier {
            positions.push(i);
        }
    }
    let [position] = positions[..] else { bail!("verifier must be unique") };
    let ran_verifier = !translated || !missing;
    let full_message = !missing || (slh && ran_verifier);
    let validate = |trace: &[Observation]| -> Result<Option<(&'static str, String)>> {
        let trace = if slh && exit != 0 && ran_verifier {
            let Some((Observation::Debug, reads)) = trace.split_last() else {
                bail!("expected SLH rejection diagnostic")
            };
            reads
        } else {
            trace
        };
        let mut cursor = Cursor { rows: trace.iter(), updates: vec![], stream: vec![] };
        let first = resolved.transaction.witnesses().get(head).context("group head")?.raw_data();
        if missing {
            ensure!(packed::WitnessArgs::from_slice(&first)?.lock().to_opt().is_none());
        }
        if !full_message {
            if translated {
                cursor.policy_prefix(lock.as_slice(), &first, slh)?;
            } else {
                cursor.read((2052, 0, 0, 0), 0, 256, Some(lock.as_slice()))?;
                cursor.witness(&first, 0, 256)?;
            }
            ensure!(cursor.rows.next().is_none(), "unexpected reads after format failure");
            return Ok(None);
        }
        if translated {
            ensure!(first.len() > 256);
            cursor.policy(lock.as_slice(), &first, slh, deps, position)?;
        }
        let delivered = cursor.verifier(&resolved, lock.as_slice(), &group.input_indices, slh, exit == 0)?;
        ensure!(cursor.updates == review.coverage.updates, "wrong ordered payloads");
        ensure!(digest(domain, &cursor.stream) == review.digest, "wrong framed digest");
        if missing { Ok(None) } else { Ok(Some(authority(domain, &lock, &delivered)?)) }
    };
    let policy = validate(&rows)
        .with_context(|| format!("{} {kind} {translated} {head}", std::str::from_utf8(domain).unwrap()))?;
    let (policy_domain, policy_hash) = policy.unzip();
    let mutations = challenge(&rows, translated && ran_verifier, validate)?;
    let updates = if full_message { review.coverage.updates.as_slice() } else { &[] };
    let mut delivered = 0;
    let evidence = rows
        .iter()
        .map(|row| match row {
            Observation::Debug => json!([2177]),
            Observation::Read { call, source, index, field, offset, requested, returned, status, data } => {
                delivered += data.len();
                json!([
                    call,
                    format!("{source:#x}"),
                    index,
                    field,
                    offset,
                    requested,
                    returned,
                    status,
                    hex0x(&hash(data))
                ])
            }
            Observation::Exec { index, source, place, bounds, argc, arg } => {
                json!([2043, index, source, place, bounds, argc, hex0x(arg)])
            }
        })
        .collect::<Vec<_>>();
    let line = json!({
        "policy_domain":policy_domain,"policy_hash":policy_hash,
        "ran_verifier":ran_verifier,"kind":kind,"translated":translated,"domain":std::str::from_utf8(domain)?,
        "tx":hex0x(resolved.transaction.hash().as_slice()),"packed":review.packed_hash,"group":group.input_indices,
        "owner":hex0x(owner.as_slice()),"verifier":verifier,"dep":hex0x(deps[position].out_point.as_slice()),
        "descriptor":review.descriptor,"digest":full_message.then(||hex0x(&review.digest)),"signed":signed,"updates":updates.len(),
        "bytes":delivered,"events":rows.len(),"trace":hex0x(&hash(&serde_json::to_vec(&evidence)?)),
        "cycles":seen.consumed_cycles,"exit":exit,"mutations":mutations,
    });
    let root = std::env::var("RUN_DIR")?;
    writeln!(
        fs::OpenOptions::new().append(true).create(true).open(Path::new(&root).join("chunks.jsonl"))?,
        "{}",
        json!({"packed":review.packed_hash,"owner":hex0x(owner.as_slice()),"updates":updates})
    )?;
    if std::env::var_os("SAVE_TRACES").is_some() {
        let path = Path::new(&root).join("traces.jsonl");
        writeln!(
            fs::OpenOptions::new().append(true).create(true).open(path)?,
            "{}",
            json!({"record":line,"events":evidence,"updates":updates})
        )?;
    }
    writeln!(fs::OpenOptions::new().append(true).create(true).open(Path::new(&root).join("guest.jsonl"))?, "{line}")?;
    Ok(())
}

// Exercise the validator independently of the transaction controls.
fn challenge(
    rows: &[Observation],
    translated: bool,
    validate: impl Fn(&[Observation]) -> Result<Option<(&'static str, String)>>,
) -> Result<usize> {
    let mut wrong = rows.to_vec();
    let first_cell = rows.iter().position(|row| matches!(row, Observation::Read { call: 2071, .. }));
    let start = first_cell.unwrap_or(0);
    wrong.swap(start, start + 1);
    let payload = first_cell
        .or_else(|| rows.iter().position(|row| matches!(row,Observation::Read{data,..} if !data.is_empty())))
        .context("nonempty read")?;
    ensure!(validate(&wrong).is_err());
    ensure!(validate(&rows[..rows.len() - 1]).is_err());
    for mode in 0..4 {
        let mut wrong = rows.to_vec();
        if let Observation::Read { source, data, returned, offset, .. } = &mut wrong[payload] {
            match mode {
                0 => *source ^= 1,
                1 => data[0] ^= 1,
                2 => *returned += 1,
                _ => *offset += 1,
            }
        }
        ensure!(validate(&wrong).is_err());
    }
    if translated {
        for mode in 0..2 {
            let mut wrong = rows.to_vec();
            for row in &mut wrong {
                if let Observation::Exec { index, arg, .. } = row {
                    if mode == 0 {
                        *index += 1;
                    } else {
                        arg[0] ^= 1;
                    }
                }
            }
            ensure!(validate(&wrong).is_err());
        }
    }
    Ok(if translated { 8 } else { 6 })
}
