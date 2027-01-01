# Architecture: `skat-core`

The [workspace guide](../AGENTS.md#architecture-crates) maps crate dependencies.
This page fixes the decisions inside `skat-core` that analysis, AI, coach,
replay and frontends build on (D-20 to D-26, rule interpretations in D-28).
Keep it short; details belong in the code (`crates/skat-core`).

## Cards

- `Card` is an index `0..32` (`u8`); `Suit` and `Rank` are enums.
- `CardSet` is a `u32` bitset with set operations (union, intersection,
  count, iteration).
- Rationale: Monte Carlo and the double-dummy solver need cheap set
  operations and cheap cloning of whole game states.

## Game state and actions

- One state machine `Game` with a `Phase` enum, not one type per phase, so a
  simulator or search can hold any position in one type.
- Phases: `Reizen`, `SkatAufnahme` (Hand or pick up), `Druecken`, `Ansage`,
  `Spiel`, `Beendet`, `Eingepasst`. Kontra/Re is not a phase of its own (see
  below).
- API shape:

  ```rust
  fn current_seat(&self) -> Option<Seat>;
  fn legal_actions(&self) -> Vec<Action>;
  fn apply(&mut self, action: Action) -> Result<Vec<Event>, RuleError>;
  ```

- `apply` validates first and mutates only on success: a rejected action
  leaves the state unchanged. `validate` performs the same check without
  applying.
- `Action` and `Event` are plain enums. `RuleError` is a structured enum with
  no texts (D-13).
- Actions: `Bid(value)`, `Hold`, `Pass`, `Hand`, `TakeSkat`,
  `Discard(CardSet)`, `Announce(Announcement)`, `Play(Card)`, `Kontra`,
  `KeinKontra`, `Re`, `KeinRe`. They always act for `current_seat()`.
- Events carry only public information (no Skat, discard or hand cards,
  except the Ouvert reveal), so a frontend may show them to every seat.
- Rule helpers usable by analysis: `legal_cards`, `trick_winner`,
  `GameType::trumps`, `spitzen`.

## Kontra/Re in the flow (D-26)

- An eligible defender may choose `Kontra` instead of a card while it is their
  turn and they have not played a card yet. Only one Kontra per game.
- `Kontra` puts the game into a pending state in which the declarer's only
  legal actions are `Re` or `KeinRe`. Then play continues with the same
  defender.
- Ouvert: before the declarer's cards are revealed, each eligible defender
  decides once (`Kontra` or `KeinKontra`), followed by the declarer's Re
  decision if needed. Only then the cards are revealed and play starts.

## Determinism and replay

- A game is fully described by `(seed, RuleConfig, actions)` under matching
  core/dealing semantics. Dealing is the
  only source of randomness in the core.
- RNG: `rand_chacha::ChaCha8Rng`, seeded explicitly. Not `StdRng`, whose
  algorithm may change between `rand` versions and would break old replays.

## Information sets

- `Game` holds the full state and is available to Mephisto through its explicit privileged API.
- `Game::view(seat) -> PlayerView` contains only what that seat may know:
  own hand, bidding history, tricks played, the own discarded Skat (declarer
  only), and the declarer's cards in Ouvert games once revealed.
- God Mode uses `OmniscientView` for its table and known-deal coach. Ordinary
  opponents and the closed-play coach receive a permitted view, also with an
  [open display](#open-display-d-68), which changes only the human's table.

## Rules and scoring

- `RuleConfig { kontra_re: bool }`; further options only when decided.
- Game value, Überreizen and Seeger-Fabian are pure functions over a finished
  game: `settle(&GameOutcome) -> GameResult` and
  `GameResult::seeger_fabian()`, testable without playing a game.
- Seeger-Fabian returns the contribution of each seat for one game; series
  bookkeeping is not part of `skat-core`.

## Serialisation

- Public data types derive `serde` traits behind the cargo feature `serde`,
  so `skat-app` and replays can store them without forcing `serde` on every
  user of the core.

## Privileged recordings in `skat-app` (D-65)

`Session::export_current_recording_privileged` returns a detached
`GameRecording`; `completed_recordings_privileged` retains each completed
game across `NextGame`, separately from score entries. Capture happens once,
after a successful core transition in the common human/opponent apply path.
Rejected, quiz/coach/settings and held commands are not game actions; a held
choice is captured only when actually applied. A zero-length series has none.

Format 1 stores the actual game seed, original deal, rules, ordered core
actions and explicit in-progress/all-pass/finished result metadata. Context
contains producer version, original session configuration, game number,
dealer, actual opponent seeds and the selected Goldfish identity. This is
provenance, not an AI reproducibility promise: replay uses recorded choices,
never current opponents or models. Coach/retrieval events and running series
totals are not game history and are not reconstructed.

`GameRecording::reconstruct_privileged(prefix)` validates the entire record
and returns plain `PrivilegedRecordingPosition` data at an action boundary,
including public core events and the historical permitted views inside its
explicit omniscient state. It uses only core legal transitions in isolation;
active games, RNG streams and score sheets are inaccessible. Later Skat or
Ouvert knowledge is never injected into earlier permitted views. Neither
records nor replay states enter `TableView`, ordinary opponent jobs or live
coach/background analysis. Export explicitly discloses concealed cards.

Formats 1 and 2 use `RECORDING_ENGINE` = `grand-coach-recording-1`.
Classic recordings retain format 1 and its exact bytes. New Neural recordings
use format 2, adding frozen model identity/load failure, policy revision and
Classic fallback profile in `RecordingContext::neural`. Legacy format-1 Neural
records have unknown model provenance. Replay needs no model. Neural practice
compares this context to the loaded model; missing historical identity or a
mismatch yields disclosed Classic fallback at the recorded levels rather than
substituting weights; legacy greedy/unknown provenance keeps Strong.
`SessionConfig::engine` defaults to Classic and is omitted in Classic JSON;
independent Neural is valid only with Easy/Medium/Strong `Opponents::Levels`.
Temperature-policy-1 uses these recorded levels; greedy-policy-1 retains the
historical selection and Strong fallback, including its unused retained Rookie
setting. Nested recorded configuration is validated with the whole recording
header; new Neural configuration still rejects Rookie. Deserialisation and
`Session::try_new` validate this combination; `Session::new` requires validated
configuration. Sessions and jobs share an immutable, app-loaded model via Arc;
new-series settings cannot change an in-flight decision.
Bump the engine discriminator for incompatible rule/deal/replay semantics;
producer package version is descriptive. No cross-version seed stability is
promised. The stored deal must match the seed under the supported engine,
so dealing drift is rejected rather than silently replayed. Invalid context,
rules, actions, prefixes, completion or settlement yield `RecordingError`.
Serde handles malformed wire syntax and rejects unknown recording/context
fields; semantic validation occurs on reconstruction. Action deserialisation
and reconstruction are bounded to 512 actions (above the full bidding ladder,
Skat/announcement, thirty card plays and Kontra/Re). A truncated finished
record cannot pass its completion/result check, even for prefix zero.
In-progress prefixes are deliberately supported; this is validation, not
authentication against deliberate metadata rewriting.

`GameRecording::read_local` caps readers (including ones that grow) at 1 MiB
plus one sentinel byte, rejects oversized input before JSON parsing and bounds
actions before typed decoding. `open_local` accepts regular local files;
`save_local_new` validates the full recording and serialized byte size before
exclusive creation (`create_new`). Existing files and symlinks are never
truncated. A write/sync failure may leave a partial **new** file; recovery uses
a new name or user removal, never silent replacement. `RecordingFileError`
separates JSON/shape, unsupported schema/engine, semantic history, size,
missing path, existing target and other IO failures. No filesystem code enters
core or the frontend. Producer version remains descriptive; there is no
migration or session resume.

The Game menu saves the current or a selected completed game and opens a
local JSON file through a simple full-path dialog. Export requires explicit
concealed-information consent. A separate recording window starts at
the final recorded position, labels incomplete/all-pass/finished records and
shows bidding, contract/result, completed and partial tricks. Concealed hands,
Skat and original deal require deliberate reveal and carry a full-information
label. First/previous/next/last navigate initial, completed-trick and final
boundaries derived from core `TrickWon` events. Historical seat views are
reconstructed at each boundary. Coach comments exist only for a separately
selected recorded own decision (D-67).

Live controls and background-result delivery pause while a file dialog or
recording is open. Pending opponent/coach jobs are retained, not cancelled or
replaced. Closing resumes the original series; invalid input leaves the last
valid recording and live session untouched. Recording data never enters live
analysis. Editable history and training history remain unimplemented;
the whole-recording review runs only on request (D-69).

### Same-deal practice (D-66)

`Session::start_practice(&live, &recording)` first validates the whole
untrusted recording (header, seed/deal, legal history and end) and builds
nothing on failure. The new session starts **before bidding** with the
recorded cards and rules, game number, dealer and stable player coordinates
(late-series games keep their seats), the recorded series configuration
(opponent mode and levels, Kontra/Re, Goldfish identity, God Mode
visibility, open display) and opponent seeds. It does not use the recording's game seed as
a series seed and never reruns the recorded actions. Opponents and the coach
use the same shared code paths and permitted views as in a live game. From
the live session it copies only coach/assistance settings and coach budget.

RNG policy: coach analyses are seeded from the permitted view alone
(`REPLAY_COACH_SEED`), so the same position is analysed with the same samples;
the on-request bidding advice uses stream 2 of the recorded series seed. The
quiz uses practice stream 4, keeping opportunity IDs apart from the live
series. Deal and opponent-seed streams are never advanced.

An attempt is exactly one game: `NextGame`/`EndSeries` return
`AppError::PracticeAttempt`, the result enters no score sheet, no recording is
retained and `export_current_recording_privileged` returns `None`.
`TableView::practice` labels it. Each attempt, like every live session, has a
unique lineage in opponent positions and coach decision keys (D-68), so moves
and analyses from the live series or another attempt are rejected as stale
even at equal positions.

The recording window offers "Practise this deal". The app then parks the live
table state (session, drafts, error, pacing, outstanding opponent and coach
jobs and channels, new-series draft) without polling or cancelling it, closes
the recording windows and installs the practice table under a practice banner.
Saving, opening and new-series commands are disabled. "New attempt" (at most
50 per entry) and "Return to series" drop the practice state, cancelling its
background work and disconnecting its channels; return restores the parked
live state, whose retained results are then delivered normally. Language and
deck are shared display settings.

After a finished attempt, "Compare with original" opens a read-only,
in-memory comparison (`PracticeComparison::new(original, attempt)` over
`Session::finished_practice_privileged`). The i-th own decisions of both lines
are paired; runs with the same action history and action collapse into one
"identical" row, diverging decisions are listed in order with each line's
permitted snapshot (no concealed card is disclosed) and chosen action. It
scores, ranks and saves nothing, leaves the learning history unchanged and does
not say which line was better; closing it or returning to the series drops it.

### Historical and hindsight replay comments (D-67)

`ReplayCoach::open(&recording, budget)` validates the whole recording and
lists every recorded action of the human (`PlayerId::HUMAN` at the recorded
dealer, so late-series seats are right) as `RecordedDecision`. Opponent
actions, the final position and an in-progress file's outstanding decision
are not selectable; a file without a recorded human action reports
`ReplayStatus::NoDecisions`. Selecting a decision builds its
`DecisionContext` from the historical permitted view **before** the action;
later tricks, Skat or Ouvert cards never enter it.

The default perspective is `Historical`: the job holds only that
`PlayerView` and runs `skat_coach::advise`, seeded by `decision_seed` of the
constant `REPLAY_COACH_SEED` and the view. No recording, series or game seed
and no concealed card is used, so a substituted hidden deal with the same
permitted view gives the same comment. `Hindsight` is requested by a separate
control; only the explicitly privileged path adds the reconstructed
`OmniscientView` and runs `advise_known` (basis `known`). The comment is
`skat_coach::review` of the recorded action plus the compared legal
alternative (best option, or the runner-up when the choice was best), with
lesson or fallback, uncertainty and basis unchanged.

Every request has a key of opened-recording source (unique per open, even
for identical files), generation, prefix, perspective, budget and seed;
`ReplayCoach::finish` accepts only the outstanding key. Selecting another
decision restores the historical perspective and computes nothing;
changing perspective, retrying, cancelling or changing budget invalidates
the previous request. `ReplayCoachJob`/`ReplayCoachResult` are distinct from
`CoachJob`/`CoachResult`, so `Session::finish_coach` cannot accept them.

The recording window runs one replay job at a time on a background thread
with the live coach budget and `REPLAY_COACH_TIME_LIMIT` (60 s); reaching it
shows as cancelled. Selection, perspective, cancel, close and practice start
drop the job, cancelling it and disconnecting its channel. A newly opened
recording starts unselected and historical. Revealing concealed cards remains
a display choice and never changes the perspective. Live opponent/coach jobs
stay parked, and session, scores, recordings and files are untouched.

### Open display (D-68)

`SessionConfig::display` is chosen per series in the new-series dialog:
`TableDisplay::Closed` (default) or `Open`. It is a display choice only.
`Session` derives two separate things: `displayed_cards` builds plain
`OpenCards` for `TableView::open_cards` when `SessionConfig::shows_all_cards`
holds (open display or God Mode); `coach_known_deal` gives the live coach an
`OmniscientView` only for `CoachBasis::RealDeal`, which is God Mode alone.
`OpenCards` is accepted by no analysis, so the display path cannot feed the
coach or an opponent. `TableView::coach_basis` tells frontends which basis
applies; the frontend's status line and coach panel label "open display: all cards"
apart from "coach: your cards only" (or "all cards (God Mode)").

With equal seeds, deals and human actions a closed and an open series produce
identical opponent jobs and moves, coach jobs and results, human views apart
from `open_cards`, events and score sheets (lockstep tests over levels,
Goldfish, Mephisto and Neural, every dealer, Hand, Drücken, Ouvert, finished
and thrown-in games). An opponent's discarded Skat appears only in
`open_cards`. Mephisto keeps seeing every card as before; the open display
neither grants nor removes privilege in any mode. In God Mode the display
field is irrelevant: the table is always open and the coach uses the deal.

Pending work: the display is fixed for a series, so switching display, mode
or series means a new `Session`. Each `Session` has a unique lineage in
opponent positions and coach decision keys, so a job of a replaced session,
including a God Mode analysis, is rejected as stale even at an equal
position. The frontend also drops its in-flight opponent and coach work when
it starts a new series.

Format: the field uses a serde default and is omitted when closed, so closed
recordings keep their exact format-1 bytes and files written before D-68
read as closed; no format bump. An older build reading an open file ignores
the unknown field (the session object does not deny unknown fields) and
shows it closed. Same-deal practice keeps the recorded display and the
closed-view coach. Open display adds no hindsight pipeline: full-information
comparison stays the explicit replay hindsight request (D-67).
A recording of an open game gets the same historical comment and review jobs,
seeds and results as its closed twin (D-67, D-69).

### Bounded recording review (D-69)

`ReplayCoach::request_review` starts the review of the opened recording;
`review_status` reports `Unavailable(Incomplete)` for an in-progress file
that was not entered and `Unavailable(NoDecisions)` without a recorded human
action. Covered are the recorded human decisions with more than one legal
option ("eligible"); forced decisions are counted and skipped, and every
index stays the index into `ReplayCoach::decisions`. The review records each
eligible decision in a fresh `CoachState`, the live coach's own queue, with
its historical `PlayerView` and no other information. `review_job` hands out
the next analysis in game order, at most one at a time: the queued review,
then for bidding, Hand and declaration the pre-play comparison, exactly the
jobs a played game runs. A substituted hidden deal with the same views gives
the same review. `finish_review` accepts only the outstanding key
(opened-recording source, review generation, decision, prefix, budget, seed).

`ReviewSummary::review` is the `PostGameReview` of the finished analyses (at
most three items, costliest first, each with its drill `theme`),
`kontra_reviews` the Kontra/Re lines. The same reviews in game order also go
to the unchanged `skat_coach::moments` with the learner's focus (D-58); those
`moments` feed only the learning history. The summary counts recorded,
forced, eligible, analysed, provisional and unavailable decisions, its
`ReviewEnd` (`Finished`, `Cancelled`, `TimeLimit`) and `exhaustive()`
(every eligible decision analysed). For an entered game, `club_record` gives
the listed items to the series summary and the mistakes and pre-play
positions to the drills.

Outcomes are cached per decision for the opened recording and its current
budget; a budget change resets review and cache, closing or reopening drops
them. Selecting a decision in the historical perspective shows its cached
comment (same identity as a single request); hindsight is never cached and
never enters the review. The focus only reselects. Cancel and time limit
keep analysed decisions; "continue" retries unavailable ones and analyses
the rest. A single comment cannot start while the review runs, nor the
review while a comment computes; selecting decisions stays possible.

The recording window runs each decision on a background thread with
`Cancel::with_deadline(min(now + REPLAY_REVIEW_DECISION_LIMIT (20 s),
start + REPLAY_REVIEW_TIME_LIMIT (120 s)))`; a decision reaching its deadline
counts as unavailable, reaching the total limit ends the review as
`TimeLimit`. Close, practice start and cancel drop the running thread.
Measured with `Budget::INTERACTIVE` on the four fixture games (release,
20 hardware threads): 4.4 s, 2.1 s, 2.3 s and 0.6 s per whole review, slowest
decision 1.5 s, all eligible decisions analysed, cancellation returns within
2 ms (`replay_review_latency` example). Live session, scores, pending jobs and
file bytes stay untouched.

### Entered club games (D-84)

`EntryGame` (module `entry` in `skat-app`) takes the own seat and ten cards,
then `EntryStep`s: a seat and an `EntryAction` (bid, hold, pass, Hand,
pickup, discard, announcement, card, Kontra/Re). `enter_bid_result` replaces
the bid sequence by a synthesised one when only declarer and value are
remembered; the recording says so (`EnteredInfo::bid_sequence`) and the
review skips those bids. The entry is plain data (the steps); every step
rebuilds the state: what the steps prove (cards used, the learner's own
cards, suits a seat did not follow) completes the deal with placeholders by
a deterministic matching, and the core replays all steps on that deal. An
error leaves the entry unchanged: wrong seat, a card used twice or held by
the learner, a suit shown void, follow suit and card ownership of the
learner, impossible bids or announcements, a missing Skat or discard of the
declaring learner. `EntryError::message` gives the key and arguments of the
DE/EN message (`entry-error-*`, reused `error-*`).

The learner declaring names the picked-up Skat and the discard; at another
seat both are unknown and follow from the tricks (the unplayed pair is the
declarer's discard, taken as the Skat). Every entered step, a card of the own hand and the bidding result can be
replaced (#829: `replace`, `replace_hand`, `replace_bid_result`,
`reopen_bidding`). The learner types actions, never seats, so a correction
replays the entered actions and derives each seat again; an action of another
kind than the step it is put on goes in before it (a forgotten Kontra). From
the first action that no longer fits, the rest is kept (`EntryView::blocked`)
and returns once it fits; only `remove` and `drop_kept` discard, and there is
no recording while something is kept. `undo` takes back a whole change. With a
result instead of the sequence, a defender may not be allowed to say Kontra
(D-26.1; `kontra_needs_sequence`): the screen then names the sequence, which
keeps the later entries.

`derived` yields the hidden hands and
that Skat once no placeholder is left; a Null game that ended early leaves
cards unseen, so its Skat Augen are not meaningful (won/lost and score are).
An Ouvert game the learner defends needs the whole game
(`OuvertHandUnknown`), since the declarer's open cards are part of the view.

`set_series` takes the score sheet as it was when the game was dealt
(`EntrySeries`: Seeger-Fabian totals of the learner, left and right neighbour,
and the games after this one); it is optional and no step, so `undo` leaves
it. The recording then stores those totals, at any game number, and a series
that ends that many games later, so its review judges Bidding, Hand and the
announcement by the same standing as the app
([series objective](series-objective.md#score-sheet-standing-and-series-decisions-796)).
Without it the review judges the single game and says so.

`recording()` builds a format-3 `GameRecording` (seed 0, `entered:
Some(EnteredInfo { bid_sequence, complete })`) with the context of a game
where the learner sits in the entered seat. Format 1 and 2 bytes and
validation are unchanged; only a format-3 recording carries `entered`, and it
is replayed through the core like any other. The recording window opens it;
the review is available for a game that stops at "Rest unbekannt"
(`RecordingEnd::InProgress`), covers the pre-play decisions and the entered
tricks from the learner's permitted view, and gives the same moments as for
the app game with the same actions. `set_perspective` keeps an entered game
historical: placeholders are never shown as hindsight.

`StrategicReview::entered` keeps the reviews of entered games out of
`strategic_overview` (app statistics; `entered_overview` counts them).
`ReplayCoach::club_record` turns the weaker moments of a finished review into
a `PostGameRecord` (series summary) and `StoredMistake`s (own-mistake drill);
storing is idempotent per recording. The Godot adapter exposes `entry_start`,
`entry_bid_result`, `entry_step`, `entry_undo`, `entry_view`,
`entry_error_text`, `entry_save` and `entry_open_review`. `godot/entry.gd` is
the click screen on top of them (#795): one click is one step, and steps without
a choice (another player's discard, the only card left to play) are entered with
it and taken back with it. A partly entered game has placeholder cards, so
`Session::start_practice` refuses it (`IncompleteEntry`).

## Learning history (D-70)

`skat_app::LearningHistory` is the single local store for learning
observations; later decision provenance extends it rather than adding a
second statistics system. Format 7 holds a persisted attempt counter, the
attempts (`AttemptId`, `AttemptKind::Series`, `Practice { attempt }` or
`Training { attempt }`, where attempt 2 and higher are intentional retries
or repeats) and the `RetrievalEvent`s exactly as the session or the
[training](#focused-counting-training-d-71) emitted them, each tagged with
its attempt. An event's `OpportunityId` is either `Game(QuestionId)` or
`Training(TrainingTask)` (fixture and version); it must fit its attempt
kind (`LearningError::InvalidContext`). It holds no full deals, other hands,
seeds or recordings; catalogue transitions retain bounded permitted-view
scoring provenance. Format 6 additionally stores separate [explicit live Abstich
observations](live-abstich.md); formats 1–5 remain readable.

Provenance (format 3): each new event carries `lesson`, the immutable
`LessonRevision` (`LessonFamily::CountingQuiz`, `FocusedRetrieval` or
`CountingTraining`, and a rule version, currently 1) fixed when its
opportunity is offered. The version names when questions are asked, how
the exact count is derived and how an answer is scored; it is raised when
one of them changes, so observations never merge across rule revisions.
Training events still name the fixture and its own version in their
`OpportunityId`. A new `Answer` carries `expected`, the exact count it was
scored against; it exists only on the answer itself, never on the
opportunity or help events, so nothing persisted reveals the count before
the learner answers (help shows it on screen, but its event stores none).
`record` refuses (`LearningError::InvalidProvenance`) a new event without
lesson or a new answer without `expected`, a lesson that does not fit the
opportunity or changes within it, and an `expected` contradicting
`correct`. No question snapshot, card or deal is stored for this.

Summary: besides the counts per topic and context, `summary` classifies
each settled response by `ResponseCategory` (exact, too high, too low,
mismatch with unrecorded value, skipped), split by support (without help /
with help) per row and in total. The category is only the observed answer
against the stored exact count: no reason, strategic mistake, mastery or
transfer is inferred from counting answers. A separate pure `StrategicSummary` (`skat-app`, #13) only
counts review moments already classified by the shared coach (`MomentKind`
Good/Bad/Neutral per `Concept`) and, from twice `STRATEGIC_WINDOW` (10)
moments of a concept, the 10 before the last 10 beside the last 10 in
chronological order. Only moments a review selected (at most three per
recording) count: no prevalence, error rate, mastery or learning effect;
Format 7 persists them as `strategic` reviews: per reviewed recording a
deterministic fingerprint (FNV-1a of its canonical JSON), the selected
moments and whether the review was exhaustive. Recording the same recording
again changes nothing; a stored partial review (cancelled or time-limited)
is replaced only by an exhaustive one, so uncertainty is kept and the
selection is never mistaken for opportunity or error prevalence. The
Format 33 adds `post_game` records (#735): per finished game the recording fingerprint and up to three labelled moments (position, detector id, cost in tenths); the same game is stored once. With the developer option the page shows the classification, partial-review count and the
10-moment windows in German and English. Legacy wrong answers have no stored count and stay
`MismatchUnrecorded`; their deviation is never reconstructed. `provenance`
counts opportunities per lesson revision, with unversioned legacy ones
listed separately. `comparisons` gives, per topic, the number of settled
responses and, from twice `COMPARISON_WINDOW` (10) on, two windows: the 10
before the last 10 and the last 10, in persisted event order, each with its
positions, lowest and highest attempt ID, categories by support and
responses per context. Skips stay skips; the windows are descriptions, not
trends.

Identity: the frontend asks `begin_attempt` for a fresh ID on the first
retrieval event of each series and each practice attempt. IDs come from the
persisted counter and are never reused, not even after a reset; session
lineages and quiz seeds are not used because they repeat across restarts
and practice attempts of one deal. Each training presentation gets its own
attempt. An event's key is (attempt, `OpportunityId`, action tag), with answer and skip sharing the one settlement tag; `record`
skips stored keys, so re-sent batches, reloads and replays never count
twice. Browsing recordings and replay comments emit no retrieval events.
Original recordings, score sheets and live jobs are not touched.

File: `learning-history.json` in the data directory (`skat_app::data_dir`, shared with files written by the former egui frontend): `GRAND_COACH_DATA` if
set, on Windows `%APPDATA%\Grand-Coach`, otherwise
`$XDG_DATA_HOME/grand-coach` or `~/.local/share/grand-coach`; without one
the history stays in memory and the window says it is not saved. The GUI
saves after every batch with new events and after a reset: written
completely to `learning-history.json.tmp`, then renamed over the file.
Retention: until the learner resets it in the window (confirmation
required); uninstalling the app does not remove it. Bounds: 16 MiB,
50,000 events, 20,000 attempts; a full history refuses new events, never
drops old ones, and the window reports it.

Reading checks the size, then the `format` field before decoding, then
attempt IDs (non-zero, unique, below the counter), event attempts and
duplicate keys. Failures are structured (`LearningFileError`: invalid,
unsupported format, too large, I/O). A damaged or unsupported file is kept
byte for byte and never saved over: the window reports it and new events
of this run stay in memory until the learner chooses **Rename damaged file
and start a new history**, which renames it to the first free
`learning-history.damaged-<n>.json` and saves.

Format gates: each live-question kind and fresh-position family names in one
exhaustive table in `skat-app` the first format that may contain it, load
validation refuses it in older files (`LearningError::InvalidProvenance`),
and a new kind adds only its table row and the `LEARNING_FORMAT` bump.

Migration: this build reads every format up to `LEARNING_FORMAT`
(`LEARNING_FORMATS_READ`) and writes that one. Formats 1 to 6 hold no
review moments; such a file with `strategic` entries is invalid. Format 1
(PR #133) is decoded unchanged: the untagged `OpportunityId::Game`
serialises exactly like the former `QuestionId`. Formats 1 and 2 (PR #137)
are migrated in memory, keeping counter, attempts, events and their order,
so counts and deduplication are identical; their events stay unversioned
(`lesson: None`) and their answers have no `expected`: no current lesson
revision or count is assigned retrospectively. Both fields are omitted
when absent, so legacy events are written back unchanged in shape. Reading
never rewrites the file, and the next save (after a new event or a reset)
writes the current format. A format 1 file containing training attempts or
tasks, and a format 1 or 2 file containing provenance fields, is invalid.
Any other version (from a newer build) is reported as unsupported. Older
builds report a newer file as unsupported and keep it, so they never drop
its provenance. Two app instances writing the same file are not
coordinated; the last save wins.

### Game log and "Mein Skat" (#867)

`skat_app::GameLog` is a second local file beside the history
(`learning-history.games.json`); the history's format does not change. It
holds one entry per finished game in the order they ended: recording
fingerprint, date, series seed, role, contract, won, the learner's
Seeger-Fabian points and, once the post-game review is complete, its number
of judged decisions, every clear mistake (detector id, role, cost; Kontra and
Re included) and `DETECTOR_VERSION`. The file is versioned
(`GAME_LOG_FORMAT`), bounded (5,000 games, oldest dropped), saved atomically
under the history's lock and left unchanged when damaged. Practice, God Mode
and the open display are not logged. A game entered from a real table is
logged once it is complete, when it is saved or reviewed, and counted apart.
Without a finished review (coach off, or the next game started first) a game
counts for results only.

`Progress::of` computes what the page shows; the frontend only words it.

- The opening sentence names the mistake repeated at least twice in the
  reviewed games among the last 20 that cost the most; an unnamed "better
  card" only if no named pattern repeats. Its button starts the card or
  pre-play theme of that mistake, else the own-mistake drill filtered to it.
- Results compare the last 20 app games with the 20 before, only with both
  windows full. A change is named only when clear: a win share by 30 points
  with at least 5 games in the role in both windows, points per game by 20, a
  mistake count at least 3 and a factor of 2 away from what the earlier rate
  per judged decision predicts. Only reviews of the current detector version
  count for mistakes.

These thresholds are a floor against calling noise progress, not a
statistical test and no statement about skill. Deleting removes the game log,
the learning history and the evenings, damaged ones too; saved recordings stay.

### Evenings (#869)

`skat_app::Evenings` is a third local file
(`learning-history.evenings.json`), versioned, saved atomically under the
history's lock and left unchanged when damaged. It holds per series the score
sheet after the last finished game and each finished game's recording (D-65),
and apart from them each entered club game with its recording. Practice, God
Mode and the open display are not kept. A series is recognised by the
fingerprints of its recordings, not by its seed: the seed is a setting the
learner may keep for many evenings; an exact replay adds nothing.

Size limit: the recordings of the latest 2,000 games (`MAX_KEPT_RECORDINGS`)
and 16 MiB; the oldest recordings go first, score sheets and lines stay. A
file that could not be brought under the limit by that is not written.

"Mein Skat" lists the series latest first (date, games, own place and points,
the other players), opens the score sheet and from there a game in the
recording window with the teacher review and its drill button. Deleting one
evening or club game removes its recordings, its entries in the game log and
its stored review moments; drill positions stay. The fingerprints of deleted
games are remembered, so a series that is still running does not bring them
back: continuing it shows the evening again with the whole score sheet, but
only the new games can be opened or are counted.

## Focused counting training (D-71)

`skat_app::TrainingSession` is a small plain state machine outside any
`Session`; it owns no game, score sheet, recording or file. Topics are the
two focused-retrieval families (`TrainingTopic::TrumpfOutside`,
`ProvenVoids`). Each `TrainingFixture` is a fixed position: a seed for
`Game::new` with `RuleConfig::default()`, a recorded action prefix
(bidding, Skat, announcement, card play), the intended seat (whose turn it
is) and one question. `TrainingFixture::view` replays the prefix through
`Game::apply`, rejects an illegal action, a position that is not the seat's
card-play turn or a question outside `retrieval_questions`, and returns only
that seat's `PlayerView`; the full game is dropped. Question, help,
expected answer and feedback come from the view's `Knowledge` via
`skat_analysis::counting::derive`, as in the quiz, so hidden-card
substitutions with identical views give identical tasks.

Initial set (version 1 each; a changed position gets a new version):

| Fixture | Seed | Seat, role | Game | Question |
| --- | --- | --- | --- | --- |
| `TrumpfDeclarerFarbspiel` | 1 | Hinterhand, declarer (own discard known) | Karo | Trumpf outside: 2 |
| `TrumpfDefenderGrand` | 19 | Vorhand, defender (Skat unknown) | Grand | Trumpf outside: 1 |
| `VoidsDeclarerGrand` | 0 | Vorhand, declarer | Grand | Proven Trumpf voids: 2 |
| `VoidsDefenderFarbspiel` | 3 | Hinterhand, defender | Kreuz | Proven Herz voids: 1 (0 one card earlier) |

Null has no Trumpf, so the Trumpf topic has no Null fixture. These four are a
baseline, not #50's varied transfer set.

Commands: `Topic`, `Assistance` (existing support levels), `Help`,
`Answer`, `Skip`, then `Retry` (same task) or `Next` (next fixture of the
topic, cycling); a refused command changes nothing. Help is recorded once
and stays assisted for that presentation; `VisibleAid` starts assisted.
Every presentation emits an `Opportunity` and is numbered per fixture within
one entered training (`presentation`); the frontend records each in its own
`AttemptKind::Training { attempt: presentation }`. A topic switch or leaving
with an open task records no answer or skip.

GUI: **Game → Counting training …** replaces the whole window content with
the training screen (banner with **Back to the game** and the learning
history). While it is open, the live session is not drawn, its opponents and
coach are not driven and no command reaches it; pending background results
wait in their channels. The screen shows contract, bid, roles, completed
tricks with seats, the trick on the table, the hand, and the own discard or
that the Skat is unknown.

Catalogue mode extends this same `TrainingSession` (D-73), retaining the old
four-fixture identities. The twelve accepted anchored positions reconstruct
through `PracticeCase::find(id, 1).position()`, never `Deal::from_seed`.
The task view contains only the permitted view and question; feedback is separate
until answer/help/skip. Format 5 retains typed `focus` transitions in the same
`LearningHistory`, with shared attempt IDs, limits, atomic save, reset and
recovery. Mechanism judgements retain shared-analysis provenance and stay out
of counting deviations. See [catalogue sessions](practice-catalogue.md#session-behaviour-and-conservative-exposure)
for exposure eligibility, support, migration and conservative limitations.

## Mechanism-response summary (D-74)

The existing immutable FocusEntry stream derives explicit conditional
response categories and per-task/version/context/help/exposure/eligibility
counts. It does not alter counting ResponseCategory or persist a second store.
Unique opportunities retain unknown/unanswered denominators. No catalogue
reconstruction occurs in summaries; the frontend caches them until mutation.
See [supported scope and windows](mechanism-responses.md).

## Reserved learner validation (D-75)

A deliberate entry inside training selects Initial or Delayed, four reserved
cases each, through the same catalogue reconstruction and FocusSession.
`PRACTICE_CASES` remains the twelve public positions; only explicit validation
entry resolves the selected reserved case. Galleries show the chooser and the
same form on an explicitly labelled public practice case, never reserved views.

Format 5 adds optional `ValidationEvidence` only for reserved identities and
explicit `Unclear`/`Stopped` settlements. Build, set/protocol version, UTC
session/submission timestamps, explicit external exposure and verbatim own
words/clarity share the existing focus stream and atomic file. Unknown or
inconsistent IDs, revisions, questions, scores and metadata are refused.
Formats 1–4 migrate without replacing old observations; their exposure is
conservatively incomplete. Old builds refuse format 5 instead of stripping
personal evidence. First response, sticky aid, prior exposure and repeats
remain distinct; unexpected outside aid records assistance and stops the session.
A failed validation save blocks feedback and advancement. Exact descriptive
counts and the actual signed elapsed interval are derived from retained events;
neither a reported absence of exposure nor a local file alone independently
proves external novelty. See the [preregistration](validation54.md).

## Running series (D-86)

`SeriesStore::open(path)` returns what the file holds (`Stored::Nothing`,
`Series(session)` at the stored decision, or `Unreadable`, after moving the file
to `<name>.unreadable`). `SeriesStore::save(&session)` returns at once; its own
thread writes `<name>.tmp`, syncs it and renames it over the file, and dropping
the store finishes pending writes. A session is stored once anything has
happened in it; a practice attempt leaves the file as it is, a finished series
and God Mode delete it.

The file is `{format, version, games}`: the recordings (D-65) of the finished
games in order, then of the game in progress. Resuming replays each game through
a new session built from the first recording's configuration, checks the dealt
header (context with opponent seeds and model identity, seed, rules, deal) and
the replayed recording against the stored one, and takes own actions as played,
so notes, debriefing and post-game review cover them again. Coach and
assistance settings are the frontend's own and are set after resuming; open
questions and dialogues are not stored. Deleting the player's data (game log
and learning history) leaves this file; continuing it does not record a
finished game that is missing from the log again.

The Godot table keeps the file beside the learning history and uses it only
while it holds that history's lock. At its start it offers "Serie fortsetzen" or
"Neue Serie" (closing the offer continues); nothing is written and no opponent
moves before the choice. Changing a setting that starts a new series asks first
(as before) and deletes the file. Automated runs switch it off with
`GRAND_COACH_SERIES=off`; `--smoke` and the validation launcher never use it.
