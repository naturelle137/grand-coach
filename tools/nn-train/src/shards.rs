// SPDX-License-Identifier: EUPL-1.2

//! Sharded, resumable storage of self-play records (#70).
//!
//! A run directory holds `manifest.json` and one shard per range of
//! [`Manifest::shard_deals`] deals: `shard-NNNNN.jsonl` (one
//! [`DecisionRecord`] per line, deals in order) and `shard-NNNNN.done`
//! ([`ShardInfo`] with the SHA-256 of the data). A shard counts as complete
//! only if its `.done` file matches the data file; it is written to a
//! temporary file and renamed, and the `.done` file comes last, so an
//! interrupted shard is never read as valid and is redone on restart.
//!
//! Every run has a wall-time and a disk cap and a CPU budget: game workers
//! times analysis threads per worker never exceed the declared number of
//! CPUs ([`skat_analysis::with_max_threads`]).

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use skat_core::{Game, RuleConfig};
use skat_nn::{ENCODER_VERSION, sha256};

use crate::selfplay::{
    DecisionKind, DecisionRecord, RECORD_FORMAT, RULES, Roles, RunSeed, Table, TeacherProfile,
    lineup, play_deal,
};

/// Version of the directory layout and manifest.
pub const DATASET_FORMAT: u32 = 1;

/// Everything that determines the records of a run. A restart must use the
/// same manifest; caps and the CPU budget may change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    /// [`DATASET_FORMAT`].
    pub dataset_format: u32,
    /// [`RECORD_FORMAT`].
    pub record_format: u32,
    /// Encoder version at generation time (informational: records are
    /// raw, encoding happens at training time).
    pub encoder_version: u16,
    /// Engine commit (`git describe`), `-dirty` if the tree had changes.
    pub engine_commit: String,
    /// Teacher profile name.
    pub profile: String,
    /// The full teacher profile (`Debug` form).
    pub profile_detail: String,
    /// Run seed (bookkeeping; never a model input).
    pub seed: u64,
    /// How deal and teacher seeds derive from the run seed.
    pub seed_scheme: String,
    /// Rules.
    pub rules: RuleConfig,
    /// Deals of the run: `0..deals`.
    pub deals: u64,
    /// Deals per shard.
    pub shard_deals: u64,
    /// Split rule.
    pub split: String,
    /// Card-play table ([`Table::name`]); manifests without it are
    /// teacher-only.
    #[serde(default = "teacher_table")]
    pub table: String,
}

fn teacher_table() -> String {
    Table::Teacher.name().to_string()
}

/// The profile as recorded in a manifest. A teacher without a hand
/// evaluation (`plan: None`, #777), bidding by value (`bidding: None`, #804)
/// and the declarer model at Kontra only (#809) is written as before those
/// fields existed, so datasets of earlier runs can still be resumed.
fn profile_detail(profile: &skat_ai::Profile) -> String {
    format!("{profile:?}")
        .replace("plan: None, ", "")
        .replace("bidding: None, ", "")
        .replace(", declarer_model: Kontra", "")
}

impl Manifest {
    /// The manifest of a run.
    pub fn new(
        engine_commit: &str,
        teacher: TeacherProfile,
        table: Table,
        seed: u64,
        deals: u64,
        shard_deals: u64,
    ) -> Manifest {
        Manifest {
            dataset_format: DATASET_FORMAT,
            record_format: RECORD_FORMAT,
            encoder_version: ENCODER_VERSION,
            engine_commit: engine_commit.to_string(),
            profile: teacher.name.to_string(),
            profile_detail: profile_detail(&teacher.profile),
            seed,
            seed_scheme: match table {
                Table::Teacher => {
                    "deal: mix(mix(seed, DEAL_KEY), deal); teacher: \
                     mix(mix(mix(seed, TEACHER_KEY), deal), seat); SplitMix64 finaliser"
                }
                _ => {
                    "deal: mix(mix(seed, DEAL_KEY), deal); teacher: \
                     mix(mix(mix(seed, TEACHER_KEY), deal), seat); roles: \
                     mix(mix(seed, TABLE_KEY), deal) per table; weaker players: \
                     mix(mix(mix(seed, PLAYER_KEY), deal), seat); SplitMix64 finaliser"
                }
            }
            .to_string(),
            rules: RULES,
            deals,
            shard_deals: shard_deals.max(1),
            split: "by deal seed: train 80 %, validation 10 %, test 10 %".to_string(),
            table: table.name().to_string(),
        }
    }

    /// The card-play table of the run.
    pub fn table(&self) -> Result<Table, String> {
        Table::parse(&self.table).ok_or_else(|| format!("unknown table {}", self.table))
    }

    /// Number of shards.
    pub fn shards(&self) -> u64 {
        self.deals.div_ceil(self.shard_deals)
    }

    /// Deals of shard `index`.
    pub fn shard_range(&self, index: u64) -> std::ops::Range<u64> {
        let start = index * self.shard_deals;
        start..(start + self.shard_deals).min(self.deals)
    }
}

/// Contents of a `.done` file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShardInfo {
    /// First deal.
    pub first_deal: u64,
    /// One past the last deal.
    pub end_deal: u64,
    /// Number of records.
    pub records: u64,
    /// Size of the data file in bytes.
    pub bytes: u64,
    /// SHA-256 of the data file, hexadecimal.
    pub sha256: String,
}

/// Why a shard cannot be read.
#[derive(Debug)]
pub enum ShardError {
    /// No `.done` file: the shard was never finished.
    Incomplete,
    /// The data does not match its `.done` file.
    Corrupt(String),
    /// Reading failed.
    Io(io::Error),
}

impl std::fmt::Display for ShardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShardError::Incomplete => write!(f, "shard incomplete"),
            ShardError::Corrupt(why) => write!(f, "shard corrupt: {why}"),
            ShardError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl From<io::Error> for ShardError {
    fn from(e: io::Error) -> ShardError {
        ShardError::Io(e)
    }
}

/// Path of the data file of shard `index`.
pub fn shard_path(dir: &Path, index: u64) -> PathBuf {
    dir.join(format!("shard-{index:05}.jsonl"))
}

fn done_path(dir: &Path, index: u64) -> PathBuf {
    dir.join(format!("shard-{index:05}.done"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The SHA-256 of shard `index`'s data file as its `.done` file states it
/// (`None` for an incomplete shard), without reading the data. Equals the
/// hash of the data for every shard that [`read_shard`] accepts.
pub fn shard_digest(dir: &Path, index: u64) -> Result<Option<[u8; 32]>, ShardError> {
    let done = match fs::read(done_path(dir, index)) {
        Ok(d) => d,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let info: ShardInfo =
        serde_json::from_slice(&done).map_err(|e| ShardError::Corrupt(e.to_string()))?;
    let hex = info.sha256.as_bytes();
    if hex.len() != 64 {
        return Err(ShardError::Corrupt("malformed hash in .done".into()));
    }
    let mut digest = [0u8; 32];
    for (i, byte) in digest.iter_mut().enumerate() {
        let pair = std::str::from_utf8(&hex[2 * i..2 * i + 2])
            .ok()
            .and_then(|p| u8::from_str_radix(p, 16).ok())
            .ok_or_else(|| ShardError::Corrupt("malformed hash in .done".into()))?;
        *byte = pair;
    }
    Ok(Some(digest))
}

/// The verified `.done` information and data of shard `index`.
fn verified(
    dir: &Path,
    manifest: &Manifest,
    index: u64,
) -> Result<(ShardInfo, Vec<u8>, [u8; 32]), ShardError> {
    let done = match fs::read(done_path(dir, index)) {
        Ok(d) => d,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(ShardError::Incomplete),
        Err(e) => return Err(e.into()),
    };
    let info: ShardInfo =
        serde_json::from_slice(&done).map_err(|e| ShardError::Corrupt(e.to_string()))?;
    let range = manifest.shard_range(index);
    if (info.first_deal, info.end_deal) != (range.start, range.end) {
        return Err(ShardError::Corrupt(
            "deal range differs from the manifest".into(),
        ));
    }
    let data = match fs::read(shard_path(dir, index)) {
        Ok(d) => d,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(ShardError::Corrupt("data file missing".into()));
        }
        Err(e) => return Err(e.into()),
    };
    let digest = sha256(&data);
    if data.len() as u64 != info.bytes || hex(&digest) != info.sha256 {
        return Err(ShardError::Corrupt("checksum mismatch".into()));
    }
    Ok((info, data, digest))
}

/// Reads the run's manifest.
pub fn read_manifest(dir: &Path) -> io::Result<Manifest> {
    let bytes = fs::read(dir.join("manifest.json"))?;
    serde_json::from_slice(&bytes).map_err(io::Error::other)
}

/// Reads the records of a complete shard; incomplete or corrupt shards are
/// rejected.
pub fn read_shard(dir: &Path, index: u64) -> Result<Vec<DecisionRecord>, ShardError> {
    read_shard_hashed(dir, index).map(|(records, _)| records)
}

/// [`read_shard`] with the SHA-256 of the shard's data file (verified
/// against its `.done` file), from a single read.
pub fn read_shard_hashed(
    dir: &Path,
    index: u64,
) -> Result<(Vec<DecisionRecord>, [u8; 32]), ShardError> {
    let manifest = read_manifest(dir)?;
    let (info, data, digest) = verified(dir, &manifest, index)?;
    let records = parse_records(&data)?;
    if records.len() as u64 != info.records {
        return Err(ShardError::Corrupt("record count differs".into()));
    }
    Ok((records, digest))
}

fn parse_records(data: &[u8]) -> Result<Vec<DecisionRecord>, ShardError> {
    data.split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_slice(l).map_err(|e| ShardError::Corrupt(e.to_string())))
        .collect()
}

/// State of a run directory ([`verify`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verified {
    /// Complete shards whose records all pass
    /// [`check_record`](crate::selfplay::check_record).
    pub complete: u64,
    /// Missing or incomplete shards.
    pub incomplete: u64,
    /// Records in complete shards.
    pub records: u64,
}

/// Replays deal `deal` of the run with the applied actions of `rows` (its
/// records, in order; [`DecisionRecord::applied`]) and calls `visit` with each record and the game in the state
/// the record was decided in. Returns the finished game. Fails when the
/// records do not fit the game: an extra decision, an illegal action, or
/// an error returned by `visit`.
pub fn replay_deal(
    manifest: &Manifest,
    deal: u64,
    rows: &[DecisionRecord],
    mut visit: impl FnMut(&DecisionRecord, &Game) -> Result<(), String>,
) -> Result<Game, String> {
    let table = manifest.table()?;
    let mut game = Game::new(
        table.deal_seed(RunSeed(manifest.seed), deal),
        manifest.rules,
    );
    for r in rows {
        if game.current_seat().is_none() {
            return Err(format!("extra decision in deal {deal}"));
        }
        visit(r, &game)?;
        game.apply(r.applied())
            .map_err(|e| format!("deal {deal}: {e:?}"))?;
    }
    Ok(game)
}

/// Replays each complete deal, so even a checksum-valid shard cannot omit
/// a forced move, a thrown-in game, or the final decision of a seat.
fn check_games(manifest: &Manifest, shard: u64, records: &[DecisionRecord]) -> Result<(), String> {
    let table = manifest.table()?;
    let mut rest = records;
    for deal in manifest.shard_range(shard) {
        let split = crate::selfplay::Split::of(table.deal_seed(RunSeed(manifest.seed), deal));
        let roles = table.roles(RunSeed(manifest.seed).table_draw(deal));
        let null = (table == Table::NullTeacher)
            .then(|| crate::selfplay::null_seat(table.deal_seed(RunSeed(manifest.seed), deal)))
            .flatten();
        let len = rest.iter().take_while(|r| r.deal == deal).count();
        let (rows, next) = rest.split_at(len);
        let game = replay_deal(manifest, deal, rows, |r, game| {
            let seat = game.current_seat().expect("checked by replay_deal");
            if r.deal != deal || r.split != split || r.view != game.view(seat) {
                return Err(format!("decision differs from replay in deal {deal}"));
            }
            if r.lineup != lineup(&r.view, roles) {
                return Err(format!("lineup differs from the run's draw in deal {deal}"));
            }
            if roles.is_none() {
                let forced = null.and_then(|seat| crate::selfplay::null_force(seat, &r.view));
                if forced.is_some_and(|action| r.applied() != action)
                    || (forced.is_none() && r.played.is_some())
                {
                    return Err(format!(
                        "forced action differs from the table in deal {deal}"
                    ));
                }
            }
            crate::selfplay::check_record(r)
        })?;
        if game.current_seat().is_some() {
            return Err(format!("missing decision in deal {deal}"));
        }
        let points = game.result().map(|r| r.seeger_fabian()).unwrap_or_default();
        if rows
            .iter()
            .any(|r| r.final_points != points[r.view.seat.index()])
        {
            return Err(format!("final score differs in deal {deal}"));
        }
        rest = next;
    }
    if !rest.is_empty() {
        return Err("extra records after the last deal".into());
    }
    Ok(())
}

/// Reads every shard of the run in `dir` and checks its records. Corrupt
/// shards and unusable records are errors; incomplete shards are counted.
pub fn verify(dir: &Path) -> Result<Verified, ShardError> {
    let manifest = read_manifest(dir)?;
    let mut out = Verified::default();
    for index in 0..manifest.shards() {
        match read_shard(dir, index) {
            Ok(records) => {
                check_games(&manifest, index, &records)
                    .map_err(|e| ShardError::Corrupt(format!("shard {index}: {e}")))?;
                out.complete += 1;
                out.records += records.len() as u64;
            }
            Err(ShardError::Incomplete) => out.incomplete += 1,
            Err(e) => return Err(e),
        }
    }
    Ok(out)
}

/// Opportunities, positive labels, incomplete analyses, fallbacks and empty option lists.
pub type DoublingCounts = (u64, u64, u64, u64, u64);

/// Agreement of pre-play teacher labels with the shared Classic rules of
/// thumb ([`validate_labels`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LabelReport {
    /// Missing or incomplete shards, left out of every count.
    pub incomplete_shards: u64,
    /// Per pre-play kind: (labelled decisions, equal to the rule recomputed
    /// from the stored permitted view, differing).
    pub kinds: BTreeMap<DecisionKind, (u64, u64, u64)>,
    /// Stored views that carry another seat's cards or a result:
    /// a leak. Always zero for a valid run.
    pub leaks: u64,
    /// Discards whose label is not a legal pair of the twelve cards.
    pub bad_pairs: u64,
    /// Kontra opportunities: (total, teacher says Kontra, rule says Kontra,
    /// both say Kontra). Each opportunity is counted once.
    pub kontra: (u64, u64, u64, u64),
    /// Kontra and Re analysis diagnostics by split: (opportunities, positive
    /// labels, incomplete analyses, fallbacks, missing option values).
    pub doubling_by_split: [[DoublingCounts; 2]; 3],
    /// Complete analysed, non-fallback labels: (positive, negative) by split and call.
    pub analysed_doubling_by_split: [[(u64, u64); 2]; 3],
    /// Teacher choices and opportunities for each pre-play category.
    pub categories: [(u64, u64); 6],
    /// Category counts by deal split: train, validation, test.
    pub categories_by_split: [[(u64, u64); 6]; 3],
}

/// Independent pre-play label validation (#74): every complete shard (a
/// time-capped run has incomplete ones) passes
/// [`verify`]'s replay, then each Reizen, pickup, Drücken and Ansage label
/// is compared with the decision the shared Classic rule of `skat-analysis`
/// recomputes from the stored permitted view alone. Differing labels are
/// counted, not hidden: a legitimate teacher may deviate (for example when
/// Strong analyses), so the caller judges the agreement. Kontra opportunities
/// are counted separately against the Classic rule. Kontra/Re coverage and
/// analysis diagnostics are reported by split; none establish strategic quality.
pub fn validate_labels(dir: &Path) -> Result<LabelReport, ShardError> {
    let mut out = LabelReport {
        incomplete_shards: verify(dir)?.incomplete,
        ..LabelReport::default()
    };
    let manifest = read_manifest(dir)?;
    for index in 0..manifest.shards() {
        match read_shard(dir, index) {
            Ok(records) => check_labels(&records, &mut out),
            Err(ShardError::Incomplete) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(out)
}

/// Adds the pre-play labels of `records` to `out` ([`validate_labels`]).
pub fn check_labels(records: &[DecisionRecord], out: &mut LabelReport) {
    use skat_analysis::policy;
    use skat_core::{Action, Phase};
    for r in records {
        let kind = DecisionKind::of(&r.view);
        let chosen = crate::train::preplay_categories(r.action);
        let mut available = [false; 6];
        for &action in &r.view.legal_actions {
            for (a, category) in available
                .iter_mut()
                .zip(crate::train::preplay_categories(action))
            {
                *a |= category;
            }
        }
        let split = match r.split {
            crate::selfplay::Split::Train => 0,
            crate::selfplay::Split::Validation => 1,
            crate::selfplay::Split::Test => 2,
        };
        for (i, (chosen, available)) in chosen.into_iter().zip(available).enumerate() {
            for counts in [
                &mut out.categories[i],
                &mut out.categories_by_split[split][i],
            ] {
                counts.0 += u64::from(chosen);
                counts.1 += u64::from(available);
            }
        }
        for (i, action) in [Action::Kontra, Action::Re].into_iter().enumerate() {
            if r.view.legal_actions.contains(&action) {
                let counts = &mut out.doubling_by_split[split][i];
                counts.0 += 1;
                counts.1 += u64::from(r.action == action);
                counts.2 += u64::from(matches!(
                    r.teacher.status,
                    Some(skat_ai::Status::BudgetExhausted | skat_ai::Status::Cancelled)
                ));
                counts.3 += u64::from(r.teacher.fallback);
                counts.4 += u64::from(r.teacher.options.is_empty());
                if r.teacher.status == Some(skat_ai::Status::Complete)
                    && !r.teacher.fallback
                    && r.teacher.options.len() == r.view.legal_actions.len()
                    && r.teacher
                        .options
                        .iter()
                        .zip(&r.view.legal_actions)
                        .all(|(o, a)| o.action == *a && o.estimate.is_some())
                {
                    let coverage = &mut out.analysed_doubling_by_split[split][i];
                    if r.action == action {
                        coverage.0 += 1;
                    } else {
                        coverage.1 += 1;
                    }
                }
            }
        }
        if r.view.result.is_some() {
            out.leaks += 1;
        }
        if r.view.legal_actions.contains(&Action::Kontra) {
            let teacher = r.action == Action::Kontra;
            let rules = matches!(
                skat_ai::kontra_rule(&r.view),
                skat_ai::KontraRule::Rules(Action::Kontra)
            );
            out.kontra.0 += 1;
            out.kontra.1 += u64::from(teacher);
            out.kontra.2 += u64::from(rules);
            out.kontra.3 += u64::from(teacher && rules);
        }
        let rule = match r.view.phase {
            Phase::Reizen => policy::bid_rule(&r.view).map(|b| b.action),
            Phase::SkatAufnahme => policy::pickup_rule(&r.view).map(|b| b.action),
            Phase::Druecken => policy::discard_rule(&r.view).map(|b| b.action),
            Phase::Ansage => policy::announce_rule(&r.view).map(|b| b.action),
            _ => continue,
        };
        if r.view.phase == Phase::Druecken {
            // The declarer's twelve cards: own hand plus the known Skat.
            let twelve = r.view.hand;
            let ok = matches!(r.action, Action::Discard(c) if c.len() == 2 && c.is_subset(twelve));
            if !ok {
                out.bad_pairs += 1;
            }
        }
        let e = out.kinds.entry(kind).or_default();
        e.0 += 1;
        if rule == Some(r.action) {
            e.1 += 1;
        } else {
            e.2 += 1;
        }
    }
}

/// Serialises records as JSON lines.
pub fn to_jsonl(records: &[DecisionRecord]) -> Vec<u8> {
    let mut out = Vec::new();
    for r in records {
        serde_json::to_writer(&mut out, r).expect("records serialise");
        out.push(b'\n');
    }
    out
}

/// Caps and CPU budget of one invocation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// Wall-time cap: no deal starts after it; the shard in progress is
    /// dropped and redone on restart.
    pub wall_time: Duration,
    /// Disk cap for the run directory in bytes: no deal starts once the
    /// directory plus the shards in progress reach it.
    pub disk_bytes: u64,
    /// Declared CPU budget: game workers times analysis threads.
    pub cpus: NonZeroUsize,
    /// Game workers (shards played side by side); at most `cpus`.
    pub workers: NonZeroUsize,
}

impl Limits {
    /// Analysis threads per worker: `cpus / workers`, at least one; with
    /// at most `cpus` workers their product stays within the budget.
    pub fn threads(&self) -> NonZeroUsize {
        NonZeroUsize::new(self.cpus.get() / self.workers).unwrap_or(NonZeroUsize::MIN)
    }
}

/// Why a run stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Every shard is complete.
    Finished,
    /// The wall-time cap was reached.
    WallTime,
    /// The disk cap was reached.
    Disk,
}

/// What one invocation did.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// Shards that were already complete and skipped.
    pub skipped: u64,
    /// Shards written now.
    pub written: u64,
    /// Deals played in written shards.
    pub deals: u64,
    /// Records in written shards.
    pub records: u64,
    /// Bytes of written shards.
    pub bytes: u64,
    /// Decisions per kind in written shards.
    pub kinds: BTreeMap<DecisionKind, u64>,
    /// Decisions with an incomplete teacher analysis.
    pub incomplete: u64,
    /// Played-out deals (with card play) per card-play roles.
    pub roles: BTreeMap<Roles, u64>,
    /// Card-play decisions where a weaker player's action differs from the teacher's.
    pub overruled: u64,
    /// Wall time of the invocation.
    pub elapsed: Duration,
    /// Why it stopped.
    pub stop: Stop,
}

/// Size of all files in `dir`.
fn dir_bytes(dir: &Path) -> io::Result<u64> {
    let mut total = 0;
    for entry in fs::read_dir(dir)? {
        let meta = entry?.metadata()?;
        if meta.is_file() {
            total += meta.len();
        }
    }
    Ok(total)
}

/// Writes `bytes` to `path` through a temporary file and a rename.
fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".partial");
    let tmp = PathBuf::from(tmp);
    {
        use std::io::Write;
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    fs::rename(&tmp, path)
}

/// Generates or resumes the run in `dir`. A new directory gets
/// `manifest`; an existing one must hold the same manifest. Complete
/// shards are skipped; missing, incomplete and corrupt ones are played and
/// written. Records do not depend on `limits`.
pub fn generate(
    dir: &Path,
    manifest: &Manifest,
    teacher: TeacherProfile,
    limits: Limits,
) -> io::Result<Report> {
    let start = Instant::now();
    let table = manifest.table().map_err(io::Error::other)?;
    if manifest.profile != teacher.name
        || manifest.profile_detail != profile_detail(&teacher.profile)
    {
        return Err(io::Error::other("manifest and teacher profile differ"));
    }
    if limits.workers > limits.cpus {
        return Err(io::Error::other(
            "more game workers than CPUs in the budget",
        ));
    }
    fs::create_dir_all(dir)?;
    match read_manifest(dir) {
        Ok(existing) if existing == *manifest => {}
        Ok(existing) => {
            return Err(io::Error::other(format!(
                "{} holds another run: {existing:?}",
                dir.display()
            )));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let mut bytes = serde_json::to_vec_pretty(manifest).map_err(io::Error::other)?;
            bytes.push(b'\n');
            write_atomic(&dir.join("manifest.json"), &bytes)?;
        }
        Err(e) => return Err(e),
    }

    let mut todo = Vec::new();
    let mut skipped = 0;
    for index in 0..manifest.shards() {
        match verified(dir, manifest, index) {
            Ok(_) => skipped += 1,
            Err(ShardError::Io(e)) => return Err(e),
            Err(_) => todo.push(index),
        }
    }

    let seed = RunSeed(manifest.seed);
    let base_bytes = dir_bytes(dir)?;
    let pending = AtomicU64::new(0);
    let next = AtomicU64::new(0);
    let stop = Mutex::new(None);
    let halted = AtomicBool::new(false);
    let report = Mutex::new(Report {
        skipped,
        written: 0,
        deals: 0,
        records: 0,
        bytes: 0,
        kinds: BTreeMap::new(),
        incomplete: 0,
        roles: BTreeMap::new(),
        overruled: 0,
        elapsed: Duration::ZERO,
        stop: Stop::Finished,
    });
    let error: Mutex<Option<io::Error>> = Mutex::new(None);
    let halt = |why: Stop| {
        halted.store(true, Ordering::SeqCst);
        stop.lock().expect("lock").get_or_insert(why);
    };

    std::thread::scope(|scope| {
        for _ in 0..limits.workers.get() {
            scope.spawn(|| {
                skat_analysis::with_max_threads(limits.threads(), || {
                    loop {
                        if halted.load(Ordering::SeqCst) {
                            return;
                        }
                        let i = next.fetch_add(1, Ordering::SeqCst) as usize;
                        let Some(&index) = todo.get(i) else { return };
                        let mut records = Vec::new();
                        let mut size = 0u64;
                        for deal in manifest.shard_range(index) {
                            if start.elapsed() >= limits.wall_time {
                                halt(Stop::WallTime);
                            } else if base_bytes + pending.load(Ordering::SeqCst)
                                >= limits.disk_bytes
                            {
                                halt(Stop::Disk);
                            }
                            if halted.load(Ordering::SeqCst) {
                                pending.fetch_sub(size, Ordering::SeqCst);
                                return;
                            }
                            let deal_records = play_deal(seed, teacher.profile, table, deal);
                            let bytes = to_jsonl(&deal_records).len() as u64;
                            size += bytes;
                            pending.fetch_add(bytes, Ordering::SeqCst);
                            records.extend(deal_records);
                        }
                        let data = to_jsonl(&records);
                        let info = ShardInfo {
                            first_deal: manifest.shard_range(index).start,
                            end_deal: manifest.shard_range(index).end,
                            records: records.len() as u64,
                            bytes: data.len() as u64,
                            sha256: hex(&sha256(&data)),
                        };
                        let written = write_atomic(&shard_path(dir, index), &data).and_then(|()| {
                            let mut done = serde_json::to_vec(&info).map_err(io::Error::other)?;
                            done.push(b'\n');
                            write_atomic(&done_path(dir, index), &done)
                        });
                        if let Err(e) = written {
                            error.lock().expect("lock").get_or_insert(e);
                            halted.store(true, Ordering::SeqCst);
                            return;
                        }
                        let mut r = report.lock().expect("lock");
                        r.written += 1;
                        r.deals += info.end_deal - info.first_deal;
                        r.records += info.records;
                        r.bytes += info.bytes;
                        let mut played_out = std::collections::BTreeSet::new();
                        for rec in &records {
                            if rec.view.phase == skat_core::Phase::Spiel
                                && played_out.insert(rec.deal)
                            {
                                *r.roles.entry(rec.roles()).or_default() += 1;
                            }
                            r.overruled += u64::from(rec.played.is_some_and(|p| p != rec.action));
                            *r.kinds.entry(DecisionKind::of(&rec.view)).or_default() += 1;
                            r.incomplete += u64::from(matches!(
                                rec.teacher.status,
                                Some(s) if s != skat_ai::Status::Complete
                            ));
                        }
                    }
                });
            });
        }
    });

    if let Some(e) = error.into_inner().expect("lock") {
        return Err(e);
    }
    let mut report = report.into_inner().expect("lock");
    report.elapsed = start.elapsed();
    report.stop = stop.into_inner().expect("lock").unwrap_or(Stop::Finished);
    Ok(report)
}

#[cfg(test)]
mod replay_tests {
    use super::*;

    /// Both fixture deals: only the second has a said Kontra, and so a Re
    /// decision.
    fn doubling_rows() -> Vec<DecisionRecord> {
        let first = include_bytes!("../fixtures/selfplay/shard-00000.jsonl");
        let second = include_bytes!("../fixtures/selfplay/shard-00001.jsonl");
        parse_records(&[first.as_slice(), second].concat()).unwrap()
    }

    #[test]
    fn replay_detects_missing_decisions_and_incorrect_scores() {
        let manifest = Manifest::new("fixture", TeacherProfile::STRONG, Table::Teacher, 0, 1, 1);
        let bytes = include_bytes!("../fixtures/selfplay/shard-00000.jsonl");
        let mut rows = parse_records(bytes).unwrap();
        check_games(&manifest, 0, &rows).unwrap();
        assert!(check_games(&manifest, 0, &rows[..rows.len() - 1]).is_err());
        rows[0].final_points += 1;
        assert!(check_games(&manifest, 0, &rows).is_err());
        rows.remove(0);
        assert!(check_games(&manifest, 0, &rows).is_err());
    }

    #[test]
    fn label_categories_follow_the_recorded_deal_split() {
        use crate::selfplay::Split;
        use skat_core::Action;

        let mut rows =
            parse_records(include_bytes!("../fixtures/selfplay/shard-00000.jsonl")).unwrap();
        let mut row = rows.remove(0);
        row.action = Action::Pass;
        row.view.legal_actions.push(Action::Pass);
        let mut report = LabelReport::default();
        for split in [Split::Train, Split::Validation, Split::Test] {
            row.split = split;
            check_labels(std::slice::from_ref(&row), &mut report);
        }
        assert_eq!(report.categories[0], (3, 3));
        assert_eq!(
            report.categories_by_split.map(|counts| counts[0]),
            [(1, 1); 3]
        );
    }

    #[test]
    fn label_validation_counts_agreement_and_flags_bad_labels() {
        let bytes = include_bytes!("../fixtures/selfplay/shard-00000.jsonl");
        let mut rows = parse_records(bytes).unwrap();
        let mut report = LabelReport::default();
        check_labels(&rows, &mut report);
        let labels: u64 = report.kinds.values().map(|k| k.0).sum();
        assert!(labels > 0);
        assert!(report.kinds.values().all(|k| k.0 == k.1 + k.2));
        assert_eq!((report.leaks, report.bad_pairs), (0, 0));
        for (chosen, available) in report.categories {
            assert!(chosen <= available);
        }
        for (i, total) in report.categories.iter().enumerate() {
            let split_total = report
                .categories_by_split
                .iter()
                .fold((0, 0), |sum, split| {
                    (sum.0 + split[i].0, sum.1 + split[i].1)
                });
            assert_eq!(*total, split_total);
        }
        let pass = rows
            .iter()
            .filter(|r| r.action == skat_core::Action::Pass)
            .count() as u64;
        assert_eq!(report.categories[0].0, pass);
        // A discard that is not a pair of the twelve cards is flagged.
        let i = rows
            .iter()
            .position(|r| r.view.phase == skat_core::Phase::Druecken)
            .expect("fixture has a discard");
        rows[i].action = skat_core::Action::Pass;
        let mut bad = LabelReport::default();
        check_labels(&rows[i..=i], &mut bad);
        assert_eq!(bad.bad_pairs, 1);
        assert_eq!(bad.kinds[&DecisionKind::Druecken].2, 1);
    }

    #[test]
    fn doubling_diagnostics_count_split_coverage_and_analysis_state() {
        use crate::selfplay::Split;
        use skat_core::Action;

        let rows = doubling_rows();
        let kontra = rows
            .iter()
            .find(|r| r.view.legal_actions.contains(&Action::Kontra))
            .expect("fixture has Kontra");
        let re = rows
            .iter()
            .find(|r| r.view.legal_actions.contains(&Action::Re))
            .expect("fixture has Re");
        let mut a = kontra.clone();
        a.split = Split::Train;
        a.action = Action::Kontra;
        a.teacher.status = Some(skat_ai::Status::BudgetExhausted);
        a.teacher.fallback = true;
        a.teacher.options.clear();
        let mut b = re.clone();
        b.split = Split::Test;
        b.action = Action::KeinRe;
        b.teacher.status = Some(skat_ai::Status::Complete);
        b.teacher.fallback = false;
        let mut c = b.clone();
        c.action = Action::Re;
        c.split = Split::Validation;
        let mut report = LabelReport::default();
        check_labels(&[a, b, c], &mut report);
        assert_eq!(report.doubling_by_split[0][0], (1, 1, 1, 1, 1));
        assert_eq!(report.doubling_by_split[1][0], (0, 0, 0, 0, 0));
        assert_eq!(report.doubling_by_split[1][1].0, 1);
        assert_eq!(report.doubling_by_split[1][1].1, 1);
        assert_eq!(report.doubling_by_split[2][1].0, 1);
        assert_eq!(report.doubling_by_split[2][1].1, 0);
        assert_eq!(report.doubling_by_split[2][1].2, 0);
        assert_eq!(report.doubling_by_split[2][1].3, 0);
        assert_eq!(report.analysed_doubling_by_split[0][0], (0, 0));
    }

    #[test]
    fn analysed_coverage_excludes_fallback_and_missing_estimates() {
        use skat_core::Action;
        let rows = doubling_rows();
        let mut row = rows
            .into_iter()
            .find(|r| {
                r.view.legal_actions.contains(&Action::Re)
                    && r.teacher.status == Some(skat_ai::Status::Complete)
                    && r.teacher.options.iter().all(|o| o.estimate.is_some())
            })
            .unwrap();
        row.split = crate::selfplay::Split::Test;
        row.action = Action::Re;
        let mut decline = row.clone();
        decline.action = Action::KeinRe;
        let mut fallback = row.clone();
        fallback.teacher.fallback = true;
        let mut missing = decline.clone();
        missing.teacher.options[0].estimate = None;
        let mut report = LabelReport::default();
        check_labels(&[row, decline, fallback, missing], &mut report);
        assert_eq!(report.doubling_by_split[2][1].0, 4);
        assert_eq!(report.analysed_doubling_by_split[2][1], (1, 1));
    }

    #[test]
    fn analysed_doubling_coverage_requires_complete_options_in_every_split() {
        use crate::selfplay::Split;
        use skat_core::Action;

        let rows = doubling_rows();
        for (call, decline, index) in [
            (Action::Kontra, Action::KeinKontra, 0),
            (Action::Re, Action::KeinRe, 1),
        ] {
            let fixture = rows
                .iter()
                .find(|r| r.view.legal_actions.contains(&call))
                .unwrap();
            for (split, split_index) in
                [(Split::Train, 0), (Split::Validation, 1), (Split::Test, 2)]
            {
                let mut positive = fixture.clone();
                positive.split = split;
                positive.action = call;
                positive.teacher.status = Some(skat_ai::Status::Complete);
                positive.teacher.fallback = false;
                // Estimates are schema fixtures, not strategic labels.
                let option = rows
                    .iter()
                    .flat_map(|r| &r.teacher.options)
                    .find(|o| o.estimate.is_some())
                    .unwrap();
                positive.teacher.options = positive
                    .view
                    .legal_actions
                    .iter()
                    .map(|&action| {
                        let mut option = *option;
                        option.action = action;
                        option
                    })
                    .collect();
                let mut negative = positive.clone();
                negative.action = decline;
                let mut reordered = positive.clone();
                reordered.teacher.options.reverse();
                let mut incomplete = negative.clone();
                incomplete.teacher.status = Some(skat_ai::Status::BudgetExhausted);
                let mut missing = positive.clone();
                missing.teacher.options.pop();
                let mut report = LabelReport::default();
                check_labels(
                    &[positive, negative, reordered, incomplete, missing],
                    &mut report,
                );
                assert_eq!(
                    report.analysed_doubling_by_split[split_index][index],
                    (1, 1)
                );
            }
        }
    }

    #[test]
    fn label_validation_counts_kontra_opportunities_and_overlap() {
        use skat_ai::KontraRule;
        use skat_core::Action;

        let bytes = include_bytes!("../fixtures/selfplay/shard-00000.jsonl");
        let rows = parse_records(bytes).unwrap();
        let mut row = rows
            .into_iter()
            .find(|r| {
                r.view.legal_actions.contains(&Action::Kontra)
                    && r.view.legal_actions.iter().any(|a| *a != Action::Kontra)
            })
            .expect("fixture has a Kontra opportunity");
        let rule = matches!(
            skat_ai::kontra_rule(&row.view),
            KontraRule::Rules(Action::Kontra)
        );
        row.action = Action::Kontra;
        let mut said = LabelReport::default();
        check_labels(&[row.clone()], &mut said);
        assert_eq!(said.kontra, (1, 1, u64::from(rule), u64::from(rule)));
        row.action = *row
            .view
            .legal_actions
            .iter()
            .find(|a| **a != Action::Kontra)
            .unwrap();
        let mut declined = LabelReport::default();
        check_labels(&[row], &mut declined);
        assert_eq!(declined.kontra, (1, 0, u64::from(rule), 0));
    }
}
