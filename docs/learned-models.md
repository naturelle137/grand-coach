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
Kontra (training only; the public level keeps the D-40 rules). `verify` and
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

**Null diagnosis.** `nn-train null-diagnose MODEL --deals 200 --seed 753
--max-risks 1` samples low hands with at most one unsafe suit. It forces the
learner to win bidding, lets it choose Hand and discard, and compares its
sampled declaration with a forced Null against Strong defenders. It also
plays that forced Null with Strong as declarer. The report includes the
number of suitable deals actually found; this is a targeted diagnostic, not
an estimate of contract frequency in ordinary play.

For a copied `whole-run-02` iteration 269 model, all 200 deals reached the
declaration: the learner chose Null once (no Ouvert), with mean Null policy
mass 0.0041 versus 0.4087 for the sampled choice. Forced Null won 56/200;
Strong won 101/200 from the same prepared hands. These measurements expose
both declaration collapse and weak Null play, but do not establish a single
cause or a fix.

**Where Null is lost (#753).** In the run-02 model (curriculum recipe, copied
at iteration 1,055) 300 Null-risk deals (`Sparse::NullRisk`, see below) with
the opponents passing gave: the learner bid in 72 % of them, but at the
declaration the rules of thumb choose Null in only 8 % (the pick-up and
discard change the hand), so the learner met few declarations a Null reward
could train. Two separate causes remain: (1) the declaration head put 0.4 %
on Null, and with free bidding Null deals are rare in the pool, so PPO never
saw Null; (2) Null card play is weak: from the same prepared hands the
learner wins a forced Null 22–28 % of the time (sampled or greedy), Classic
Strong about 50 %. The two do not move together: a model that declares Null
44 % of the time on suitable hands still wins about a quarter of them.

**Null flags (#753), all off by default** (old recipes stay valid):

- `--null-deal-share X`: a share X of the games is dealt so that a learner
  seat holds a hand the rules of thumb play Null with (`Sparse::NullRisk`: at
  most one risky suit, `skat_analysis::hand::null_risks`); it is drawn before
  `--sparse-share`.
- `--null-free-bid`: in those deals the opponents pass at the bidding, so the
  learner reaches the declaration.
- `--null-anchor W`: cross-entropy weight, not decaying with the anchor, towards the plain
  Null declaration on declaration rows where the declarer's ten cards have at
  most one risky suit (the rules of thumb's own Null threshold).
- `--null-card-anchor W`: the same towards Classic Strong's card (from the
  learner's own view) on every card row of a Null game.
- `--null-plan`: in the Null deals the declaration is fixed to Null where the
  Null anchor applies. Planned rows are logged (`null_planned`), keep their
  anchor and get no PPO advantage.
- `--null-card-protect`: Null-game card rows get no PPO surrogate, entropy
  bonus or KL pull towards the reference, only the Null card anchor and the
  supervised epochs below.
- `--null-filter`: the learner's Null and Null Ouvert announcements are not
  legal on a hand with more than one risky suit (the declaration is
  restricted before sampling, so PPO sees a consistent masked policy).
- `--null-card-epochs N`, `--null-warm-games G`, `--null-card-lr-scale X`:
  N extra supervised epochs per iteration over the Null card rows alone, fed
  by G extra warm-up games (Null deals, free bid, planned Null) that are
  neither logged nor in the PPO update.

`whole.json` logs `contracts.null_won` (Null games, Ouvert included, won),
`null_safe` / `null_safe_won` (the Null games whose declarer's hand has at
most one risky suit, and those won),
`null_teacher_rows` and `null_planned`. `null-diagnose` also reports the
forced Null played greedily.

**Pilots.** Copies of the live run-02 checkpoint (iteration 1,055; weights,
optimizer, snapshots, hash-verified; only the recipe changed in the copy),
run-02's flags plus the ones below, 20 iterations, `--cpus 4` at idle
priority. Last 10 iterations; the run-02 reference is its 50 iterations
before the copy (Null 0.7–0.8 % of declarations, pass rate 38–41 %, Strong
gauntlet mean 28–31 points, 4–5 gauntlets of 12 deals each, so about ±5
noise).

| Pilot flags (besides `--null-deal-share 0.25 --null-free-bid`) | Null + Ouvert share | Null won | Pass rate | Strong gauntlet |
| --- | --- | --- | --- | --- |
| `--null-anchor 0.3 --null-card-anchor 3` | 8.6 % (120/1392) | 22.5 % | 37.5 % (ref. 38.4) | 32.6 (ref. 27.9) |
| `--null-anchor 0.06 --null-card-anchor 3` | 4.2 % (58/1385) | 25.9 % | 37.3 % (ref. 40.5) | 30.9 (ref. 31.1) |
| `--null-anchor 0.03 --null-card-anchor 3` | 2.5 % (34/1369) | 44.1 % (15/34) | 38.4 % (ref. 39.8) | 32.1 (ref. 28.2) |
| `--null-anchor 0.3 --null-card-anchor 1 --null-plan --null-card-epochs 20 --null-warm-games 200`, share 0.1 | 9.6 % (117/1225; 81 planned) | 28.2 % | 42.1 % (ref. 37.9) | 22.3 (ref. 30.6) |

Result: the declaration collapse is fixed (Null 0.7 % to 4–9 % of the
learner's declarations, all sampled by the learner except where `--null-plan`
is named) without a loss in pass rate or in the Strong gauntlet at this noise
level. The **Null win rate stays below 50 %** (22–28 % at 4 % share or more;
the 44 % row is 15 games and its share misses 3 %): the Null card play does
not learn from 20 iterations, with the Strong card anchor, with supervised
epochs on 200 warm-up games per iteration, or with a 5-fold learning rate
for them. Planned declarations and warm-up games give more Null games, not
better ones. The remaining work is Null card play itself, for example a
Strong-labelled Null position set trained with `nn-train train` before the
whole-game run; the next long run must not start from these flags alone.
`null-diagnose` on the 200 suitable deals (seed 753, at most one risky suit):
the live run-02 model (iteration about 1,055, copied) already declares Null in
23.5 % of them (forced Null won 22.0 %, greedy 24 %), the `--null-anchor 0.06`
pilot model in 34.5 % (forced Null won 25.0 %, greedy 21.5 %; Strong 55.5 %).
The 0.4 % of iteration 269 had partly healed on its own in the long run, but
Null stayed at 0.7 % of ordinary declarations because those hands are rare and
the Null card play loses.
Averages of Seeger-Fabian points fell by about 5 per seat-game in the pilots
(Null losses cost points); the gauntlet does not show it.

**Supervised Null card play (#753).** `nn-train generate --table null-teacher`
deals searched Null-suitable hands (at most one risky suit), forces the
opponents to pass and the seat to declare a plain Null; every card row is
Classic Strong's. `nn-train train --start MODEL` fine-tunes from a model file
(the recipe holds its hash). With 4,000 such deals and 8 epochs the forced
Null won 45/200 in `null-diagnose`; 80 epochs 68/200 (Strong 109/200).
Fresh-optimizer 20-iteration whole-game pilots from these models reached Null
wins of 21–30 % at 4–5 % share (80 epochs: 11/59), pass rate 33–35 %. Two
variants did not help and were removed: a Null-specific discard anchor and a
declarer weight on the policy loss. **Acceptance (Null won at least 50 % with
Null + Ouvert at least 3 %) is not met**; the pilots were not resumed from a
checkpoint copy, so they are not acceptance runs. No long run until Null card
play wins more than a quarter of the Null games it declares.

Larger step and more data (same recipe, `--start` run-02 iteration 2,375,
`--hidden 384 --layers 4`): `--lr 2e-4` instead of 3e-5 lifts validation
agreement with Strong from 69 % to 79 % (4,000 deals, 60 epochs; it plateaus
and then overfits from about epoch 40). `null-diagnose` (200 deals, seed 753):
forced Null won 77/200 (38.5 %; Strong 106/200), declaration share 8.5 %.
Training on 6,700 deals (a second table, seed 7532, cut at the generator's
30-minute cap) gave 81 % agreement but the same 72/200 (36 %): the limit is
what the network can infer from its own view, not the amount of data. The
20-iteration whole-game pilot from the 4,000-deal model (`--null-deal-share
0.25 --null-free-bid --null-anchor 0.06 --null-card-anchor 3`, run-02 recipe
otherwise, `--cpus 4`, idle priority) reached in its last 10 iterations
Null + Ouvert 3.8 % of declarations (53/1,402), **Null won 24.5 % (13/53)**,
pass rate 35.1 % (run-02 reference 38–41 %), gauntlet means -0.7 and 28.1 (two
gauntlets of 12 deals). So the whole-game phase loses most of the supervised
gain (38 % forced, 24 % in the pilot) and the 50 % goal is still not met;
the declaration share is.

Protecting the Null rows (`--null-card-protect --null-card-epochs 3
--null-warm-games 100 --null-card-lr-scale 0.5`, same pilot recipe and start
model): the supervised gain now survives the whole-game phase (`null-diagnose`
after the 20 iterations: forced Null won 80/200 = 40 %, Strong 118/200;
declared Null in 31 % of the suitable deals), but the games of the run still
lose: last 10 iterations Null + Ouvert 4.9 % of declarations (68/1,394),
**Null won 19 % (13/68)**, pass rate 36-37 %. So PPO erosion is not the
cause of the 24 % in the pilot; the learner's Null declarations in ordinary
deals (hands outside the Null-risk filter, pool opponents) lose where the
forced Null on suitable hands wins 40 %.

Declaring Null only inside the filter (`--null-filter`, #753): same pilot
recipe and start model (`pilot-753-h1`, fresh optimizer, `--cpus 4`, idle
priority), 20 iterations, last 10 iterations:

| `--null-anchor` | Null + Ouvert share | Null won | Pass rate | Strong gauntlet (4 gauntlets of 12 deals) |
| --- | --- | --- | --- | --- |
| 0.06 | 2.6 % (36/1,401) | 61 % (22/36) | 35.8 % | 15.9 (-5.6, 6.4, 30.1, 32.6) |
| 0.08 | 3.9 % (54/1,397; 4 Ouvert) | 53.7 % (29/54) | 36.9 % | 13.2 (-5.6, 18.1, 30.1, 9.2) |
| 0.1 | 3.5 % (48/1,385; 2 Ouvert) | 50.0 % (24/48) | 36.3 % | -0.6 (-5.6, -16.0, 26.8, -2.6) |

Run 02's last 50 iterations: pass rate 38-41 %, gauntlet mean 22.3 (five
gauntlets). The root cause of the lost Null games is therefore the learner's
Null declarations on hands outside the filter: with all Null games inside it
(`null_safe` equals `null`) the Null win rate is 50-61 % where it was 19 %.
Null share and win rate meet the goal at `--null-anchor 0.08` and 0.1; pass
rate is 1-2 points and the gauntlet nominally below run 02 (12-deal
gauntlets: standard error about 15 points, so the gauntlet cannot separate
the three pilots). Command (`--null-anchor 0.08`): the pilot recipe of the
previous paragraph plus `--null-filter`.

**Larger gauntlet (#753).** `nn-train gauntlet MODEL --games 360 --seed 7272
--cpus 8 [--null-filter]` plays a finished model against Strong on as many
deals as asked (the first deals are the same whatever `--games`); with
`--null-filter` a run's gauntlets are filtered too. The `--null-anchor 0.08`
pilot was rerun (`pilot-753-q1`, seed 7272, reproduces 54/1,397 Null + Ouvert
and 29 Null wins) and every model played 360 deals (540 seat-games, standard
error about 4 points):

| Model | Null + Ouvert (last 10 it.) | Null won | Gauntlet points |
| --- | --- | --- | --- |
| run 02, iteration 2,375 (base of the supervised start) | - | - | +12.5 |
| run 02, final (iteration 11,709) | - | - | +16.3 |
| supervised Null start (`--lr 2e-4`, 4,000 deals) | - | - | -26.2 |
| q1: that start + 20 iterations, `--null-anchor 0.08 --null-filter` | 3.9 % | 53.7 % (29/54) | -3.5 (filtered -0.4) |
| q2: run-02 iteration 2,375 + 20 iterations, same flags | 2.8 % (41/1,474) | 46 % (19/41) | +9.2 |
| q3: as q2, `--null-anchor 0.15` | 2.7 % (39/1,466) | 41 % (16/39) | +6.5 |

Pass rate in the last 10 iterations 36-37 % in all three (run 02: 38-41 %).
The 12-deal gauntlets in the earlier table were too small: the supervised start
costs about 40 points against Strong (its card play is worse outside Null),
and 20 iterations win back only part of it (q1 stays 16 points below its base
without declaring any Null in the gauntlet, so Null losses are not the cause).
Starting from the plain run-02 model keeps the gauntlet but not the Null share
and win rate. **No pilot meets share, win rate and gauntlet together.**

**Mixed supervised start (#753).** `nn-train train` takes several data
directories, so the start can mix Null rows with ordinary Strong rows without
new code: `nn-train train OUT T-11-null-16k T-9-14k --start RUN02_2375.gcnn
--hidden 384 --layers 4 --lr LR --epochs 12 --batch 512 --seed 7533` (6,700
Null deals plus 14,368 ordinary `strong-ak` deals, 397,507 training rows, card
rows only). Every model below played 360 deals with `--null-filter` (seed 7272,
Strong gauntlet base: run 02 iteration 2,375 +12.5) and `null-diagnose` on 200
suitable deals (seed 753):

| Start `--lr` | Validation agreement | Forced Null won | Strong gauntlet |
| --- | --- | --- | --- |
| 2e-4 (22 epochs, plateau stop) | 82.5 % | 73/200 | -35.9 (unfiltered -37.2) |
| 5e-5 (12 epochs) | 82.2 % | 50/200 | -21.0 |
| 1.5e-5 (12 epochs) | 81.1 % | 51/200 | -7.5 |

The ordinary rows do not protect ordinary play: the start imitates Strong, and
the RL model it starts from already beats Strong by 12.5 points, so every step
towards Strong's card play costs gauntlet points in proportion to its size
while the forced Null win rate stays at 25-37 %. The 20-iteration pilot from
the 1.5e-5 start (`pilot-753-m3`: run-02 pilot recipe of q2, `--null-anchor
0.08 --null-filter`, `--cpus 4`, idle priority; last 10 iterations) gave Null +
Ouvert 4.0 % of declarations (57/1,418; 4 Ouvert), **Null won 34 % (18/53)**,
pass rate 30-40 %, gauntlet +6.5 on 360 deals (q2: +9.2). Share and gauntlet
are near run 02, the Null win rate misses 50 %. Supervised imitation of Strong
cannot lift Null card play without costing ordinary play; the next long run
still must not start from these flags alone. Remaining options: Null rows
labelled by the start model itself for the ordinary part (self-distillation),
or a separate Null network head.

**Self-distillation (#753).** `nn-train train ... --self-label DIR --start
MODEL` replaces the policy target of the rows loaded from `DIR` by the start
model's own softmax over the legal actions (value and option targets stay),
so the ordinary rows pin the start model's play while the Null rows imitate
Strong. Same data and recipe as the mixed start (`T-11-null-16k` plus
`T-9-14k` self-labelled, `--hidden 384 --layers 4 --epochs 12 --batch 512
--seed 7533`, 397,507 rows); `null-diagnose` on 200 suitable deals (seed 753):

| Start `--lr` | Forced Null won | Strong as declarer | Declared Null (free) |
| --- | --- | --- | --- |
| 2e-4 | 66/200 (33 %) | 106/200 | 49/200 |
| 5e-5 | 53/200 (26.5 %) | 111/200 | 88/200 |

The `--lr 2e-4` start played the 360-deal filtered Strong gauntlet at -14.3
points (base +12.5; it declared no Null there). This is inside the 25-37 % of the plain mixed starts, so self-labelling the
ordinary rows does not lift Null card play: the limit is not forgetting of
ordinary play but what the shared network represents for Null from its own
view. No pilot was run from these starts. The remaining option is a separate
Null network head (new model format and runtime, D-07/D-11 review) before any
long run.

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
