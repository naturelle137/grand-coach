# Offline learned models

## Shipped model and runtime

The optional Neural test table loads PPO v2 4×384 iteration 175 (634
permitted-view inputs, four hidden layers of width 384). Classic remains the
default. The policy masks illegal actions; shares are action preferences,
not win probabilities. The [model card](../assets/models/card-play.md) pins
recipe, provenance and limits. The [operational selection](neural-operational-selection.md)
records the revised narrow rule, all 18 comparisons and v1 rollback.

`skat-app` looks for `card-play.gcnn` in `GRAND_COACH_MODELS`, then
`assets/models` beside the executable, then the workspace assets only when
running from its `target` directory. For a custom Cargo target directory, set
`GRAND_COACH_MODELS` to the workspace's `assets/models`. It caches
the first load result. A readable manifest must contain a matching SHA-256.
If the manifest cannot be read, the loader uses the file's own hash.
Burn runs inference on CPU. A missing or invalid model, unsupported phase
or unusable output triggers the configured Classic fallback.

## Supported phases, levels and limits

| Aspect | Supported in the package | Not supported |
|--------|--------------------------|---------------|
| Phases | Neural and Hybrid: card play; experimental PrePlay: Reizen, Hand/pickup, Drücken, Ansage and card play | PrePlay Kontra/Re use Classic rules; learned Kontra/Re ended as a [no-go](ai.md#learned-kontrare-round-422) (#422) |
| Engines | Neural, Hybrid and PrePlay (Easy, Medium, Strong), chosen per table | Rookie is Classic-only; Classic stays the default |
| Runtime | Offline CPU inference from the acting seat's `PlayerView` | GPU, network, first-run download, model server |
| Failure | Missing, corrupt, format/encoder-incompatible or disabled model: translated notice, Classic level of the seat plays on, user data unchanged | No partial or silent use of a rejected model |

Every learned level and engine keeps its experimental label. Removal needs
calibration that supports the level: adjacent-level ordering and Classic
equivalence are not established (see [ai.md](ai.md#neural-engine-selection)),
and Phase 2 ended as a no-go. Neural estimates are model preferences, not
exact values or win probabilities. No physical six-core
integrated-graphics target exists and none will be acquired; latency, RSS and
package size are measured only on an **emulated target profile on i9-10900K,
not physical target hardware** ([results](#emulated-target-profile-423)).

## Phase 2

Phase 2 concluded on 2026-11-12 with a **no-go due to incomplete evidence**.
The historical retain-v1 outcome is superseded for optional deployment only
by the [separate operational selection](neural-operational-selection.md);
Classic stays the default. Of 18 predeclared held-out
comparisons, 17 timed out and only 4×896 versus Strong (HQ #401) completed.
The [evaluation card](phase2-outcome.md) records 232 verified chunks,
23,200/36,000 pair-deals and 12,800 missing pair-deals. These comparisons
reuse common underlying deals, so the totals are not independent samples.

The stopped `2026-11-10-rl-4x` PPO campaign refined supervised 4×384,
4×512 and 4×896 models against Classic levels, the frozen reference,
snapshots and mixed tables. Its frozen tuning shortlist and
[predeclared evaluation rules](phase2-evaluation.md) remain unchanged.
No candidate passed the historical shipping acceptance; 4×896 is additionally evaluation-only
under D-63's per-file size limit. The current runtime selects one filename;
additional weights need an explicit packaging and selection decision.

No further training or arenas are authorised by this outcome. The separately
authorised [Kontra/Re round](#learned-kontrare) is spent. Original data,
run logs and checkpoints remain outside git. Unresolved history, option-quality
and learning-efficacy evidence remains open in #75/#93 and the neural epic.

## Series objective (#92)

Series-aware engines target the probability of finishing first, with a
permitted public series context; see [series objective](series-objective.md).
No series-aware model exists yet.

## History and void evidence (#93)

Encoder v2 keeps the 294 v1 inputs as a prefix and adds chronological play
order and public follow-class voids (`PlayerView::proven_voids()`; Buben
count as Trumpf in Farbspiel/Grand, as their suit in Null). Raw records are
re-encoded at load time, so existing shards are used unchanged. The runtime
accepts v1 weights only with their original v1 encoder and input shape; it
does not relabel them as v2.

Measured on 2026-11-18 (source `c0718db`), on `T-8-11k` (verified, 1,089
shards, 461,003 records, manifests untouched). Neither compared supervised
model saw this set (v1: T-2/T-3; v2: T-2..T-5). Teacher labels are Strong.

| Model (2×512, supervised) | Test agreement | Test policy loss | Test value RMSE |
|---|---|---|---|
| `v1-sl-2x512-01` (294 inputs) | 75.05 % | 0.6533 | 45.6 |
| `v2-sl-2x512-01` (634 inputs) | 79.65 % | 0.5381 | 40.5 |

Both are over 34,876 test rows; train/validation rows agree within 0.4
points. Teacher-option agreement is 60.2 % (v1) against 58.3 % (v2): v2
is better at the teacher's chosen card and slightly worse at its argmax
over option scores, so option quality is not uniformly improved. Gains
combine history features with more training data and the larger input;
this table does not isolate them.

Ablation (`nn-train probe`, v2, 30,029 validation rows of 959 deals): zeroing
the `play_order` block raises policy loss by +0.0247 and lowers agreement
by 1.5 points (+0.120 loss at eight completed tricks); zeroing `voids`
gives +0.0217 and −1.1 points (+0.050 at eight tricks). Both effects grow
with the number of completed tricks and are far below unseen-card or Trumpf
blocks. The model therefore uses the added evidence, modestly. Zeroing is a
distribution shift, not proof of correct strategy. Seeded arena strength
against v1 is in the [operational selection](neural-operational-selection.md).
Raw outputs: `grand-coach-data/studies/2026-11-18-history-93/`.

The original Strong-only `T-2-10k` is a representative sample of the
historical format-1 teacher data, not of all possible Skat play. On source
`29fea4e`, `nn-train verify` replayed all 1,000 shards (424,247 records,
none incomplete), checking views, deal splits, actions and final scores.
The manifest SHA-256 was `fcfe0ca63e8012252a0b24d305045ecfc3d0eeee410ac593224d6478408c2a14`;
the ordered shard-hash aggregate was
`1f5f82f231ce5efbf32adeaf3aac81dce9dc3c9661e1f08c1f99f1d4d91fb04d`,
matching the retained v2 training recipe. Evaluation with the v2 model
loaded the original files and encoded 248,098 train, 31,934 validation and
30,958 test card-play decisions. This was training data, not a held-out
quality measurement. The manifest and model hashes were unchanged afterwards.

A separate completed `calibrate` validation run on indices 9000000–9000199
compared these same supervised models over 200 deals and six seat allocations
per deal: v2 minus v1 was +3.45 Seeger-Fabian points per seat-game, 95% interval
[+0.49, +6.41]. Twelve of 1,200 games were thrown in; no Null game occurred.
The 200 distinct deal seeds did not collide with the declared seed ranges in
the v2 supervised recipe (which include v1's training sets); unrecorded data
and equal deals from different seeds were not excluded. This single comparison
does not isolate the history features or establish general strength. The
previous Phase 2 matrix and its no-go remain unchanged. Commands and outputs
are retained in HQ `var/jobs/2108/tmp/`.

## Training data

`generate` records permitted views and teacher actions with the real game
engine. Strong supplies the labels. The default table uses the teacher on
every seat. The `easy-mix`, `rookie-mix`, `medium-mix` and `level-mix`
tables broaden the card-play positions while recording what the acting seat
actually played. Final scores and hidden-card targets are training labels.
Deal seeds and hidden cards must stay out of model inputs.

Split by deal (80/10/10) so decisions from the same game stay together.
Shards are resumable and checksummed. Re-run the same generation command
after interruption, then verify the completed shards. Compare generators
using the [throughput procedure](ai.md#experimental-teacher-throughput).

```sh
cargo run --locked --release -p nn-train -- generate DATA --deals 100 --table level-mix
cargo run --locked --release -p nn-train -- verify DATA
```

`--teacher-kontra` labels with `strong-ak`, Strong whose analysis also decides
Kontra (training only; the public level keeps the D-40 rules).

The teacher labels with the shared analysis. Since #807 it conditions a
defender's Kontra decision (with `strong`, also that turn's card choice) on a
declarer who bid and announced
([declarer model](analysis.md#declarer-model-807-809)). Data
whose manifest `engine_commit` predates 2170ed03 carry the old uniform-sampling
values there, and the games continue differently: do not mix them with newer
data for Kontra/Re labels, and generate new data for new comparisons. The
fixture `tools/nn-train/fixtures/selfplay` is regenerated whenever the
teacher's records change. `verify` and
`validate-labels` report and leave out the incomplete shards of a run stopped
by a cap.

## Learned Kontra/Re

The bounded #422 round ended as a **no-go**: the analysed teacher says Kontra
almost always and the model learns exactly that. Commands, in order:

```sh
cargo run --locked --release -p nn-train -- generate DATA --teacher-kontra --deals 100000 --minutes 270 --cpus 8 --workers 8
cargo run --locked --release -p nn-train -- validate-labels DATA
cargo run --locked --release -p nn-train -- train OUT DATA --all-phases --hidden 384 --layers 4 --epochs 6 --patience 1 --lr-decays 1
cargo run --locked --release -p skat-ai --example calibrate -- validation kontra:OUT/model.gcnn@strong strong 600 8 12000000
```

Results and limits: [ai.md](ai.md#learned-kontrare-round-422).

## Higher-budget teacher (#71)

`generate --teacher-samples 96|384` labels with Strong's profile but 96 or
384 hypothetical deals per analysis instead of 24 (profile names
`strong-s96`, `strong-s384` in the manifest). It is a training-only option of
`nn-train`: `Level::Strong` and its golden decisions are unchanged and no
public level exists. The teacher draws its samples from the acting seat's
`PlayerView` like Strong; the ignored test
`high_budget_teacher_uses_only_permitted_information` substitutes hidden
cards and checks that records do not change. More samples reduce sampling
noise only, not the double-dummy defender bias, and do not improve pre-play
labels.

Generation cost, measured once with `generate --deals 6 --shard-deals 6
--seed 71 --cpus 4 --workers 4` (teacher table, same 6 deals, 269 records,
4 CPUs): Strong (24) 26 s, 96 samples 96 s (3.7x),
384 samples 454 s (17x), i.e. about 828, 226 and 48 games/hour. Only
one run per setting was timed; the record bytes are about equal.

A bounded follow-up on 2026-11-19 (source `d78626f011e5`) generated 100
teacher-only deals with 96 samples, seed 710000, four CPUs and a 90-minute
cap: 846 s, 4,209 records, 7,486,859 bytes, three incomplete teacher analyses.
All ten shards verified. One run under shared machine load is not a stable
throughput estimate. A CPU 2×512 model trained from scratch on these records
in 21 s (20 epochs, best epoch 8; 2,411 train, 240 validation and 363 test
card decisions). Its encoder is v2; the archived #73 model uses v1 and was
trained on 17,590 deals. The models and data hashes, recipe and raw logs are
in `grand-coach-data/studies/2026-11-19-teacher-71/`.

`calibrate validation` compared the new model (A, greedy policy at Easy) with
archived supervised #73 (B) on 200 validation deals, indices 9300000–9300199,
six seat allocations per deal and Kontra/Re on. A minus B was **−25.44
Seeger-Fabian points per seat-game**, nominal 95 % interval [−29.89, −20.98];
no games were thrown in and no Null contracts occurred. The 100-deal model is
weaker in this comparison. The unequal training volumes, encoder versions and
three incomplete analyses prevent attributing the difference to teacher
budget. It does not justify replacing the currently shipped optional PPO model;
Classic remains the default engine. No claim of a general teacher-quality
ordering follows from this bounded run.

## Supervised training and diagnostics

New supervised runs encode raw decisions with v2 (634 features). It extends
the v1 layout with trick order, public voids, remaining cards, Augen,
play context and pass bids. The model header determines the layout during
evaluation and PPO. To train v2, start supervised training in a fresh output
directory. Starting PPO from the bundled file now keeps v2.

```sh
cargo run --locked --release -p nn-train -- train SL DATA --hidden 512 --layers 4
cargo run --locked --release -p nn-train -- evaluate SL/model.gcnn DATA
cargo run --locked --release -p nn-train -- probe SL/model.gcnn DATA
```

For multiple shapes use `train --queue 2x512,4x512 --workers cpu,cpu`.
A Vulkan build supports `--device vulkan:discrete`. `--cache DIR` reuses
prepared data and `--data-on-device GB` keeps batches on the GPU when they
fit. `--patience N` enables learning-rate decay and early stopping.
Interrupted runs resume from the output checkpoint with the same recipe.

`--belief-weight X` trains an auxiliary hidden-card head. Its weights are
saved separately for `probe --belief FILE`. An earlier auxiliary-loss trial
at weight 0.5 lost playing strength. Check belief calibration separately from
arena results. Many decisions share a final score, so per-row value errors
within a game are correlated. Use deals as the independent evaluation unit.

## All-phase imitation preparation (#74)

The opt-in `train --all-phases` mode uses the existing shared v2 encoder
and 621-action policy head for Reizen, Hand/pickup, Drücken, Ansage and
card play including Kontra/Re. Drücken scores each unordered pair jointly:
496 global pair indices, masked to the 66 pairs in the declarer's twelve
cards. No new encoder, model format or runtime default is introduced.

This mode retains the recorded teacher action and legal list, including
analysed Kontra/Re when present in the source, instead of applying the
card-play trainer's #108 Kontra relabelling. Source manifests and independent
pre-play label validation still determine whether a dataset is suitable;
selecting the mode does not certify those labels. Policy/value/option target
settings otherwise follow the existing recipe; future scores and teacher
estimates remain targets only. This is imitation preparation, not an
outcome-label experiment or evidence that double-dummy bias is resolved.

`--preplay-weight W` (default 1, omitted from the recipe then) multiplies the
policy loss of all rows other than plain card play; `--rare-weight R`
additionally scales rows with a rare teacher choice (Hand, Null, Schneider/
Schwarz/Ouvert; [measured](ai.md#rare-pre-play-classes-and-the-learned-kontrare-head-74)).
`--discard-weight D` (default 1) additionally scales Drücken rows only, on top
of `--preplay-weight`; [measured](ai.md#drücken-specific-loss-weight-74).
`--hand-opportunity-weight` and `--announcement-opportunity-weight` (default 1)
scale all policy losses where Hand or an extended announcement is legal,
respectively, including teacher choices of other legal actions. They combine
with the selected-class factors; their effect on class performance is unmeasured.
`--hand-weight` and `--announcement-weight` independently multiply the loss
for teacher-selected Hand and Schneider/Schwarz/Ouvert announcements on top
of these weights. Both default to 1 and cannot create missing teacher labels.
`--hand-declaration-weight` (default 1) additionally weights all teacher
declarations after Hand, including plain games, independently of the Hand
pickup choice and the announced-stage factors. `--null-weight` (default 1)
independently weights teacher-selected Null declarations, including Null Ouvert,
on top of the applicable Hand and announcement factors. `--hand-null-weight`
(default 1) independently scales Null declarations after Hand, including
Null Ouvert, on top of both factors. `--kontra-weight` (default 1) scales
teacher-selected Kontra and Re calls; `--re-weight` (default 1) additionally
scales Re calls, which are rarer, on top of it. `--hand-kontra-weight`
(default 1) additionally scales either call in Hand games; `--null-kontra-weight` (default 1) does so in Null
games. None creates missing
labels.
`--hand-announcement-weight` (default 1) additionally scales those
announcements when made after Hand, on top of the announcement factor.
`--schneider-weight`, `--schwarz-weight` and `--ouvert-weight` add separate
factors (default 1) for the highest announced stage, respectively. They apply
on top of the announcement factor and do not create or validate labels.
Their effects on playing strength are unmeasured; training and arena holds
remain. `evaluate` reports teacher agreement per phase and exact-action
agreement within each teacher category. Results: [ai.md](ai.md#improved-imitation-recipe-74).

The recipe records the opt-in and all five phase bits; cache keys separate
both modes, resumed runs reject a changed recipe, and exported models carry
the selected phase coverage. `evaluate` selects all-phase records when the
model header covers all phases. Its aggregate imitation metrics are not
bidding/pass/Einpassen rates, contract mix or role-separated calibration.
The existing [calibration runner](ai.md#calibration-protocol) now reports
these behavioural counts and their denominators alongside role scores when
playing complete games; reporting support does not supply production results.
The default card-play recipe and deployed weights remain unchanged. The
shipped Neural opponent still applies its configured #108 Kontra rule;
experimental inference of recorded Kontra actions does not enable them in
that opponent by default.

Tiny checked-in fixtures exercise training, model reload and legal inference
across the recorded phases. Scripted schema tests additionally exercise Hand,
pickup, discard, immediate Re and Ouvert reveal; they are not strategic
labels. No production all-phase model or strength measurement is delivered.
`nn-train validate-labels DIR` provides independent pre-play label validation
(rule recomputation from stored views, leak and pair checks). It also counts
Kontra opportunities, teacher and Classic rule choices and their overlap. It also
counts teacher choices and legal opportunities for each pre-play category,
both overall and separately for the deal-separated train, validation and test splits.
For Kontra and Re it flags missing positive or negative labels in each split and
counts incomplete analyses, fallbacks and empty option lists. Separately it counts
positive and negative labels with complete analysis, no fallback and estimates
for every legal option; it flags missing classes in that subset too. These diagnostics
do not validate strategic quality or establish playing strength. The
[pre-play model card](pre-play-model-card.md) records its first small
result. A first bounded imitation run and behavioural calibration are recorded in
[ai.md](ai.md#first-all-phase-imitation-run-74): the model is weaker than
Classic and is not shipped. An improved recipe is measured in
[ai.md](ai.md#improved-imitation-recipe-74): still not shipped. The outcome-label pilot stays postponed until an
imitation model is competitive. Compute on this PC is admitted for bounded
shell jobs; the earlier Phase 2 compute hold is superseded.

## Self-play refinement

`rl` starts from supervised weights and learns from the acting seat's final
Seeger-Fabian points using clipped PPO. The start model also serves as a
frozen reference. `--pool` weights opponent kinds, and `--mixed` adds pairs
of different kinds. Kontra follows the rules of thumb. Reinforcement learning
updates card play and Re. Training uses the latest iteration, while arenas
evaluate frozen snapshots.

```sh
cargo run --locked --release -p nn-train -- rl RL --start SL/model.gcnn --minutes 720
cargo run --locked --release -p skat-ai --example calibrate -- tuning nn:RL/model.gcnn nn:SL/model.gcnn 200 6 0
```

`RL/STOP` requests a stop after the running iteration. Restart with the same
recipe and start model to restore weights, optimiser and snapshot pool.
Select on tuning deals and reserve a fresh block for final validation.
Use the [role tournament](ai.md#role-tournament) for mixed defender pairs.

### Read-only campaign revalidation (#75)

Before considering any new self-play work, run
`python3 scripts/phase2/revalidate.py EVALUATION` against the frozen evaluation
folder containing `manifest.json`. It prints JSON and writes no archive files.
It verifies frozen model hashes and sizes, the campaign STOP marker, latest
checkpoint weights and optimiser hashes, and retained snapshot hashes for all
three shapes. Mutable original model paths are reported separately; their
mismatch does not invalidate the frozen copy (the original v1 deployment path
now contains the operational replacement).

The 2026-11-18 revalidation found all seven frozen models intact and verified
checkpoints 315/306/358 with 31/30/35 snapshots for 4×384/4×512/4×896.
This is artifact integrity evidence only, not deserialisation, resumability,
strength or completion of #75. No training was started. Full fresh calibration, learning-curve/pool reporting
and the remaining issue acceptance evidence still require an admitted owner;
Issue #74 supplies an experimental opt-in pre-play engine, not a strength-qualified model.

### Training learning curve (#75)

`python3 scripts/phase2/learning_curve.py TRAIN_LOG [WINDOW]` summarises a
campaign `train.log` read-only (no compute). The 2026-11-18 run over the three
campaign logs (100-iteration windows) shows mean training reward per deal
18.8-19.0 (iterations 1-100) rising to 19.5-19.7 (201-300) for 4×384, 4×512
and 4×896; KL to the reference grows from about 0.10 to 0.21-0.23. Against the
mixed pool the mean result versus Strong improves from about -3.0/-3.1/-3.7
to -1.7/-1.3/-1.8 (201-300); versus snapshots it stays near -2.5. These are
on-policy training statistics against a moving pool with high per-iteration
variance, not held-out strength.

### Fresh calibration and checkpoint selection (#75)

Measured 2026-11-18 with the unchanged `calibrate` example (`nn:…@easy`,
Kontra/Re on, six seat allocations per deal, paired A − B SF points per
seat-game, nominal 95 % intervals). The v1 file is the supervised #73 model.
Seeds: validation suite indices 9000000–9000299 (selection) and 9100000–9100599
(final); both lie above every index in the Phase 2 seed audit
(prior arena max 720399, held-out 8000000–8001999). Raw outputs stay in
`grand-coach-data/studies/2026-11-18-selfplay-75/`.

| Block | Comparison | Deals | A − B | 95 % interval |
|---|---|---:|---:|---|
| selection | 4×384 it175 − 4×512 it224 | 300 | -0.65 | [-2.67, +1.37] |
| selection | 4×384 − v1 | 300 | +12.83 | [+9.89, +15.76] |
| selection | 4×512 − v1 | 300 | +13.56 | [+10.31, +16.82] |
| final | 4×384 − Easy | 600 | +18.21 | [+15.74, +20.69] |
| final | 4×384 − Medium | 600 | +5.41 | [+3.64, +7.18] |
| final | 4×384 − Strong | 600 | -0.83 | [-2.53, +0.87] |
| final | 4×384 − v1 | 600 | +13.27 | [+11.19, +15.35] |

Selection rule, fixed before the final block: keep the smaller shipped 4×384
iteration 175 unless 4×512 beats it with a lower bound above 0 on the selection
block. It did not (inconclusive), and 4×896 stays evaluation-only (D-63), so
the shipped checkpoint is unchanged. It is clearly stronger than the supervised
v1 model and Easy/Medium, and statistically indistinguishable from Strong; no
superiority over Strong is claimed. Deal counts of that block are below the predeclared
2000 (see the 2,000-deal matrix below), the tuning-selected checkpoint was not re-searched, and roles, contracts
and PPO causality are not analysed here. The [model card](../assets/models/card-play.md)
links this record.

### 30-minute pilot (#75)

Measured 2026-11-18 on a shared, loaded workstation (load average 20-30 on 20
cores; the job was limited to `--cpus 4`, 4 parallel games × 1 analysis thread)
with the campaign recipe (`--games 1500 --batch 512 --passes 2 --lr 1e-4
--clip 0.2 --reference-weight 0.01 --snapshot-every 10 --pool-snapshots 8
--seed 0`, the campaign `--pool` and `--mixed` weights), start model supervised
4×384 and `--minutes 30`. The wall cap ended the run after four iterations
(about 22,400 decisions each); play took 683/505/313/545 s and the update
32/13/4/4 s, i.e. 5-12 min per iteration, strongly load dependent. Mean
training reward per deal +19.0/+17.7/+20.1/+18.5, KL to the reference
0.0042/0.0097/0.0150/0.0182, clipped fraction 4.7/1.6/1.6/1.2 %.

Iterations 1-3 reproduce the stopped campaign's first three log lines exactly
(same rewards, pool results and KL), so generation is reproducible from the seed
independent of CPU count and machine load. A four-iteration pilot says nothing
about strength; no checkpoint of it was evaluated. Resume after interruption
was not exercised here (covered by the existing tests). Raw logs and the
checkpoint stay in `grand-coach-data/studies/2026-11-18-selfplay-75-pilot/`.

### 2,000-deal matrix (#75)

Measured 2026-11-18 with the same `calibrate` binary and settings on a fresh
block, validation indices 9200000-9201999 (above every earlier index), 2000
deals × 6 seat allocations, A = shipped 4×384 iteration 175
(sha256 `6eeb3359…def75`):

| Comparison | Deals | A − B | 95 % interval |
|---|---:|---:|---|
| A − Strong | 2000 | +1.00 | [+0.17, +1.84] |
| A − v1 (supervised #73) | 2000 | +13.61 | [+12.47, +14.74] |

The clear gain over v1 is confirmed at the full size. Against Strong the
interval now excludes zero narrowly, whereas the earlier 600-deal block gave
-0.83 [-2.53, +0.87]; the two blocks disagree within noise, so only a small
advantage over Strong at best is supported, not a stable ranking. Neither
Medium/Easy nor the 4×512 and 4×896 shapes were re-run at 2000 deals, roles,
contracts and PPO causality are not analysed, and the checkpoint remains the
one selected on the earlier selection block. The model stays the shipped
default learned model; v1 remains the fallback comparison. Raw outputs:
`grand-coach-data/studies/2026-11-18-selfplay-75-matrix/`.

Tiny corruption and missing-file fixtures run with the existing Phase 2
unittest discovery command in [AGENTS.md](../AGENTS.md).

## Whole-game self-play (#723, part of #717)

`nn-train whole` trains one network that decides **every** decision of its
seats from its own `PlayerView`: bidding, Hand or pick-up, discard,
declaration (game type, Hand, Schneider, Schwarz, Ouvert), Kontra/Re and the
cards. The single policy head already holds one slice of logits per phase
(`skat-nn` actions); the legal-action mask selects the phase, so one trunk
serves all phases and the exported file is an ordinary `Phases::ALL` model.
PPO as in [self-play refinement](#self-play-refinement); the reward of every
decision of a seat is the seat's final Seeger-Fabian points (0 if thrown
in), and the value head carries the credit from the cards back to the bid
(advantage = reward − value). Kontra/Re are learned from this reward alone,
never imitated from a search teacher ([no-go](#learned-kontrare)).

Start and anti-collapse guards, all flags of `whole`:

- **Start**: the shipped card-play net (`--start`). Its pre-play heads are
  untrained, so the **anchor** (`--anchor-weight`, optional linear
  `--anchor-decay` in iterations) pulls Reizen, Hand/pick-up, Drücken and
  Ansage towards the rules of thumb; Kontra/Re is never anchored.
  `--reference-weight` keeps card play near the start net.
- **Entropy bonus**: `--entropy-weight` (cards, Kontra/Re) and
  `--preplay-entropy-weight`.
- **Pool** (`--pool easy=W,medium=W,strong=W,ref=W,snap=W`): Classic levels,
  the start net (pre-play by rules of thumb like the app's Neural level) and
  snapshots of the learner, which decide every phase at temperature 1.
- Seats rotate over all six seatings (learner alone or as a pair).

Every iteration logs: bid/pass rate, the contracts the learner declared
(suit, Grand, Null, Hand, Ouvert, announced Schneider/Schwarz, won),
Kontra/Re said per opportunity, mean points per seat-game and against each
pool kind, policy entropy per decision kind (`reizen`, `skat`, `druecken`,
`ansage`, `spiel`, `kontra`), value RMSE, anchor cross-entropy and KL to the
start net. Runs resume after a kill from `OUT/checkpoint` and are identical
to uninterrupted runs, independent of `--workers`. After every iteration
`OUT/model.gcnn` is written; it loads in the arena as
`nn:OUT/model.gcnn+ak` (the `+ak` lets the model, not the rules of thumb,
decide Kontra/Re). Export is refused at 10,000,000 bytes or more (D-63); the
4×384 file is 5.6 MB.

Bounded smoke run (about 25 minutes, 8 threads; data outside git):

```sh
cargo run --locked --release -p nn-train -- whole ../grand-coach-data/selfplay/whole-smoke-01 \
  --games 60 --minutes 25 --cpus 8 --workers 8 --pool easy=2,medium=2,ref=1,snap=3 \
  --snapshot-every 5 --seed 723
```

**Sparse-contract curriculum (#742).** In the smoke run the learner's Hand
declarations fell from 37 to 0 and Ouvert from 11 to 0 in 273 iterations;
Null stayed at 0–1. Plain self-play deals rarely give a Null, Hand or Ouvert
hand, so the rare contracts are never rewarded. Three flags, all off by
default (today's behaviour and old recipes stay valid):

- `--sparse-share X`: a share X of the games is dealt by a filter. Per game
  the kind cycles Null, Hand, Ouvert; the deal seed is searched (up to 4096
  derived seeds, then the plain deal) until a learner seat holds a hand of
  that kind (`Sparse::suits`: Null sum of rank positions ≤ 22 (random mean
  35); Hand three Jacks and two Aces or two Jacks, eight trumps and two Aces;
  Ouvert a very low hand or four Jacks with two Aces). It only chooses which
  deals the learner meets; the learner still decides alone what to declare.
  The log counts them as `sparse_games`.
- `--contract-norm`: advantages of pick-up/Hand and declaration decisions are
  normalised within their contract group (pick up, Hand, Null, Ouvert,
  other) instead of over the iteration; groups under four rows fall back to
  the iteration, so a rare Null is not judged against the common suit games.
- `--declaration-entropy-floor X [--declaration-floor-weight W]`: a hinge
  penalty W·max(0, X − entropy) on the pick-up/Hand and declaration rows
  (weight 1 when a floor is set); `floor_penalty` is logged.

**Strong gauntlet.** `--gauntlet-every K [--gauntlet-games N]` (N = 12) plays
the current learner against two Classic Strong every K iterations on the same
fixed deals, learner sampling at temperature 1. `whole.json` logs per
iteration `gauntlet`: games, learner seat-games, points per seat-game for the
learner and for Strong, and the learner's declared contracts. It is a log
only, never part of the loss, and a few deals are noisy: no strength claim.

Bounded run `whole-curriculum-01` (same recipe as the smoke run plus
`--sparse-share 0.3 --contract-norm --declaration-entropy-floor 0.3
--gauntlet-every 10 --gauntlet-games 12`; 28 minutes, 8 threads, resumed once
after an interruption). Last 50 iterations, learner declarations summed:

| Run | Iterations | Declared | Null | Hand | Ouvert |
| --- | --- | --- | --- | --- | --- |
| `whole-smoke-01` | 224–273 | 1071 | 3 | 7 | 1 |
| `whole-curriculum-01` | 186–235 | 1221 | 10 | 356 | 7 |

Null and Hand stay above zero (Null in 9 and Hand in 50 of the last 50
iterations, against 3 and 7 in the smoke run). The curriculum run's Hand
share is inflated by the filtered deals and says nothing about play at a real
table. The Strong gauntlet (12 deals) still loses (−11.6 to −27 points per
seat-game at the end), as expected this early. No strength claim.

The smoke run only shows that the loop runs, logs and resumes; it makes no
strength claim. Long runs and the strength ladder follow in #716 and #717.

**Null diagnosis.** `nn-train null-diagnose MODEL --deals 200 --seed N
[--max-risks 1] [--cpus N]` samples low hands with at most one unsafe suit. It
forces the learner to win the bidding, lets it choose Hand and discard, and
compares its sampled declaration with a forced Null against Strong defenders,
also played by Strong as declarer (about 55 % won). It reports the win rate of
the forced Null, of the same Null played greedily (as the app and ladder play)
and of the Null games the model declared itself. Results do not depend on
`--cpus`. It is a targeted diagnostic, not an estimate of how often Null
occurs.

**Separate Null network.** A model file may carry a second card-play network
(`null_width` in the header, file format 3) that alone gives the card logits of
Null and Null Ouvert games. Bidding, discard, declaration, Kontra/Re, value and
option heads and every other card decision use the shared layers, so the two
never disturb each other. Files without it stay format 2; older builds refuse a
format 3 file and fall back to Classic. The 10 MB limit (D-63) applies to the
whole file (4×384 plus a 4×384 Null network: 9.3 MB). `nn-train graft-null
MODEL NULL_MODEL OUT` copies a network of the same layer count into MODEL. The
current expert is a fine-tuning of run-02 weights on Null card rows only
(14,700 deals, 231,540 training rows; generation stops and resumes per shard,
so a data set may be trained on before it is complete):

```sh
D=../grand-coach-data/training-data
nn-train generate $D/T-10-null-4k --table null-teacher --deals 4000 --seed 7531
nn-train generate $D/T-11-null-16k --table null-teacher --deals 16000 --seed 7532  # 2,700 done
nn-train generate $D/T-12-null-16k --table null-teacher --deals 8000 --shard-deals 20 --seed 8141
nn-train train NULL_OUT $D/T-10-null-4k $D/T-11-null-16k $D/T-12-null-16k \
  --start RUN02_2375.gcnn --hidden 384 --layers 4 --lr 2e-4 --epochs 150 --batch 512 \
  --patience 8 --lr-decay 0.3 --lr-decays 1 --seed 814 --device vulkan
```

`RUN02_2375.gcnn` is run-02's `snapshots/iter-02375.gcnn`. The data amount
decided the result: 6,700 deals gave 44 % forced Null on the tuning seed
however long it trained (soft targets from the teacher's values: 42 %), 14,700
deals gave 50.5 %. The expert in `whole-run-03` adds 16,000 deals
(`nn-train generate $D/T-13-null-16k --table null-teacher --deals 16000
--shard-deals 20 --seed 8143`, then `$D/T-13-null-16k` as a fourth data set
in `train`; 54.5 % on the tuning seed).

**Null flags of `whole`, all off by default** (old recipes stay valid):

- `--null-deal-share X`: a share X of the games is dealt so that a learner
  seat holds a hand the rules of thumb play Null with (`Sparse::NullRisk`: at
  most one risky suit, `skat_analysis::hand::null_risks`); it is drawn before
  `--sparse-share`.
- `--null-free-bid`: in those deals the opponents pass at the bidding, so the
  learner reaches the declaration.
- `--null-anchor W`: cross-entropy weight, not decaying with the anchor, towards
  the plain Null declaration where the declarer's ten cards have at most one
  risky suit.
- `--null-bid-anchor W`: the same towards holding or bidding at most 23 (the
  Null value) with such a hand; without it a model that stopped bidding Null
  hands never declares Null again.
- `--null-card-anchor W`: the same towards Classic Strong's card (from the
  learner's own view) on every card row of a Null game.
- `--null-plan`: in the Null deals the declaration is fixed to Null where the
  Null anchor applies (logged as `null_planned`, no PPO advantage).
- `--null-card-protect`: Null card rows get no PPO surrogate, entropy bonus or
  KL pull, only the Null card anchor and the supervised epochs.
- `--null-filter`: the learner's Null announcements are illegal on a hand with
  more than one risky suit (masked before sampling).
- `--null-card-epochs N`, `--null-warm-games G`, `--null-card-lr-scale X`:
  N extra supervised epochs per iteration over the Null card rows, fed by G
  extra warm-up games that are neither logged nor in the PPO update. With a
  Null network these epochs change only its weights.

`whole.json` logs `contracts.null_won`, `null_safe` / `null_safe_won` (Null
games whose declarer's hand has at most one risky suit), `null_teacher_rows`
and `null_planned`. `nn-train gauntlet MODEL --games 360 --seed 7272
--cpus 8 [--null-filter]` plays a finished model against Strong on as many deals
as asked (540 seat-games, standard error about 4 points; the 12-deal gauntlets
of a run are too small to compare models).

**Current recipe (#814).** Three `whole` stages and the long run, each
continuing the checkpoint of the one before, with Null experts grafted in
between. All pass the same `--start` file, `START`: the shipped
`assets/models/card-play.gcnn` with the Null network `H1` grafted in, whose
hash the recipe stores. `H1` is the training command above on T-10 only, with
`--epochs 60` and no `--patience`, `--lr-decay`, `--lr-decays` or `--seed`.
`whole` refuses to resume with other flags, so each change of stage was made
by hand in the run directory (below). `whole` stops after 30 minutes unless
`--minutes` is set, so give it a limit above the run's expected time. The
command of the last pilot stage and of the long run is:

```sh
nn-train whole RUN --start START --games 240 --batch 512 --passes 2 \
  --lr 1e-4 --entropy-weight 0.01 --preplay-entropy-weight 0.02 \
  --anchor-weight 0.5 --anchor-decay 5000 --reference-weight 0.05 \
  --snapshot-every 25 --pool-snapshots 8 --pool easy=2,medium=1,strong=3,ref=2,snap=5 \
  --seed 7272 --sparse-share 0.3 \
  --declaration-entropy-floor 0.3 --declaration-floor-weight 1.0 \
  --null-deal-share 0.35 --null-free-bid --null-bid-anchor 0.1 \
  --null-anchor 0 --null-card-anchor 0.001 --null-filter --null-card-protect \
  --null-card-epochs 0 --null-warm-games 0 --null-card-lr-scale 0.5 \
  --gauntlet-every 10 --gauntlet-games 12 --iterations N \
  --cpus 6 --workers 6 --minutes MINUTES
```

The earlier stages differ from it only in these flags:

| Flag | #753 pilot | Stage A | Stage B |
| --- | --- | --- | --- |
| Iterations (from, to) | 20 (11,709 to 11,729) | 63 (to 11,792) | 32 (to 11,824) |
| `--pool` `strong=` | none | 3 | 3 |
| `--contract-norm` | set | set | not set |
| `--null-deal-share` | 0.25 | 0.25 | 0.35 |
| `--null-bid-anchor` | 0.3 | 0.3 | 0.1 |
| `--null-anchor` | 0.08 | 0.02 | 0 |
| `--null-card-anchor` | 3 | 3 | 0.001 |
| `--null-card-epochs` | 3 | 4 | 0 |
| `--null-warm-games` | 100 | 300 | 0 |
| `--gauntlet-every` | 5 | 10 | 10 |

The first expert (`E1`) is the training command above on T-10 and the 2,700
T-11 deals only, with `--epochs 40 --patience 3` and neither `--lr-decay` nor
`--lr-decays`. The hand-overs:

1. whole-run-02 to the #753 pilot (iteration 11,709): the pilot directory gets
   run-02's last eight snapshots, its `optimizer.bpk` unchanged and, as
   `weights.bpk`, run-02's `model.gcnn` with `H1` grafted in (first 24 bytes
   removed). In its copy of run-02's `checkpoint/state.json`, `snapshots` keeps
   those eight, `checkpoint[1][0]` becomes that file's SHA-256, and `recipe`
   (with the new `start_sha256`) is replaced by the one a `--iterations 0` run
   with the pilot's flags and `START` writes to its `whole.json`.
2. #753 pilot to stage A: `graft-null` `E1` into the pilot's `model.gcnn`.
3. Stage A to stage B: `graft-null` `E1` into stage A's `model.gcnn` again,
   which discards the Null network stage A had trained.
4. Stage B to `whole-run-03`: `graft-null` the current expert (the training
   command above with T-13) into stage B's `model.gcnn`.

To continue a run with a grafted model or other flags, copy its directory and,
in the copy, write the model file without its first 24 bytes to
`checkpoint/<name>/weights.bpk` (`<name>` is `checkpoint[0]` in
`checkpoint/state.json`), put that file's SHA-256 into `checkpoint[1][0]`, and
change the flags' fields under `recipe.hyper` in the same JSON.

Without `--contract-norm` the pool's results reach the declaration unscaled; in
stage B the learner declared Null in 262 of 4,128 games and won 157 (60 %,
against the mixed pool).

**Result of `whole-run-03` (2026-12-28): not shippable.** 1,000 iterations (to
12,824; model SHA-256
`30a66e2d17a0e32c54d856c21081de9c4f9acd34a1bc3495efd4ce4b094c8cb8`), then the
evaluation fixed before the run:
`ladder run --no-classic --engine "whole=nn:MODEL@strong+ak" --engine
strong=strong --deals 2000`. Shipping needs at least +3 points per seat-game
with the interval above zero (#717).

`whole` minus `strong`: **−1.53 points per seat-game, 95 % [−3.10, +0.05]**
(`whole` +24.46, `strong` +25.98). The figure covers 1,502 of the 2,000 deals:
498 exceeded the default 300 s deal limit twice and have no outcome. #814
accepts the run as measured, without a rerun: the excluded deals would have to
average +16.7 for `whole` to lift the total to +3, and the Strong it was
measured against is due to be replaced (#804). They need not be a random
sample, so −1.53 is a figure for the finished deals only.

| Over the finished deals | `whole` | `strong` |
| --- | --- | --- |
| Declarer games (won) | 3,460 (85.7 %) | 5,378 (80.8 %) |
| Points per declarer game | 75.5 | 55.5 |
| Passes (share of Reizen actions) | 48.7 % | 29.6 % |
| Grand / suit | 55.6 % / 42.7 % | 23.1 % / 76.0 % |
| Null (won) | 1.6 % (36.8 %) | 0.9 % (98.0 %) |
| Hand / Ouvert | 9.5 % / 0.1 % | 5.6 % / 0.9 % |
| Überreizt | 2.3 % | 0.1 % |
| Kontra per defender game | 2.8 % | 1.7 % |
| Re per Kontra faced | 42.6 % | 27.0 % |

Declarer contract shares are of each engine's own declarer games.

- Null on suitable hands: `null-diagnose --deals 200 --seed 81426` declares
  Null in 175 (won 98, 56 %), forced Null won 114 (57.0 %). Before the long run
  the expert gave 109/200 on seed 753 and 111/200 on the fresh seed 81425
  (#753 pilot: 75/200 and, on seed 81424, 78/200).
- Gauntlet `--games 360 --seed 8144 --null-filter`: `whole` +16.1 points per
  seat-game, `strong` +23.5; no Null among 129 declarations.
- Runtime, wall clock: 39 h 52 min for the run (estimate 14 h or more), 17 h
  54 min for the ladder, `null-diagnose` and gauntlet (ladder estimate 6 h 47 min).

**Weakest phase: Reizen.** `whole` passes far more often and declares about two
thirds as many games as `strong`. It earns more per declarer game, which does
not make up for the games it leaves to the other side. **Next training step (#910):**
a bounded pilot that makes the learner bid more (for example a floor on its
declare share, as the declaration entropy floor does for contracts), judged on
paired ladder deals before any long run. Its Null games on normally dealt
hands (won 36.8 %) stay a second gap; the suitable-hand checks above do not
cover them.

## Target measurement record

Use the exact release archive and its extracted installation on the machine
being assessed. Keep the raw output alongside the record, outside the source
checkout. On Linux, collect the following identification before measurement:

```sh
uname -srmo
lscpu
lspci -nn | grep -Ei 'vga|3d|display'
sha256sum RELEASE_ARCHIVE INSTALLED_EXECUTABLE assets/models/*.gcnn
wc -c RELEASE_ARCHIVE INSTALLED_EXECUTABLE assets/models/*.gcnn
```

Replace the uppercase paths with the actual archive and installed executable;
run the last two commands from the installation directory. Record unavailable
commands or devices explicitly, and identify which graphics device was used.
On Windows, record equivalent OS, CPU topology, graphics, file SHA-256 and
byte counts using native system tools. A six-core CPU and integrated graphics
alone do not identify the named target: record the machine's identity and
confirm it against the intended target. Label every other machine **proxy**.

For each run record the date, target/proxy classification, machine identity,
OS, CPU model, sockets, physical cores, logical CPUs, graphics, memory,
power mode, load and contention; release commit, build command and features;
archive, executable and model hashes and byte counts; installation and model
source; engine, level, scenario, sample count and exact commands. Record cold
start, warm decision and debriefing latency with units and distributions, and
process total and incremental RSS with baseline, sampling method and units.
State whether cold means a fresh process or also a cleared OS cache. Record
failures, missing data and limitations rather than filling gaps from another
host. Retain raw observations and the aggregation method. Package size is the
archive byte count; do not confuse it with extracted or model size.

For a Linux RSS comparison, start the installed app in a fresh process with a
separate, documented user-data directory and Classic selected. At the same idle
screen before any learned engine is selected, sample the app process RSS; this
is the baseline, including the GUI and shared libraries. Keep that process and
screen, select the learned engine and exercise the recorded scenario, then
sample again at the corresponding idle point. For example, with the app PID:

```sh
date -u +%FT%TZ
ps -o pid=,rss=,args= -p PID
```

Replace `PID` with the verified installed executable's process ID. Save every
timestamped sample; `rss` is in KiB on Linux. Report the post-scenario total
and its signed difference from that process's baseline, not a model-only
allocation or peak. Repeat in fresh processes and report individual pairs and
their distribution. Record the sampling points, settings and any background
work; if a process exits, a sample fails or the engine falls back, invalidate
that pair. A point sample can miss transient peaks; use a documented sampling
interval and retain the time series if reporting a peak. Do not subtract RSS
values from different processes or treat shared pages as private memory.

The existing [release package smoke](release-test-plan.md) verifies behaviour,
not these timings or memory measurements. The source-tree latency examples
are diagnostics, not packaged-app measurements.

`scripts/package-measure.py` is the packaged driver (Linux). From the RC build
directory that holds the archive and `persistence-probe`:

```sh
python3 -B scripts/package-measure.py ARCHIVE --out NEW_DIR \
  --classification proxy --machine "PROXY: description" --runs 5
```

It verifies and installs the archive, records identification, hashes and byte
counts, and runs the probe's `measure` scenario in fresh processes (Easy
opponents, seed 7: cold start to the first Neural card-play decision, later
warm decisions, one full learned-order debriefing). Any model fallback
invalidates the run. RSS is the `ps` KiB sample of the same probe process at
the Classic baseline and after the scenario, as above; `runs.jsonl` keeps the raw
observations, `measurement.json` the record and distributions. Limits: it
measures the probe linked to the package's skat-app build; cold is a fresh
process with a warm OS cache; power mode and contention are not controlled.
With `--gui-delay SECONDS` (run under an X display of at least 1280x820, e.g.
`xvfb-run -a -s "-screen 0 1920x1080x24"` with `WAYLAND_DISPLAY` unset) it
also starts fresh installed GUI processes per run, Classic (new-series screen)
and Neural (`GRAND_COACH_PACKAGE_NEURAL`, the package smoke's learned
opponent), each closing itself after the screenshot, and polls their `ps` RSS
every 0.25 s (`gui.jsonl`, `gui_rss`). That is the GUI-process RSS of the
smoke scenario, not of an interactive played game; the sampled maximum is not
a kernel peak. A GUI process that has not exited 60 seconds after the requested
delay is stopped and the run is invalid. Windows is recorded with native tools,
not this driver.

Proxy validation of the procedure (2026-11-27, Intel Core i9-10900K, 10 cores
/ 20 threads, **not the target**, so no target evidence; RC built from
`3d119f2`, rustc 1.99.1, 5 runs): cold start 24.2-25.1 ms; warm decision
median 0.146 ms, p95 0.189 ms (95 decisions); debriefing 875-954 ms; RSS
after the scenario 248,164-265,348 KiB, delta from
baseline 244,000-260,976 KiB. Raw files:
`grand-coach-data/studies/2026-11-27-packaged-measure-proxy/`.

GUI-process proxy run (same host, Xvfb software rendering, RC `f8d5440`,
5 runs, `--gui-delay 5`): Classic GUI RSS median 121,396 KiB (120,484-132,608);
Neural GUI RSS at exit median 306,748 KiB (286,628-310,004), sampled maximum
median 329,688 KiB (320,332-347,796). Software GL is included, so this is not
target evidence either. Raw files:
`grand-coach-data/studies/2026-11-27-packaged-measure-proxy-gui/`. Target
measurements (`--classification target`) are not planned: the board decided
on emulation instead of a physical device.

### Emulated target profile (#423)

**Emulated target profile on i9-10900K, not physical target hardware**; never
target evidence and no strength or level-ordering claim. `scripts/emulated-target.py`
applies the profile and runs `package-measure.py` under it (always `proxy`):

```sh
python3 -B scripts/emulated-target.py --check   # verify profile, measure nothing
xvfb-run -a -s "-screen 0 1920x1080x24" env -u WAYLAND_DISPLAY \
  python3 -B scripts/emulated-target.py ARCHIVE --out NEW_DIR --runs 7 --gui-delay 5
```

Profile: CPU affinity to physical cores 0-5, one thread per core
(`taskset -c 0-5` equivalent, inherited by all children; the script refuses
a selection whose cores share an SMT sibling). SMT cannot be switched off
without root, so siblings 10-15 stay online for other host processes. No clock
cap (cpufreq needs root). GUI processes get
`DRI_PRIME=pci-0000_00_02_0` (Intel UHD 630, `/dev/dri/renderD128`); the iGPU
claim is only made if `/proc/PID/fdinfo` of the GUI shows `drm-pdev`
`0000:00:02.0` with render-engine time. `/proc/loadavg` is stored before and
after every run in `runs.jsonl` and `gui.jsonl`.

Measurement (2026-11-29, Fedora, Linux 7.3.4, rustc 1.99.1, 7 runs, archive
from commit `e0679280a4e2`, SHA-256 `62f41ceaf5c8…105846eb`, 19,697,030 B;
installed executable 26,427,000 B; `card-play.gcnn` SHA-256 `6eeb33593eb1…69def75`,
5,621,708 B; both shipped models 5.6 MB each). Median (min-max):

| Measure | Value |
| --- | --- |
| Cold start to first Neural decision | 24.0 ms (23.8-25.7) |
| Warm Neural decision (133 decisions) | 0.144 ms median, p95 0.191, max 0.375 |
| Debriefing, learned order | 991 ms (947-1,075) |
| Probe RSS after learned scenario / delta over Classic baseline | 131,228 KiB (122,684-131,484) / 126,984 KiB (118,376-127,180) |
| GUI RSS, Classic at exit | 119,348 KiB (118,928-130,004) |
| GUI RSS, Neural at exit / sampled maximum | 203,476 KiB (183,520-217,312) / 242,724 KiB (235,112-251,044) |

Incremental learned RSS in the GUI is therefore about 82 MiB at exit
(median difference; separate processes, indicative only). Hybrid is measured
separately below.
The probe's pre-play model is not exercised.

Limitations: **iGPU rendering was not achieved.** On the host session
(`:0`, also Wayland) the packaged GUI opens `renderD128` (i915) but never
presents a frame: no screenshot within 25 s, no render-engine time, in both
the X11 and Wayland cases, with and without `DRI_PRIME` (so not caused by it;
the session is non-interactive and no nested compositor is installed). The GUI
figures therefore come from Xvfb with Mesa software rendering and the script
records `igpu_proof.proven: false`; GPU-related timings and memory are
not represented. Host was shared: 1-minute load 4-13 during the runs
(the other host jobs can use the SMT siblings of cores 0-5), no clock cap,
turbo active. Cold start keeps a warm OS cache. Raw data:
`grand-coach-data/studies/2026-11-29-emulated-target/`.

Hybrid warm latency (2026-11-29, same host and profile, 7 runs, archive from
commit `0e27dfa31a0c`, SHA-256 `aba1a55b1fa2…dc0dd107`, 19,697,048 B; the
`card-play.gcnn` hash and size are unchanged). The probe's `measure hybrid`
mode runs fresh Hybrid processes (same Easy/seed-7 scenario, any model
fallback invalidates the run); the driver stores them in `hybrid.jsonl`.
Neural, re-measured in the same run, was unchanged (0.147 ms median, 24.7 ms
cold start, debriefing 982 ms, GUI Classic/Neural RSS at exit 120,492 /
202,080 KiB). Hybrid, median (min-max):

| Measure | Neural | Hybrid |
| --- | --- | --- |
| Cold start to first card-play decision | 24.7 ms (24.0-38.8) | 26.6 ms (26.5-27.5) |
| Warm decision (133 decisions), median / p95 / max | 0.147 / 0.172 / 0.244 ms | 2.95 / 5.06 / 5.11 ms |

Hybrid's warm decisions are about 20 times slower than Neural's, as its
ordinary-search verification of the network's proposals runs on top of the
network; both are well under a second per decision. Hybrid RSS and debriefing are not measured separately (the
debriefing does not depend on the opponent engine). Load: 1-minute load
average 16.5 throughout the Hybrid runs (shared host; no isolation). Raw data:
`grand-coach-data/studies/2026-11-29-emulated-target-hybrid/`. No strength or
level-ordering claim follows from these timings.
