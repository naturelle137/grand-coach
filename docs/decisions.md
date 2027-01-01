# Decisions

Each entry states the decision as it holds now. To change a decision, edit
its entry in place and set "Changed" to the date of the edit; history stays
in git, not here. New fundamental decisions take the next free number;
numbers are never reused. Routine implementation details belong in code,
PRs and the focused references (architecture, analysis, AI, coach, testing).

## Product and rules

| No | Changed | Current contract |
|----|---------|------------------|
| D-02 | 2026-10-29 | Rules: ISkO, all ISkO game types. Only exception: Kontra/Re (D-03). |
| D-03 | 2026-11-01 | Kontra/Re as a switchable option, following the common German pub Skat variant (esp. the rules of the Online-Skatclub). [Details](#d-03-kontrare). |
| D-04 | 2026-10-29 | No Ramsch, no Bock. If all pass, the hand is thrown in. |
| D-05 | 2026-10-29 | Scoring Seeger-Fabian. Series with fixed length and free play. |
| D-06 | 2026-10-29 | Use deterministic seeds to support same-deal attempts and planned replay with coach comments. |
| D-26 | 2026-11-01 | Kontra eligibility and timing as encoded in the engine. [Details](#d-26-kontra-eligibility-and-timing). |
| D-28 | 2026-11-01 | Rule interpretations encoded in `skat-core`, with the ISkO sources used. [Details](#d-28-rule-interpretations-in-skat-core). |
| D-31 | 2026-11-01 | The series maps seats to players, rotates the dealer and counts thrown-in deals. [Series rules](#d-31-series-semantics). |

## Architecture

| No | Changed | Current contract |
|----|---------|------------------|
| D-11 | 2026-12-23 | Rust workspace and Burn 0.22.1. Use Flex for offline CPU inference and train outside the app on CPU or Vulkan. Godot/gdext is the sole frontend (D-79). A model file may carry a separate Null card-play network (file format 3, inside the D-63 size limit); the net itself selects it from the permitted-view features, so callers and the information boundary are unchanged, and builds without it refuse the file and fall back to Classic (D-07). [Format and training](learned-models.md#whole-game-self-play-723-part-of-717). |
| D-12 | 2026-10-29 | Frontends talk only to `skat-app` (commands, events, view models as plain data types). No frontend code in engine, analysis, AI or coach. |
| D-20 | 2026-10-29 | Cards as index `0..32`, card sets as `u32` bitset (`CardSet`). See [architecture.md](architecture.md). |
| D-21 | 2026-10-29 | `skat-core` is one state machine (`Game` with a `Phase` enum) offering `legal_actions` and `apply`; `apply` validates before mutating, so rejected actions leave the state unchanged. Errors are structured enums without texts. |
| D-22 | 2026-10-29 | A game is described by seed, rule config and action sequence. Dealing is the only randomness in the core and uses `rand_chacha::ChaCha8Rng` (D-28.8). |
| D-23 | 2026-11-01 | Ordinary AI and coach receive a PlayerView. Mephisto explicitly takes the full Game. God Mode uses an OmniscientView for open cards and known-deal analysis. |
| D-24 | 2026-10-29 | Game value, Überreizen and Seeger-Fabian are pure functions over a finished game; series bookkeeping lives outside `skat-core`. |
| D-25 | 2026-10-29 | Public core data types derive `serde` traits behind the cargo feature `serde`. |
| D-34 | 2026-12-25 | Minimum Rust version 1.95, checked by the MSRV job and used for RC packages. CI and local development use the one version pinned in `rust-toolchain.toml`, raised on purpose. |

## Analysis and opponents

| No | Changed | Current contract |
|----|---------|------------------|
| D-07 | 2026-11-18 | Classic is the default. Ordinary tables select the engine independently of per-seat levels; experimental Neural admits seeded Easy/Medium/Strong temperature profiles with matching Classic fallback. Legacy greedy-policy-1 recordings/tables retain Strong fallback. Freeze model identity/load failure per session and record it in format 2; keep legacy format 1 readable and fall back visibly in practice if identity is unknown or different. Learned engines use permitted views. Calibrate learned strength by level before claiming ordering; uncalibrated options remain experimental. [Selection and remaining work](learned-engine-selection.md). |
| D-35 | 2026-11-01 | The frontend paces opponents through AdvanceOpponent. The baseline uses the shared rules of thumb and plays legal actions. |
| D-37 | 2026-10-29 | Sample deals consistent with public constraints, weight bidding evidence, evaluate continuations and settle through skat-core. [Analysis](analysis.md). |
| D-38 | 2026-10-29 | Bound each search task by nodes and combine parallel results in deterministic order. Deadlines are an explicit cancellation mechanism. [Budgets](analysis.md#budgets-and-determinism). |
| D-39 | 2026-11-01 | Interactive pre-play estimates are coarse. Account for uncertainty when comparing options. |
| D-40 | 2026-12-05 | Classic levels use rules of thumb before card play and for Kontra. Perfect double-dummy defenders led to excessive passing and costly Kontras when search controlled those decisions. Keep Re and card play searchable. Imitating that search does not give a usable learned Kontra either ([no-go, #422](ai.md#learned-kontrare-round-422)). [Profiles and calibration](ai.md). |
| D-41 | 2026-11-01 | Goldfish forgets older cards. Mephisto sees the full deal, with privileged access explicit in its API. Use the special deck and table only in that mode. [Table behaviour](ai.md#mephisto). |
| D-62 | 2026-11-01 | God Mode plays against Mephisto, reveals the deal to the human and coach, and allows hiding the open cards. Use the dedicated blue table, faces and back. Localise suit names to match visible symbols and keep the usual suit name in brackets for replacements. |
| D-77 | 2026-11-17 | Experimental hybrid screening has a distinct model-identified result type; unsearched options stay unvalued and cannot enter Classic reliability predicates. [Backend contract](analysis.md#hybrid-proposals-experimental-76). |
| D-79 | 2026-11-30 | Godot is the sole frontend; egui, its dependencies, checks and distribution paths were removed in #524 after the parity checklist was verified. This superseded the retention requirement in #14. The Godot package built by `scripts/package.py` is the default portable package. `crates/gui-godot` (gdext 0.5.5) is the only crate with Godot types. A Godot-free adapter passes the serde forms of `skat-app` commands, views and events as JSON; opponent work is generation-tagged and cancelled on restart/stop. No lower-layer change; parity tracked in [godot-parity.md](godot-parity.md). |
| D-63 | 2026-11-12 | Keep offline model weights in git under assets/models/ with a training manifest, SHA-256 and model card (CC BY-SA 4.0). Keep training data outside git. Phase 2 ends after reinforcement learning and selection of one or two models. Each model file must stay below 10 MB. One active optional Neural file uses the [reversible operational v2 selection](neural-operational-selection.md), independent of the unchanged historical Phase 2 no-go; Classic stays default. A second experimental all-phase imitation file `pre-play.gcnn` (#74) is selectable only as the opt-in learned pre-play engine. [Runtime and selection](learned-models.md). |
| D-64 | 2026-11-12 | Offer the counting aid and in-game counting questions as two independent, default-off settings, derived only from the human's permitted view in `skat-analysis`. While a question is pending, the decision and coach are held back. Aid is hidden unless explicitly restored or visible assistance was selected; support is recorded. Focused retrieval (#48) reuses that snapshot and lifecycle with explicit support levels and plain in-memory events. [Counting aid and quiz](coach.md#counting-aid-and-quiz-d-64). |
| D-65 | 2026-11-12 | M7 recordings are explicit privileged plain data in `skat-app`, captured after successful shared core transitions and reconstructed in isolation through the core. Version format and replay semantics separately, validate original deal/seed and completion, retain completed games apart from scores. Bounded format-1 local files use exclusive creation with no overwrite, full semantic validation and an isolated read-only recording window. No cross-version seed stability or session resume. [Recording contract](architecture.md#privileged-recordings-in-skat-app-d-65). |
| D-66 | 2026-11-20 | Same-deal practice is a separate one-game `Session` built by `Session::start_practice` from a fully validated recording before bidding, with its exact cards, rules, game number, dealer, seats, table mode and opponent seeds; recorded actions are never replayed. It is never scored, recorded or exported, cannot deal another game, and rejects other sessions' results by lineage. The frontend parks the live table with its pending work and restores it unchanged. Coach samples as the original series; the quiz uses its own practice stream. A finished attempt may be compared with the original read-only and in memory, without ranking. [Practice contract](architecture.md#same-deal-practice-d-66). |
| D-67 | 2026-12-26 | Coaching a recorded decision is on demand, one human decision and one analysis at a time, through the shared `skat_coach::advise`/`review`. The default perspective is the human's historical permitted view before the action, sampled with a fixed seed derived only from that view. Every closed-view coach analysis, live and in the post-game review, uses that same seed, and a discard is compared on at least the interactive number of deals, so advice, review and recording review agree (2026-12-26). Hindsight (`advise_known` in the recorded deal) is a separate, deliberately requested and persistently labelled model comparison, never proof of a mistake. Replay jobs and results are their own types bound to the opened recording, request generation, decision, perspective, budget and seed; they never enter live coach, opponents or practice. Revealing cards for display never changes the perspective. [Replay comments](architecture.md#historical-and-hindsight-replay-comments-d-67). |
| D-68 | 2026-11-13 | Open display is an independent series choice, `SessionConfig::display` (`TableDisplay::Closed` by default; serde default, a closed table is not serialised so format-1 recordings keep their bytes and older files read as closed). It only adds `TableView::open_cards`; opponents, seeds, scores and the live coach's analysis input are unchanged, and `TableView::coach_basis` stays `OwnView`. Only God Mode gives the coach the real deal (`RealDeal`) and always shows every card. Display data (`OpenCards`) and the coach's known deal come from separate session paths. Every session has a unique lineage, so results of replaced sessions, including God Mode, are stale. Practice keeps the recorded display. [Open display](architecture.md#open-display-d-68). |
| D-69 | 2026-12-26 | Opening or entering a game reviews it with the post-game teacher review (D-58, #760), for a completed recording or an entered game (other in-progress files: unavailable). Each recorded human decision with a choice goes through the live coach's own queue, in game order and one analysis at a time, from the permitted view before the action (never hindsight), so items, better choices, reasons and Kontra/Re lines are those of the review after playing that game; each item opens its decision and offers its theme drill. The D-58 moments of the same reviews feed the learning history only. Review jobs/results are their own types bound to opened recording, review generation, decision, budget and seed; results are cached per opened recording until the budget changes. Work is bounded by the coach budget per decision, 20 s per analysis and 120 s in total; cancel and time limit keep the analysed decisions and the review says how many it checked. While it runs, no single comment starts. [Recording review](architecture.md#bounded-recording-review-d-69). |
| D-70 | 2026-12-26 | One local versioned learning history in `skat-app` (`LearningHistory`, format 7) stores the session's and the D-71 training's `RetrievalEvent`s per store-assigned attempt (series, practice, practice retry, training, training repeat); attempt IDs come from a persisted counter that survives reset, never from session lineages or seeds. Events are deduplicated by attempt, opportunity ID and action tag, and an opportunity must fit its attempt kind; no full deal, other hands or recording is stored; D-73 retains bounded permitted-view scoring provenance. New events carry their immutable lesson family and rule version (`LessonRevision`), fixed at the opportunity; answers carry the exact count they were scored against, persisted only with the answer. Missing or inconsistent provenance is refused. The GUI keeps it in `learning-history.json` in the platform data directory, saves atomically after new events, and offers descriptive counts per topic and context with sample-size notes, observed answer categories (exact, too high, too low, unrecorded legacy mismatch, skipped) split by support, opportunities per lesson revision, and per topic the 10 settled responses before the last 10 beside the last 10 in persisted order (from 20 on); no mastery, diagnosis, recommendation or strategic classification. D-74 adds separate descriptive mechanism-response patterns and comparisons; D-76 adds separately persisted explicit live Abstich responses. A damaged or unsupported file is kept unchanged. A separate bounded game log beside it records every finished game (not practice, God Mode or open display; entered club games apart) with the clear mistakes of its post-game review and a detector version; "Mein Skat" reads progress from it and names a change only when it is clear, and its delete button (with confirmation) removes log and history (#867). Format 1/2/3/4/5 files migrate losslessly in memory and are written as format 6 on the next save; format 1/2 events stay unversioned without exact counts; format 1 with training content and format 1/2 with provenance are invalid. [Learning history](architecture.md#learning-history-d-70). |
| D-71 | 2026-11-13 | Focused counting training is plain state in `skat-app` (`TrainingSession`), outside any `Session`: the two focused-retrieval topics, each with versioned fixed fixtures (seeded `Game::new` deal plus a recorded legal action prefix, replayed through `Game::apply`) for declarer and defender. Only the intended seat's `PlayerView` is kept; question, expected answer, help and feedback come from its `Knowledge` through `skat_analysis::counting` as in the quiz, with the existing support levels and sticky assistance. Each presentation is one learning-history attempt (`AttemptKind::Training`), its events identified by `OpportunityId::Training` (fixture and version); retries and repeats are labelled, and no training row is new transfer or mastery. The GUI replaces the table with a training screen; the live table is neither drawn, driven nor changed until return. [Focused counting training](architecture.md#focused-counting-training-d-71). |
| D-72 | 2026-12-25 | Modern table (#134, first built in egui, now Godot): one light look around the dark table; coach left, table and hand in the centre, last trick, Augen and score sheet right in collapsible scrolling sections; settings sit in a panel closed during play. The centre is a Skat table seen from above (#10197): shader-drawn felt, wood rim and floor shadow; the opponents mirrored in the upper corners, the Skat at the top centre, the trick triangle on the table's axis, the own hand lying as a fan on the felt (no separate bar) with the own name plate below it; cards keep the 2:3 proportion of the deck SVGs and cast soft shadows. Card sizes follow the window height and the felt width, so cards and actions stay reachable at 960 × 640; below 560 px the coach and side sections move under the table. The trick triangle lies in the middle of the felt as far as the hand leaves room. A trick runs as at a real table (#831): cards move from their seats, the finished trick waits for a click or a short time and goes to the winner's pile, and only the last trick can be looked at again; the frontend delays what it shows and the opponents, the session is unchanged. `TableView::trick_augen` holds each player's Augen from completed tricks only (never a Skat); the frontend groups declarer and defence and shows them only while its button is held with the mouse or Space/Enter in the game where the hold began and while the window has focus; label, tooltip and accessibility text never contain a concealed number. Only the two opponents are named figures: `skat-app` `FIGURES` has twelve per language pool (six female, six male; four old-fashioned names with weight 2 against 3, together 25 %); `SeriesCast::for_seed` draws two different figures per pool from stream 5 of the series seed, bound to physical seats 1 and 2. Changing the language switches name and portrait together; the cast never touches deals or AI decisions. Names (`figure-<key>` in the Fluent files) and portraits (`assets/portraits/<key>.svg`, generated by `tools/portraitgen`, own work CC BY-SA 4.0, checked against the generator like D-33) are presentation resources keyed by the figure id; the human stays "Du"/"You" without a portrait. |

## Coach

| No | Changed | Current contract |
|----|---------|------------------|
| D-08 | 2026-11-01 | Coach levels: off / on request / important decisions / every move. Text plus figures that are off by default (D-52, D-60). |
| D-09 | 2026-11-13 | Review decisions after play. A warning before a weak move is optional and off by default. Persistent strategic error statistics are planned and will extend the D-70 learning history. |
| D-10 | 2026-10-29 | Plan an optional counting quiz and dedicated practice outside a live game. |
| D-13 | 2026-10-29 | The coach produces structured explanations (text keys + parameters); translation happens only in the presentation layer. |
| D-48 | 2026-11-01 | Use shared utility and uncertainty for weak moves, equivalence and warnings. Hold the selected action for confirmation and execute it at most once. [Policies](coach.md#policies-d-48). |
| D-49 | 2026-12-26 | Reveal help in stages. Early, default, automatic hints and unaided tasks conceal recommendations; D-60 governs requested figures. The explicitly requested opening-lead card of D-81 is a further exception. After card play the debrief may name a better legal card when the comparison meets the stated evidence threshold, with an honest uncertainty fallback. On request in Null or Null Ouvert the coach may name a card: defender and declarer always get one with its reason (D-81). On request after Skat pickup, the coach may name a sampled discard pair and game with a checkable card fact and a close alternative. The legacy bot-rule dialogue is restricted to opted-in developer runs. All legal actions remain playable; no auto-play. |
| D-50 | 2026-12-21 | Use concise, conditional lessons from shared evidence. After play, a reliable score comparison may be explained by a checked pattern in paired hypothetical continuations; distinguish model evidence from known cards and state uncertainty when no pattern is supported. Future practice distinguishes assisted from unaided attempts. |
| D-52 | 2026-11-01 | Figures default off. Put comparisons and assumptions behind debriefing details. When evidence is lacking, show an honest fallback. |
| D-53 | 2026-11-01 | Lesson evidence distinguishes exact observations from samples and tracks sources. Only reliable comparisons support mechanism lessons. [Evidence contract](analysis.md#evidence-for-lessons). |
| D-55 | 2026-11-01 | Teach remaining Trumpf and proven voids from exact evidence, respecting the contract and unknown Skat. |
| D-56 | 2026-11-01 | Teach vulnerability to Abstich and the opportunity for partner overtaking only when jointly feasible under the hidden-card constraints. |
| D-57 | 2026-11-01 | Teach own hand structure and attainable legal values before play. Keep bid coverage distinct from winning chances. |
| D-58 | 2026-12-25 | One optional learner-selected focus. Automatic hints require a teachable situation. Select up to three debriefing moments using lessons, focus and concept diversity. After a live game the post-game review is the only list of decisions (each once, with the better choice and one reason); the moments there only offer one practice button per theme. Coach, review, series and replay texts use no model or sample vocabulary and no decimals ([#812](https://github.com/naturelle137/grand-coach/issues/812)). |
| D-59 | 2026-11-30 | Capture a permitted decision snapshot when the human acts. Reviews use only the cards and history visible then. The coach uses two bounded worker lanes: current decisions and uninterrupted oldest reviews; cancelled/parked live and practice workers share the two-computation bound (internal analysis parallelism remains CPU-count bounded). Coach-off cancels both lanes; new games invalidate them. Classic review ordering is FIFO; optional learned priority never drops decisions or supplies lesson evidence. Priorities are cached per snapshot/action and model hash, invalidated on model switch. Ordinary results retain decision/lineage/budget identity and remain valid across ordering-only switches; cancelled reviews stay queued, new games discard the queue. Incremental verified moments are labelled as a changing selection until all reviews finish. |
| D-60 | 2026-12-21 | Stage 3 requires both enabled figures and a request. Show estimates in neutral legal order. They can reveal model preference. Ordinary stages 1 and 2 keep live options unjudged except the expressly requested recommendations (D-49, D-81). The developer-only guided rule answers need no estimates; their optional separate model comparison retains original decision, objective, budget, uncertainty and basis and never rewrites the heuristic. |
| D-78 | 2026-12-21 | The developer-only guided branch for a non-Ouvert partner-ahead no-loser card fallback describes the baseline ordering as an arbitrary rule, not evidence of strategic quality. Only a complete permitted defender view admits it; the ordinary learner flow never offers this bot-rule dialogue. |
| D-80 | 2026-12-26 | Bidding advice on the ten own cards, from sampled Skats and double-dummy card play of the permitted view: "Passe" or the highest bid at which playing is worth more than passing (0 points), the game and one reason. Live advice, drill, move rating and review read the same estimate. Close margin 5 points. Learner text names no sample counts, bot level or rule. |
| D-81 | 2026-12-26 | At every own card-play decision of a Farbspiel or Grand with a choice of cards, for declarer and defender, the learner can explicitly request a concrete card ([#720](https://github.com/naturelle137/grand-coach/issues/720), [#744](https://github.com/naturelle137/grand-coach/issues/744), part of #714). The card is normally the best option of the shared `skat-analysis` search, not a bot rule. Its plan (draw Trumpf, cash a master, lead through/toward the partner, feed, take cheaply, keep the Zehn, give the fewest Augen) is named only when `skat_analysis::play` verifies it from the permitted view; otherwise the card retained for later states a visible trade-off without claiming its outcome. The reason cites those cards, never infers a hidden holding, and says where the estimate is close or provisional. If the analysis cannot rank cards, a visible-card suggestion is explicitly uncertain. The bot-rule dialogue is developer-only ([#725](https://github.com/naturelle137/grand-coach/issues/725)). A Null defender's request names a card at every choice ([#864](https://github.com/naturelle137/grand-coach/issues/864)): ranked by the double-dummy chance to beat the Null, then by how often a declarer who sees only the own hand goes wrong, with a reason from visible or likelihood-worded facts, and a plain statement when the Null cannot be beaten. A Null declarer's request likewise names a card at every choice ([#865](https://github.com/naturelle137/grand-coach/issues/865)), ranked by the chance to stay under, with a reason from the seen cards; the note after the move and the review judge on the same ranking. The staged hints keep D-49. [Contract](coach.md#requested-card-recommendation-720-744), [Null defence](coach.md#null-defence-card-864), [Null declarer](coach.md#null-declarer-card-865). |
| D-82 | 2026-12-22 | On request at every own Kontra or Re decision (defender: Kontra; declarer: Re; Farbspiel, Grand, Null, Ouvert) the coach says whether to call, names the own cards that decide it and one reason, from the shared analysis' expected game points with and without the call ([#754](https://github.com/naturelle137/grand-coach/issues/754), part of #714). The reference for "without" is the best card at a card turn, so the call is separate from the card choice. A gap within the noise margin is stated as uncertain, never as a mistake; a clear gap (at least 10 points, beyond the margin, reliable sampled analysis) appears in the debrief with the better choice. [Contract](coach.md#kontra-and-re-advice-754). |
| D-83 | 2026-12-24 | The training offers card-play themes in a strong player's words (draw Trumpf or not, Schmieren, lead through the declarer, bare ten / holding the stopper, counting to 61 and 90) and, under "Vor dem Spiel", pre-play themes (bid by hand value, Hand or pickup, Drücken, Null: which game, Kontra; #797). Every card position asks for a card and answers with the better card, the deciding cards and one reason from the card-debrief detectors (same analysis, no second evaluator); a pre-play position asks its real decision (bid limit, Hand or pickup, two discard cards, game, Kontra) and answers with the better one from the pre-play advice, the deciding cards and one reason. The learner's own stored moments of a theme come first (card moments from the card debrief, pre-play moments from the clear gaps of the post-game review, the latter stored from learning format 36), generated positions come from an offline-analysed table of seeded deals; every analysis runs when the position is generated, so answers appear instantly. The counting and mechanism families of the guided-dialogue era are no longer in the learner's catalogue: they stay behind the developer option with their tests and the reserved validation kit. "Mein Skat" shows per theme "x von y zuletzt richtig" with the recent answers latest first and a one-click repeat, below the progress from real games on "Mein Skat" (D-70), with no tables, disclaimers or mastery claims for the learner; the counting-era tables and the counting/mechanism families are retired from the learner view and remain developer material ([#798](https://github.com/naturelle137/grand-coach/issues/798); `scripts/i18n/check_learner_words.py` keeps research words out of learner drill texts). Changed 2026-12-24. [Contract](practice-catalogue.md#card-play-theme-drills-776), [pre-play](practice-catalogue.md#pre-play-theme-drills-797). |
| D-84 | 2026-12-30 | A game played at a real table is entered in `skat-app` step by step (own hand, bidding sequence or only its result, Hand/pickup, discard, announcement, Kontra/Re, tricks) and becomes a privileged recording (D-65) of format 3 with an `entered` marker: no seed, a deal derived from the entered data, never counted as an app game. Each step is checked at once by the core replay and by what earlier steps proved; any step, hand card or bidding result can be replaced, entries that no longer fit are kept and named, never dropped unasked; hidden hands and the Skat are derived only when every trick is in, before that placeholders complete the deal and are never shown or analysed (no hindsight). The series standing is optional entry data: with it Bidding, Hand and the announcement are reviewed by the standing as in the app, without it the review judges the single game and says so. Reviews, drill positions and the series summary reuse the recording review (D-69) from the learner's permitted view; entered reviews are stored apart from app statistics. [Contract](architecture.md#entered-club-games-d-84). |
| D-85 | 2026-12-24 | The Classic levels Easy, Medium and Strong bid, choose Hand, discard and announce by the worth of the hand: the shared hand evaluation's double-dummy win chance corrected to the Classic card play by a logistic fit on forced-declarer games (`skat-analysis::bid_value`), as expected points at a value the Skat cannot take away. The levels differ in the points they ask for; Null may promise less. The coach's advice keeps the uncorrected figures. [Opponents](ai.md#bidding-and-declaring-by-hand-value-804). |
| D-86 | 2026-12-26 | The running series is stored in `running-series.json` beside the learning history: the recordings (D-65) of its finished games and of the game in progress, written atomically on a background thread after every action. Resuming replays their actions through a new session, so deals, dealer, score sheet and opponent seeds are those of the uninterrupted series. A file that does not replay exactly (damaged, other application version or model) is refused as a whole, moved aside and announced once. Practice, God Mode and entered club games are not stored; a finished, ended or replaced series is deleted. [Contract](architecture.md#running-series-d-86). |

## Frontend and assets

| No | Changed | Current contract |
|----|---------|------------------|
| D-14 | 2026-10-29 | Switchable card faces: French tournament deck with four colours (default), classic two-colour French deck, German deck (Altenburger Bild). All cards generated by script as SVG. |
| D-15 | 2026-10-29 | UI bilingual (German/English). |
| D-32 | 2026-10-29 | i18n with Fluent (`fluent-bundle`): one `.ftl` file per language under `assets/i18n/`, embedded into the frontend. `skat-app` returns plain data and structured errors; the frontend maps them to message ids. Tests check that both languages define the same ids and that every id the code uses exists. |
| D-33 | 2026-11-30 | Card faces are generated SVGs (`tools/cardgen`), committed under `assets/cards/` and bundled into the Godot pack, which renders them. Indices are stroked paths, so no font is needed. A test fails if the committed files differ from the generator output. German faces use the indices U, O, K, A. |
| D-45 | 2026-10-30 | Include headless screenshots from named scenarios in every frontend PR. [Workflow](testing.md#screenshots-of-the-frontend). |
| D-46 | 2026-10-30 | Show the series seed and its new-series input only when the developer seed option is enabled. |
| D-47 | 2026-10-30 | Open the new-series dialog on launch and delay opponent turns until the player starts or dismisses it. |
| D-87 | 2027-01-01 | Android is a supported platform from 2.0.0: the same Godot project and `skat-app` with every PC opponent, first laid out for the Galaxy S25 and the Galaxy Tab A (2016). One APK carries `arm64-v8a` and `armeabi-v7a` (the tablet's system is 32-bit); x86_64 is built for emulators only. It uses Godot's compatibility renderer (OpenGL ES) for the tablet's old GPU. `godot/mobile.gd` holds what Android needs: it points `GRAND_COACH_DATA` to the app's private directory and unpacks the models there, because Rust cannot read files inside the APK. On 32-bit Android, which only old devices run, opponents sample at most as often as level Medium before card play (`limit_opponent_planning`), because Strong took 7–17 s per decision on one PC core; card play and coach keep their budgets. Landscape shows columns; upright windows show coach, game and stats in rows, on every platform. The release APK is signed with a key kept only by the maintainer, never in the repository or CI; updates need the same key. Distribution is the GitHub release (sideload), no store. Android backup is off and uninstalling deletes the data. [Packaging](packaging.md#android). |

## Process, verification and licensing

| No | Changed | Current contract |
|----|---------|------------------|
| D-01 | 2026-11-01 | Licence for code: EUPL-1.2; content (`assets/`, `docs/`): CC BY-SA 4.0. SPDX header in every source file. |
| D-16 | 2026-11-01 | Repository language is English: code, comments, commits, docs, PR texts. Skat terms stay German ([glossary.md](glossary.md)). README is primarily German with an English section. |
| D-17 | 2026-10-29 | Branching: `main` plus feature branches; changes reach `main` only via pull request. Commit messages follow Conventional Commits. |
| D-18 | 2026-10-29 | Code of conduct: Contributor Covenant 2.1. |
| D-19 | 2026-10-29 | `AGENTS.md` is the single source of agent instructions; `CLAUDE.md` only imports it (`@AGENTS.md`). |
| D-27 | 2026-11-13 | Agents own delivery and may dispatch the issue implementation workflow. One independent fresh-session review (any provider) reviews each PR; named blocking findings get exactly one fix round, after which the CTO agent verifies those findings and the final required CI and merges without a second full review. The CEO does not review PRs. Repository protection changes need a separate CEO decision. |
| D-29 | 2026-10-29 | Use the implement-issue skill locally and in CI. Tick checklist items only after verifying them. |
| D-30 | 2026-12-25 | scripts/check.sh defines shared PR/native/complete tiers: Ubuntu FAST and deterministic integration, Windows compile/IO/model/GUI/render per code PR; broader Ubuntu on main and on PRs that change the analysis; complete suites on both platforms nightly/manual/RC; weekly/manual deep. Conservative routing and strict ci-ok aggregation are required for merge. [Verification](testing.md). |
| D-36 | 2026-11-17 | Successful Windows CI is sufficient Windows verification. No separate Windows device or CEO interactive Windows/UAT acceptance is a development or release prerequisite. Agents own technical and visual checks and verify actual results, including model-assisted findings. |
| D-42 | 2026-10-30 | Third-party licences are allowed by an explicit SPDX list in [CONTRIBUTING.md](../CONTRIBUTING.md#allowed-third-party-licences): permissive code licences and MPL-2.0; OFL-1.1, Bitstream-Vera and Ubuntu-font-1.0 for fonts; public domain, CC0, CC BY and CC BY-SA 4.0 for content; any OSI licence for tools that are only run. Not allowed: GPL/AGPL/LGPL-only, source-available, NC/ND, unclear origin. Everything else needs the maintainer. |
| D-43 | 2026-11-30 | `THIRD-PARTY-NOTICES` in the repository root holds the licence texts and copyright notices of every crate in `Cargo.lock` (all platforms) and of the Godot engine licence (`assets/godot/GODOT-LICENSE.txt`). `tools/notices` generates it; where a crate ships no licence file, the standard text of its licence applies with its authors as copyright holders. A test fails when it misses a crate. Every binary or package handed out ships it next to the program. |
| D-44 | 2026-11-12 | Fast hooks conservatively check the workspace and skip slow tests. PRs retain deterministic integration; main/nightly/manual complete tiers own slow regressions (D-30). Documentation changes run lint. |
| D-51 | 2026-11-17 | Agents verify lesson claims with independent evidence and fixtures; D-27 requires one independent fresh-session PR review. Learner comprehension/unaided-task studies are optional research, never development or release gates. Human participation is considered only for a concretely necessary test demonstrably impossible otherwise. Missing observations limit comprehension, learning efficacy and transfer claims; never fabricate learner records. Expert certification is outside this protocol. |
| D-54 | 2026-11-17 | Use the [lesson checklist](coach-validation.md); its learner protocols are optional research (D-51). If undertaken, fix unaided tasks and measures before collecting results. |
| D-61 | 2026-11-17 | Agents own technical and visual release validation, fixes and retests under the [release test plan](release-test-plan.md), with successful Windows CI sufficient under D-36. Functional checks, meaningful CI, independent review and protected PR integration remain required. No CEO manual release/UAT/learner checks are required; D-51 governs the narrow human-participation exception. Optional research and its missing results do not block progress or release. Release/publication authorisation is separate. |

## Rule details

### D-03 Kontra/Re

1. **Who may say Kontra:** an eligible defender (D-26.1).
2. **When:** before that defender plays their first card (D-26.2), in
   Ouvert games before the reveal (D-26.4). Only one Kontra per game.
3. **Re:** only the declarer, and only immediately in reply to Kontra. No
   further escalation.
4. **Scoring:** Kontra doubles and Kontra plus Re quadruples the game
   points, including the doubled loss points. The bid value and the
   Überreizen check are unaffected. With Seeger-Fabian the extra +50/−50
   and +40 points are not multiplied.
5. **Game types:** Kontra and Re are allowed in Farbspiel, Grand and Null
   games, Hand games included. Unlike some pub rule profiles, Re is also
   allowed in Null and Null Hand.

Code: `RuleConfig::kontra_re` (off by default), `scoring::settle`,
`GameResult::seeger_fabian`. Tests: `crates/skat-core/tests/kontra.rs`.

### D-26 Kontra eligibility and timing

1. **Eligibility:** a defender may say Kontra if they bid or held a value.
   Hinterhand may also say Kontra if, at its first turn in the bidding, the
   standing bid was already above 18 and it passed. After Vorhand plays
   alone at 18 no defender is eligible.
2. **Timing:** an eligible defender may say Kontra instead of playing a
   card while it is their turn and they have not played a card yet.
3. **Re:** immediately after Kontra the declarer decides Re or no Re before
   anything else happens; then play continues with the same defender.
4. **Ouvert:** before the declarer's cards are revealed, each eligible
   defender decides once whether to say Kontra, in seat order; a Kontra
   ends the round with the declarer's Re decision. No Kontra is possible
   later in Ouvert play.

Code: `Bidding::kontra_eligible`, `skat_core::kontra_eligible` (from the
public bidding history), `Game::kontra_allowed_in_play`. Tests:
`crates/skat-core/tests/kontra.rs`.

### D-28 Rule interpretations in `skat-core`

Sources: the Internationale Skatordnung (ISkO), Altenburg 2002 edition
([PDF](https://www.spielkarten.com/wp-content/uploads/2019/07/0_Skat_InternationaleSkatordnung.pdf)),
read through its [English translation](https://www.weddslist.com/skat/ordnung/skatordnung3.html).
Section numbers refer to the ISkO.

1. **Bidding:** bids are values from the Reizwert table (5.6.1); jumps are
   allowed. If Mittelhand and Hinterhand pass without a bid, Vorhand
   either plays at 18 (`Bid(18)`, no other value) or passes (3.3.6); three
   passes throw the hand in (3.3.7, D-04).
2. **Null below the bid:** a Null game whose fixed value is below the bid
   cannot be announced (3.4.4); the engine rejects it with
   `NullValueBelowBid`.
3. **Lost and overbid games:** every lost game counts double (5.3.4). An
   overbid game is lost with the smallest multiple of its base value that
   reaches the bid, then doubled (5.4.1, 5.4.2).
4. **Levels:** announced Schneider/Schwarz always count their levels.
   Schneider (either party at 30 Augen or fewer) and Schwarz (either party
   without a trick) count when reached. A declarer who announced Schneider
   and is played Schneider gets no extra level (5.2.5).
5. **End of play:** Farbspiel and Grand are played to the tenth trick; Null
   ends as soon as the declarer takes a trick. Conceding and shortening
   (4.3) are not modelled.
6. **Ouvert Kontra round:** see D-26.4; seat order is Vorhand, Mittelhand,
   Hinterhand.
7. **Seats and scoring:** `skat-core` uses per-deal seats (Vorhand,
   Mittelhand, Hinterhand = dealer). Seeger-Fabian contributions are
   returned per seat; mapping seats to players belongs to the series layer.
8. **Dealing:** Fisher–Yates shuffle with rejection sampling on the
   `ChaCha8Rng` stream (`seed_from_u64`), dealt 3 – Skat 2 – 4 – 3 from
   Vorhand, so a seed always gives the same deal (`Deal::from_seed`).
9. **Fixed-deal tests** with hand-computed results in
   `crates/skat-core/tests/`: `variants.rs` (Grand, Kreuz, Pik, Herz and
   Karo with pickup, Hand, Ouvert, announced Schneider/Schwarz made and
   missed, Überreizen; Null Hand, Ouvert and Ouvert Hand, won and lost),
   `play.rs` (full Kreuz and Karo games, Null won and ending early, Null
   values against high bids), `kontra.rs` (Kontra/Re).

### D-31 Series semantics

1. **Players and seats:** in each deal the dealer is Hinterhand, the player
   to the dealer's left Vorhand. Player 2 deals the first game, so the
   human starts as Vorhand.
2. **Rotation:** after every deal, also a thrown-in one, the deal passes to
   the left.
3. **Einpassen:** a thrown-in deal (D-04) counts as a game of the series, a
   line on the score sheet with no points.
4. **Scoring:** each line holds the Seeger-Fabian points per player
   (`GameResult::seeger_fabian`, mapped from seats to players) and the
   running totals. The series result lists totals, games won and lost as
   declarer, and the ranking by total.
5. **Length:** a fixed series ends after its n-th game (default 36). In
   free play the human ends the series between games.
6. **Seeds:** the series seed seeds separate `ChaCha8Rng` streams: stream 0
   draws one seed per deal, stream 1 the Goldfish draw and the opponents'
   seeds (D-40), stream 2 the coach's seeds, streams 3 and 4 the quiz and
   the practice quiz, stream 5 the named opponents (D-72). The same series seed and the same human commands repeat the
   series.

Code: `crates/skat-app/src/session.rs`, `series.rs`. Tests:
`crates/skat-app/tests/series.rs`.

## D-73 Catalogue focus sessions and conservative exposure

2026-11-17. Extend `TrainingSession` with catalogue mode and the single D-70
`LearningHistory` with typed catalogue transitions (currently format 7). Preserve all four
old fixture identities and supported format 1/2/3/4/5 observations. Reconstruct
only through the accepted catalogue; count and mechanism feedback use shared
analysis, not option optimality or a new strategy evaluator.

Persist exposure at presentation, before any response, with immutable task
ID/version and a fresh attempt. Evaluate app-local unseen eligibility before
that write; changed metadata alone never proves novelty. Visible or requested
help is sticky. Retry, repeat and previously exposed tasks are practice. Missing,
unavailable, migrated, reset, corrupt or unsupported history disables novelty
credit. Reset keeps the attempt counter and does not prove never-seen learning.
Outside-file exposure and concurrent writers cannot be established. Record only
observed supported question correctness, never inferred thoughts, efficacy or human
transfer. See [session contract](practice-catalogue.md#session-behaviour-and-conservative-exposure).

## D-74 Supported mechanism-response patterns

2026-11-14. Derive a small explicit-answer taxonomy from validated
catalogue entries, separate from counting ResponseCategory. Shared conditional
Abstich/Overtake evidence supports response correctness and certainty
mismatches, never ordinary-game strategic diagnoses, intentions or mastery.
No format change, new evaluator or parallel store. Unique opportunities,
unknown/unanswered denominators, sticky help, task/version, attempt context,
app-local exposure and eligibility remain separate. Compare only adjacent
10-settlement windows within the same stratum, from 20 on. Cache the derived
GUI summary until history changes; never reconstruct catalogue on frames.
See [the taxonomy and aggregation contract](mechanism-responses.md).

## D-75 Preregistered reserved learner validation

2026-11-14. Enter Initial/Delayed validation deliberately within existing
training, using eight new anchored legal positions, shared analysis, FocusTask
and the one learning history. Exclude reserved cases from ordinary practice,
previews and galleries. Freeze versioned position hashes and independent facts
before results; after results, revisions retain original records and use new
versions. Exact counts/typed bounded responses have correct/wrong equality,
with separate skip/unclear/unsupported/no-answer outcomes. Explicit prior
exposure, sticky assistance, first responses and repeats gate descriptive
eligibility; a local file alone never establishes external novelty. Unexpected
aid and failed saves stop progression. Format 5 retains private build, set,
UTC timestamps and verbatim own-words/clarity evidence; formats 1–4 migrate
without granting novelty. Record actual elapsed time against a 7–14 calendar
day target, with no mastery threshold. Store actual personal evidence outside
git in `grand-coach-data/studies/`; prepare a verified executable kit before
human participation. Technical and platform acceptance remain agent-owned;
Initial and Delayed execution remain human-owned and pending.
See [protocol and ownership](validation54.md).

## D-76 Explicit conditional live Abstich observations

2026-11-17. Deliberate legal-card selection in ordinary closed, non-God-Mode
series asks about the first positive shared-analysis Abstich opponent, from the
human view only. Non-Ouvert Farbspiel/Grand and multiple legal actions only;
empty analysis is unsupported, never Absent. The explicit answer is the observed
response, never a strategic diagnosis of the chosen card. Help is sticky,
skip/unanswered are unscored, stale boundaries are refused. Format 6 extends the
single learning history with store-attempt/decision/card/target/version identities
and bounded permitted-view provenance, revalidated on load without trusting a
stored expected answer. Separate cached DE/EN counts state deliberate entry and
positive-risk selection: no ordinary-play risk/error frequency, novelty, mastery
or transfer claims. [Contract and fixtures](live-abstich.md).

## D-77 Experimental hybrid proposal provenance

2026-11-17. The opt-in #76 backend verifies two learned policy proposals plus
the shared rule card with ordinary analysis, from one permitted view only.
Keep a distinct learned-result type with actual model hash and encoder; do
not convert screened options into complete `Analysis` or reliable comparisons.
Unsearched alternatives remain unvalued. Enumerated/exact decisions and model
failures retain Classic. No shipped default changes. Strategy measurements,
selector integration and calibration remain pending under existing compute
holds; see [the backend contract](analysis.md#hybrid-proposals-experimental-76).

## D-80 Bidding advice for the own ten cards

2026-12-26. On request at an own Reizen decision (`Command::RequestBiddingAdvice`,
independent of the coach level) `skat-analysis::hand_plan` evaluates the
learner's ten cards from the permitted view only: per candidate game (four
Farbspiele, Grand, Null) the Spitzen, own Trumpf, named standing cards and
losers, and for Hand and pickup the outcome over sampled distributions of the
unseen cards (the Skat is one of the places), each solved double-dummy with the
continuation discard of the candidate game. Both sides play perfectly;
Kontra/Re is not simulated. The whole-game engine (#723) can replace the
sampling behind the same types. The advice never bids or plays.

**One bidding estimate** (`evaluate_bidding`): 16 distributions, a fixed
search budget and a seed from the own cards and seat. The advice, the drill
"Reizen nach Blattwert", the coach's rating of a Bid, Hold or Pass and the
post-game review all read it, so the same view gets the same answer whatever
the caller's budget or seed. For the rating a Bid or Hold is worth the best
option at that bid and a Pass 0. In a series where the standing calls for
another action than the single game, the rating leaves the decision open and
the series check (#796) reports a clearly wrong one. God Mode judges the real
deal. The review of a recording knows the standing only for the first game of
a series and otherwise judges the single game.

Named values:

- **Bid limit**: the highest standard bid at which the best option has more
  than 0 expected Seeger-Fabian points; a bid above a game's value counts as
  lost. None: **Passe**. Passing counts 0 points.
- **Series** (#778): passing and every option are ranked by the chance of
  finishing first; where that differs from the single game, the text says so.
- **Game**: the option with the best expected points when bidding up to its
  80 % reach (`LIMIT_SHARE`, also the opponents' Hand decision). Where only
  another game carries the higher bids, the text names it.
- **Close**: the runner-up (another game, or the other mode of the same game)
  is within 5 points (`CLOSE_MARGIN`); the text names it.
- **Reason**: one, in club language: Trumpf, Buben, Asse, losers, seat. A pass
  speaks about the longest own suit, never about a Null.
- **Losers**: side-suit cards below a gap in the unbroken run from the top of
  their suit; Trumpf never counts. In Null the cards that could be forced to
  win a trick. A hand may have none.
- **Counting rule check**: `rule_disagrees` compares the sampled best game and
  mode with the plain counting rule (the continuation policy). The flag is data
  for tests and reports only.

The learner text never names a hidden card, sample count or win percentage for
the own answer. The estimate is stricter than a club player on trump games
because the defenders never err (#861 takes the corrected estimate of #804).

Declaration advice (#741) continues this plan at the Ansage
(`Command::RequestDeclarationAdvice`, same job, same view slot):
`skat-analysis::declaration_plan::coach_plan` plays every legal announcement of
the declarer's view over sampled hidden cards and settles it against the bid
by the ISkO scoring of `skat-core`. A Hand game is solved double-dummy
(`declare`). After a pickup the announcements are played out by the rules of
thumb, the same evaluation as the discard advice. One comparison, on deals
that depend only on the twelve cards, the pair and the bid, names the game for
both, so they cannot differ; another game within the paired noise margin or 3
points is called close (`discard_advice::announcement_plan`; changed
2026-12-27 for issue 889). A series standing may still move the declaration
advice and says so. It reports win chance,
game value range, the share of distributions in which the value stays below
the bid (overbid risk; Null has a fixed value and is never overbid), and
Schneider/Schwarz/Ouvert only where the rules allow them (Hand games). The
Hand game's close threshold, the weak threshold and the same `standing_and_losers` as the bidding
advice apply, so both name the same losers for the same cards; the
whole-game engine (#723) replaces the sampled play behind `coach_plan` too.
