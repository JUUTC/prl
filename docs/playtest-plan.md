# Basic Playtest Plan

> Draft, 2026-11-08. This is a delivery plan, not a replacement for
> [SPEC.md](SPEC.md). Stage status is **planned**, not implemented, unless evidence
> below says otherwise. Decisions and unresolved questions live in
> [open-questions.md](open-questions.md).

## Goal and baseline

Deliver a Windows build that can be downloaded, extracted and played without
installing Rust. First prove that moving, exploring and fighting feel readable;
then build a repeatable 10-15 minute dungeon run with loot and save/resume.

The repository now has P1 foundations and P2 fight/retry code: a fixed logical
arena, validated tile/actor fixture content, command/energy scheduling, recursive
shadowcasting and memory, deterministic melee/AI, death/new run, placeholder
rendering/audio and HUD/input. The versioned RON snapshot proof now includes
fresh-headless-ECS continuation and canonical hashes (I-008). A Windows packaging
workflow is included. P3 now boots a seeded two-floor crypt with persistent
stairs/return travel, loot/equipment, consumables, examine and a guardian endpoint
(I-012/I-017/I-026/I-027). I-034/I-035 add the native inventory workspace and
accepted action/review flows with independent persistent warning options.
P4 now adds playable single-slot Continue,
checkpoint/quit-save and death-barrier recovery (I-030), plus persistent text
dead-run morgues (I-031); skills and production
pack manifests remain deferred. Windows hands-on acceptance remains pending.
See [playtest-guide.md](playtest-guide.md).

The recorded UX decisions are 64x64 world tiles, integer zoom, independent UI
scaling, `bevy_ui`, Pixelify Sans/Silkscreen, and cosmetic movement tweening.
The concurrent animation/UX session is now recorded in
[art-production.md](art-production.md) and [the Gravebound reference](style/gravebound-p0.md).
Q-006 records that integration. Gameplay P0-P5 and art P0-P5 are separate gates;
placeholder movement code does not approve final sprites, geometry or timings.
The 2026-11-11 CDDA sourcing pivot reduces animation scope to the selected
tileset's supplied frames/facings; static sprites are acceptable. The
[art-production override](art-production.md#current-direction-override-2026-11-11)
supersedes bespoke-animation gates. I-039 tracks licensing, coverage and a
representative integration proof. The audited UltiCa subset and opt-in world
renderer are now delivered; this is not final art or Windows hands-on acceptance.
The [tileset integration plan](tileset-integration.md) now records a verified
UltiCa candidate pin and crypt mappings. T0-T4 / I-040-I-044 track
subset rights, conversion, renderer proof, item icons and Windows acceptance;
the candidate is not the selected shipping pack. Keep the current runnable
placeholder path until the replacement passes review.
Use `--tileset=ultica` or the packaged `Launch-UltiCa.cmd` to inspect the candidate.
The earlier animated placeholder player is used with candidate scenery by
default; `--player=ultica` selects the static fixed-kit candidate. New runs
start at a small outdoor approach. The bounded item-art pass adds shared sword/mail
icons to the existing inventory and visible ground marker; potions/scrolls remain
category/text placeholders. Inventory controls/layout are unchanged; human visual
review and consumable artwork remain open.
The skills/character and scroll/Codex interviews record future rules in
Q-030–Q-035 and I-037/I-038; they are not implemented in the present playtest.
The defaults below remain proposals for the slice, not recovered timing answers.

## Next systems work from the interview (2026-11-11)

Visual acceptance is not a prerequisite for the following headless work. The
playable code has a bounded first-run race/class and stat point-buy screen, but
no stat-driven gameplay, skill ledger/gain stream, general unknown-scroll Read
or Codex. Saving/morgues and the inventory workspace are foundations, not
delivery of those broader systems.

| Priority | Bounded increment | What can proceed | What must not be assumed |
|---|---|---|---|
| 1 | Creation validation and section state (I-046) | Headless draft validates accepted point-buy costs/bounds, stat/skill budgets and starting cap; independent Default/Customize/Random sections preserve edits on class change and require explicit resets. I-037 adds first-run identity/stat selection and persistence | Revised class allocations, racial skill bonuses, gear economy and random distributions are still open. The first-run slice does not apply mechanical effects, generate rolls or validate gear |
| 2 | Progression simulation (I-047/I-006) | Prototype compares experimental opponent-rating curves, zero-skill growth, repeated targets, a practice cap and opportunity-frequency sensitivity; see `docs/skill-growth-simulation.md` | This is expected-value tooling, not combat calibration or runtime behavior. Old hit-probability formula, Tactics, school-specific Magic skills and legacy pacing are not accepted defaults |
| 3 | Live progression and creation integration (I-037) | After the needed catalogue/content and model decisions: stat/skill ledger, isolated RNG, save migration, known-only comparisons, HUD and morgue history | Stealth's role is partly decided, but ability mapping and gain/check calibration, racial aptitudes, class allocations and final growth parameters remain decisions, not programming details |
| 4 | Scroll/Codex increment (I-038) | Preserve the accepted physical-item identity, unknown-target selection, consumption, run knowledge and quick-slot rules when designing the slice | Do not expose a Read button backed by arbitrary fizzle probabilities. Misfire/ID formulas, spell families/levels, per-type bonus properties and supporting Magic/Identification state must be specified first |

I-028 stacks have accepted exclusions and pickup/transfer direction, but exact
compatibility fields and merge-on-identification policy remain open. Broader
slots/encumbrance depend on character stats. Town/storage, crafting, optimizer,
custom filters and full overworld remain later slices, not prerequisites for
these foundation increments. Windows/4K/audio/visual feedback gates remain open
and should not be marked accepted merely because the package builds.

## Scope of the first complete slice

| Include | Defer without changing the full-game spec |
|---|---|
| One prebuilt Human Warrior; visible seed and Normal difficulty | Full race/class selection, point-buy UI, other difficulty presets |
| Eight-direction movement, wait, doors, stairs, look/examine | Auto-explore, click-to-travel and long-distance travel |
| One two-floor seeded crypt; three enemy types including a final guardian | Overworld generation, towns, other dungeon themes, 60-80 monster bestiary |
| Physical melee, glance/block/crit/armor, simple enemy AI | Ranged combat, magic, elemental statuses and complex AI |
| Light radius, FOV and remembered terrain | Day/night, dynamic fire and shader polish |
| 10x6 grid inventory, weight, equipment, potion, Normal/Magic gear, Identify scroll | Bags, full affix catalogue, crafting, vendors, pack animals and houses |
| Swords gains, skill display, Power Level and a tested unlock under the revised skill model | Full revised skill catalogue, synergies and long-run balance; removed Tactics is not a slice requirement |
| Quit-save, overwritten checkpoint, permadeath, morgue and retry | Explorer respawn, profile feats, Malgareth, blight and NG+ |
| Minimal data-driven base pack, theme, licensed placeholders and basic SFX | Mod browser, complete patch operations, scripting, original art and music |

The guardian is a **playtest endpoint**, not Malgareth or a full-game victory.
Completing the slice shows a summary and allows a new run; it does not award
campaign victory feats. Hunger is off using the spec's existing world knob.
Features not implemented must be hidden or labelled unavailable, never presented
as functional controls.

## Stages and acceptance gates

The detailed implementation contracts, prerequisites and extension checks through
P1 are in [foundation-plan.md](foundation-plan.md). That plan starts a minimal
tile/actor content loader before P1; P3 expands it to the dungeon/loot definitions.

Stages are ordered by prerequisites, not estimated dates. Each stage ends in a
launchable build; do not accumulate several systems before testing interaction.

| Stage | Prerequisites | Main owners | Deliverable | Exit gate |
|---|---|---|---|---|
| P0 - Launch and distribute | None | `prl`, `prl_ui`, `prl_render` | Windows package with camera, test room and boot/error screen | Fresh extraction launches without Rust; assets resolve outside the repo; build identity and log location visible |
| P1 - Walk and see | P0 | `prl_core`, `prl_render`, `prl_ui` | Fixed test room, scheduler, movement, doors, FOV, light and HUD | Idle/menu time freezes rules; speed/action-cost tests pass; movement/zoom/input smoke test passes |
| P2 - Fight and retry | P1 | `prl_core`, `prl_content`, `prl_ui`, `prl_audio` | Small combat arena with three enemies, death and retry | At least three short runs completed; damage log agrees with rules; fast/normal animation produce identical outcomes |
| P3 - Explore and loot | P2 | `prl_gen`, `prl_content`, `prl_core`, `prl_ui` | Two-floor seeded crypt, persistent instance, inventory and endpoint | 100-seed connectivity check passes; same seed/content/commands reproduce state; loot/equip/identify loop works |
| P4 - Grow and resume | P3 | `prl_core`, `prl_save`, `prl_ui` | Skill gain, unlock, quit-save, checkpoint and morgue | Save/resume reproduces state; dead saves cannot reload; skill gain tests cover real challenge and no-gain cases |
| P5 - Basic playtest candidate | P4 | All existing crates | Packaged 10-15 minute run, help/options, regression fixes | Two end-to-end runs plus death/resume scenarios pass on Windows; no known progression or data-loss blocker |

**First external hands-on build: P2.** Loot, full art and progression must not delay
learning whether movement and combat feel good. **Complete basic slice: P5.**

### P0 - Launch and distribute

Build only **Windows x86_64** as the initial playable target, per the iteration
discussion. Linux/macOS remain supported-platform goals; their playable build
matrix is deferred, not removed from the spec.

Use a native Windows runner for distribution. Package `prl.exe`, assets, licences,
build/commit identifier and a short launch/readme file as a downloadable ZIP.
Test from a fresh folder whose working directory is not the repository. Surface
missing assets and unsupported graphics explicitly, with an actionable log.

Native Windows `cargo run -p prl -- --dev-assets` is the local playtest loop.
Packaged launches omit the flag and require adjacent assets even in debug builds;
missing or malformed package content cannot silently load the checkout (B-006).
Use debug builds
locally; measure a small playtest profile for downloadable builds. Benchmark
dynamic linking/linker changes before adopting them (**Q-011**); distributed
builds must not require a development DLL. Avoid repeated full release builds or
building all three platforms for each small change.

### P1 - Walk and see

Implement stable actor ordering and command validation before animation. Cover
speed 50/100/150/200 and 50/100/150-energy actions, including multiple actions per
tick and carried energy. Resolve diagonal corner rules through **Q-008**.
Rejected commands must explain why and use the documented no-time default.

Show HP, stamina, seed, message log and a turn/clock indicator. Browsing inventory,
look mode and settings takes no turns; equipping and consuming later do. Losing
window focus or opening help must not commit buffered actions.

Render 64x64 tiles with nearest filtering/integer world zoom and independent UI
scale. Use licensed DCSS CC0 placeholders at 2x when verified; repository-owned
temporary shapes or the generated Gravebound placeholder atlas can unblock
P0-P2 without implying an art-direction change or art P1 completion.
Do not wait for the final palette or titles to implement the shared theme.

### P2 - Fight and retry

Use one slow melee enemy, one normal melee enemy and one faster enemy to expose
scheduler errors. Add awareness/chase/attack states; complex noise, factions and
pack tactics are deferred. Use the physical pipeline in
[combat.md](combat.md), resolving facing/block details through **Q-009**.

Display attack, damage, glance, block, critical and death outcomes from resolved
core events. The player must be able to explain why HP changed. Retry creates a
new run rather than restoring a dead character. Basic attack/UI SFX need an
independent mute/volume control and verified licences.

Record playtest findings about targeting, input, camera, readability and perceived
waiting before adding polish.

### P3 - Explore and loot

Current foundation: `prl_gen::generate_crypt_floor` creates a single validated
rooms/corridors floor from the versioned content settings in
`assets/packs/prl/data/dungeons/playtest_crypt.ron`. It reserves distinct
entrance/exit cells and validates all walkable cells using the same terrain/corner
rules as gameplay. Headless tests repeat 100 seeds and walk to the exit and back
via real commands with matching hashes (I-026). `CryptPlaytest` now composes
two 32x24 floors, content-defined encounters, optional corridor doors, supplies
and rewards from `data/dungeons/crypt_playtest.ron` (I-027). Both floors are built
up front; only the active one is scheduled. Return travel restores terrain,
memory, enemies and ground items instead of regenerating them. The final
skeleton is the guardian; Enter at its exit completes the slice after it dies.
Floor one's arrival marker has no overworld destination. See
[world-generation.md](world-generation.md#current-playable-crypt-i-027) for
run-local identity/frozen-floor limits and
[items-and-crafting.md](items-and-crafting.md#current-p3-subset) for item limits.

Start with one rooms-and-corridors generator. Validate spawn, stairs, doors and
guardian reachability using the same movement rules as gameplay, not a looser
flood-fill. Guarantee a return route. Leaving/re-entering preserves killed enemies
and looted containers; automatic monster respawning is not introduced.

Load the slice's definitions from `assets/packs/prl` with `ContentId` references
and validation. Implement only the primitives required here; full content-pack
management follows later. Bad required content fails visibly rather than yielding
an apparently successful but unwinnable run.

Use the spec's pickup/equip/quaff/read costs. A full backpack or overweight action
has clear feedback; no item disappears on a failed transfer. Implement a small
Magic-affix subset and one Scroll of Identify, not six rarity systems at once.

Build the gear-tool foundations here, even though the full tools come later:
combat stats come from one pure `derive_stats` function, the backpack and
equipment are `ContainerId` containers moved by one atomic transfer command, and
the equip screen shows a basic comparison against the equipped item using that
function ([gear-and-storage.md](gear-and-storage.md#foundation-contracts)).
Ground item labels go through the shared `ItemPredicate` rule type with the
built-in Default loot-filter preset loaded from content data, so later custom
filters do not need a second rules path.

### P4 - Grow and resume

Current bounded persistence slice: I-029 adds the headless
[`SnapshotStore`](architecture.md#current-p4-save-lifecycle-i-029i-030) API with
versioned checksummed files, validated restore and synchronized atomic
replacement. I-030 wires it to automatic Continue, installed crypt-content
compatibility, quit-save, provisional checkpoints, visible errors and
death-barrier recovery. The interval remains a proposal under Q-012. Skill
progression remains independently blocked by Q-010; persistence does not choose
a challenge model.

Implement trained versus effective skill values and PL as specified. **Q-010**
blocks combat gain: the always-hit rule cannot simply supply `p = 1` to the gain
formula, which would yield zero progress. Settle and test a challenge model rather
than quietly changing hit chance or the gain curve.

Normal gameplay retains the spec's slow progression. Verify one threshold unlock
using a labelled developer fixture just below that threshold; do not multiply
production gains to make a 15-minute run reach Master. Record actions/gains for
later pacing simulations; a short playtest does not establish 20-hour balance.

The current playtest save preserves seed, generated crypt state, RNG, actor state,
clock, floors, inventory and feedback. It uses atomic writes at the configured
checkpoint boundaries and on quit. Test interruption during writing,
incompatible/corrupt saves, resume equivalence and death-barrier recovery.
Resolve checkpoint frequency via **Q-012**; profile, morgue, skills and general
content-pack compatibility are not part of the save-lifecycle increment.
I-031 adds dead-run text reports before barrier cleanup, with seed,
clock/actions, location, cause, carried gear and recent messages. I-032 now
adds durable lifetime player kills within each run and confirmed abandonment
reports/recovery barriers. Legacy saves label pre-migration kills unknown.
Skills/settings/victory records and the history screen remain I-032; the bounded
recent log must not be presented as complete run history. These reports do not
close P4's progression gate.

### P5 - Package and evaluate

Provide new run, continue (only for a valid living save), controls/help,
zoom/UI scale, audio settings, reduced-motion/fast presentation and quit.
Run the checklist below against the downloadable Windows package, not just the
developer checkout. Fix blockers before expanding to the next systems.

## Gear and storage delivery

The full design is in [gear-and-storage.md](gear-and-storage.md). It is phased so
it does not delay the basic slice:

| Part | When | Why then |
|---|---|---|
| `derive_stats`, containers, atomic transfers, basic compare tooltip | P3 | Loot/equip arrives at P3; retrofitting a second stats path later would let comparisons disagree with combat |
| Inventory/item interaction design and clickable synthetic study (I-033) | Delivered; review before Bevy UX work | [Inventory UX](inventory-ux.md) defines equipment/backpack/details/ground, known-only comparisons, healing, explicit Identify, costs and failures; this is not the in-game UI |
| Bevy read-only inventory workspace, then action journeys (I-034/I-035) | Implemented; Windows/4K/human UX acceptance pending | Native equipment/grid/List/details/ground, pointer/keyboard, safe stay-open, danger/damage closure, persistent per-category warnings and explicit known Identify sources (B-010 fixed). No new unknown-scroll reading rules |
| Free backpack placement/90-degree rotation and explicit Organize (I-036) | Implemented after workspace/action flows; human acceptance pending | Headless zero-cost atomic commands, snapshot v5 orientation/v4 migration, drag/drop, click-place and keyboard parity; deterministic best-effort all-or-nothing Organize, never silent pickup repacking. Snapshot v6 separately adds stack quantities |
| Full comparison view (sets, both weapon loadouts, reference target) | After P5, with more affixes/sets | Needs more item types than the P3 subset |
| `ItemPredicate` rules and the Default loot-filter preset for ground labels | P3 | Ground loot arrives at P3; one rule language serves filters, auto-sort and optimizer constraints |
| Custom loot filters, all presets, editor, auto-pickup, import/export | After P5, before or with the first town slice | Needs enough item variety for filtering to matter |
| Optimizer (on demand, preview then apply) | After P5 | Needs the full comparison and several equippable candidates |
| Bank/house storage tabs, auto-sort rules, kits/refill | First town/housing slice after P5 | Storage only exists once towns or houses exist |
| Crafting from storage | First crafting slice | Uses the same site-access rule as storage transfers |

Open choices are tracked as Q-022 to Q-027; work items as I-012 to I-018 in
[backlog.md](backlog.md).

Packing/dragging/rotation/Organize is implemented per Q-031 in I-036,
but remains distinct from stacks/locks and the other I-028 breadth. The original
study predates the interview. Inventory work preserves the separate art/Foundry
effort and its production gates. Unknown-scroll Read, skill gain/risk-reward and
discovery semantics are deferred for brainstorming, not inferred from that study.

## Animation and UX contract

These constraints follow the spec; timing and input policy remain provisional:

| Concern | Required invariant | Initial proposal / question |
|---|---|---|
| Rules vs presentation | Animation never changes ticks, RNG, damage, visibility or command outcomes | Resolve rules first, emit ordered presentation events; Q-007 |
| Idle animation | Sprites can animate while waiting without advancing the world | Short idle loops; Q-007 |
| Movement | Logical occupancy/FOV come from core, not tween positions | Brief tween plus instant/fast mode; exact durations open in Q-007 |
| Input under motion | No accidental extra turn or stale-target action | No multi-command backlog; validate each accepted intent against current state; Q-007 |
| Combat feedback | Outcomes remain readable with motion/audio off | Text/icon feedback plus optional hit flash; Q-007 |
| Accessibility/display | UI and world zoom remain independent; no information depends only on colour or sound | Check 1080p and 4K at multiple UI scales; target hardware in Q-013 |

Measure input-to-feedback, frame time and visual backlog on the same replay in
normal and fast modes. Record hardware and resolution; choose numeric performance
budgets through **Q-013** rather than asserting an unmeasured FPS guarantee.

Do not introduce animation-complete waits into the energy scheduler. If animation
backlog builds up, shorten/skip presentation, not gameplay. Final animation
timings, interpolation style and repeat behaviour must incorporate Q-006's source.

## Working with unanswered questions

Use one canonical register in [open-questions.md](open-questions.md) for
decisions and [backlog.md](backlog.md) for open work items and bugs. When work
uncovers an ambiguity, add an ID immediately, with affected stage, status, working
default and next action. Refer to that ID from tasks and code reviews.

Only the dependent task is blocked. For example, Q-010 blocks skill-gain wiring,
not movement, combat damage, rendering or saves. Independent stages/tasks can
proceed when their own prerequisites and decisions are satisfied.

Reversible defaults can be implemented when clearly labelled and covered by tests.
Do not invent answers for high-impact rules or claim defaults came from an
interview. At each stage review, resolve ready questions, add discoveries and
record accepted decisions in the relevant system doc. Keep the question ID and
resolution/source in the register; do not delete the history.

## Validation and playtest record

**2026-11-11 UltiCa candidate increment (00449d2, packaging fix d12ed5f):** format, workspace
Clippy with denied warnings, 217 Rust tests (one existing ignored balance probe)
and denied-warning rustdoc pass. Seven converter/package tests, deterministic
regeneration from the pinned ZIP and preserved originals, and stdlib-only
complete image/source/notice inventory verification pass. Headless comparisons
preserve identical command results/snapshots with both art sources and all
Normal/Fast/Off motion settings; missing mappings, image corruption and invalid
manifest data reject.

Native Bevy/Xvfb Linux smoke launched an extracted package from `/tmp` without
`--dev-assets`, using an isolated save directory. Candidate art loaded; movement,
1x/2x zoom, 1280x900/720 resize and inventory browsing were exercised. Graceful
quit wrote the save and restart continued it with the revised stone-wall/wooden
up-stair art. Removing only the packaged candidate PNG produced the boot-error
screen and exit 1 despite a valid source-checkout atlas; restoring it and omitting
the selection flag loaded the procedural atlas and exited normally. This is
technical evidence, not final art or human usability approval. No audio device
was available. Windows workflow 42957259134 passed all gates, uploaded the
playtest artifact for d12ed5f, and verified the packaged asset/licence inventory.
Hands-on Windows launch is still pending (I-044); successful packaging is not
proof that a user machine launched it.

Run the smallest affected tests during iteration; run workspace format, clippy,
tests and warning-free docs before stage handoff. Add the planned CI gates in P0;
they are not configured merely because standards describe them. Keep headless
tests in core/generation without presentation features; avoid workspace feature
unification turning those targeted tests into full renderer builds.

| Candidate scenario | Evidence to record |
|---|---|
| Launch extracted ZIP, create run, quit | Commit/build ID, OS/hardware, asset resolution and log location |
| Idle 60 seconds; browse help, settings and inventory | State/RNG/clock unchanged, excluding presentation and settings |
| Move, wait, open door, bump blocked tile | Intended command count, energy/clock changes and visible rejection feedback |
| Fight each speed class; replay fast vs normal | Equal core state hashes and damage log; no animation backlog/input loss |
| Explore both floors, loot, equip, identify, drink | Reachable endpoint/return route; correct costs and inventory contents |
| Save/exit/resume; interrupt checkpoint write | Equivalent next-command outcomes; valid previous save or explicit recovery error |
| Die and attempt continue; start new run | No resurrection via old save; morgue present and fresh run valid |
| Resize, change zoom/UI scale, mute/reduce motion | Legible HUD/log/tooltips; same gameplay with optional effects disabled |

Each stage handoff records status, commit/build ID, scenarios run, observed result,
known issues and related question IDs here. No stage is marked done just because
its code compiles.

| Stage | Status | Evidence / remaining work |
|---|---|---|
| P0 | Implementation present | Packaging workflow and boot errors added; extracted-package Linux software-rendering smoke passed; Windows launch acceptance pending |
| P1 | Implementation present | Commands/scheduler, shadowcasting, map memory and input/HUD/zoom implemented. I-008 proves fresh-headless-ECS continuation with different entity allocation and canonical hashes; B-009 now adds cosmetic walking, camera/bar follow and Fast/Off modes. Windows/4K acceptance pending |
| P2 | Implemented; awaiting hands-on Windows playtest | Combat, AI, death/new run, HP bars, damage numbers, motion Normal/Fast/Off, generated placeholder audio. Linux Xvfb smoke run passed; Windows launch and audio device unverified (I-001, I-004, I-005) |
| P3 | Playable implementation; Windows hands-on acceptance pending | Persistent two-floor crypt, loot/equipment/consumables, shared comparisons/filter, examine and guardian endpoint; native inventory workspace/actions now delivered. Automated repeatability/restore checks cover 100 constructed crypts; three scripted command-only runs complete both floors, loot/identify, return and retry. Required sidecar boot failures are tested. Fresh unknown scrolls require the deferred Read design, not hidden automatic source lookup. This is not Windows launch/audio/4K acceptance or full pack management |
| P4 | Playable persistence and terminal-run accounting implemented; stage remains open | I-030 wires Continue, 20-action/floor checkpoints, quit-save and death-barrier recovery. I-031/I-032 add text morgues, per-run lifetime kills and abandonment recovery. Q-012 remains provisional; crash windows, checkpoint rollback, Windows hands-on acceptance, skills (Q-010), profile and future skill/settings/victory history/UI remain open |
| P5 | Planned | End-to-end candidate depends on earlier gates |

Foundation follow-up, 2026-11-09: B-006 now requires explicit checkout-asset
opt-in, including for debug packages; missing/incomplete/malformed package tests
exercise the actual content loader. I-008 adds the fresh-ECS/RNG/outcome/hash
continuation and a versioned golden digest. These are automated foundation
checks, not a packaged Windows launch or hands-on stage acceptance.
Workspace format, clippy (`--all-targets`, warnings denied), tests (116 passed,
one ignored balance probe) and warning-free API docs passed on Linux.
The isolated core/content test run also passed (66 tests), without presentation
feature unification.
The separate local session owns Foundry preflight (I-025); no cloud/art pipeline
work is part of this follow-up.

P3 foundation follow-up, 2026-11-10: I-026 adds the headless crypt-floor proof
without changing the runnable arena. Workspace format, clippy (all targets,
warnings denied), tests (125 passed; one ignored balance probe) and warning-free
API docs passed on Linux. Isolated core/content/generation tests passed
(75 tests) without presentation features. Across 100 seeds, generated layouts
repeat exactly and gameplay commands traverse the reserved exit and return;
additional boundary-dimension and corner-shortcut tests pass. I-027 remains the
next playable integration task. No Windows hands-on acceptance is claimed.

P3 playable integration follow-up: I-012/I-017/I-027 now have implementation
and regression coverage. Snapshot v3 retains frozen floors and inventory;
arena v2 migrates automatically. Multi-floor command continuations are compared
against RON-restored state, including combat RNG and retained feedback.
Pickup is 50 energy, equip/unequip 100 (Body 300), quaff/read/stairs 100.
Browsing/examine/filter toggles are free; rejected actions leave rules and
ownership unchanged. The fixed 60 kg cap, item numbers and appearances are
provisional slice data, not accepted interview balance decisions.
Hands-on Windows runs/audio and feedback remain I-001/I-004/I-005/I-007;
4K/UI-scale checks remain I-002. Held-key repeat I-023 and walk tween B-009 were
deferred at this delivery; the later autonomous increment below implements them.
The local Foundry/art effort is unchanged.

Verification for the playable increment: workspace format, clippy (all targets,
warnings denied), tests (144 passed; one ignored balance probe) and warning-free
API docs passed on Linux. Isolated core/content/generation tests passed
(90 tests). A copied executable/assets package launched outside the checkout
under Linux Xvfb/software rendering, stayed responsive through seven pickups,
inventory, UI scaling to 2x, modal scrolling, retry and help, and logged no
errors/panics. Screenshots confirmed the inventory at 1x and the scrollable
2x modal. This verifies neither a real audio device nor Windows/4K acceptance.

P4 storage foundation follow-up (I-029): workspace format, clippy (all targets,
warnings denied), tests (155 passed; one ignored balance probe) and warning-free
API docs passed on Linux. Isolated content/core/generation/save tests passed
(101 tests). Eleven storage regressions cover disk continuation, lower-floor
restore/return, atomic overwrite, interrupted temporary files, replacement failure,
corruption/size/version handling and dead-state rejection. The executable's
save/resume controls remain unavailable until I-030; no live checkpoint/death
invalidation, power-cut durability or packaged Windows Continue claim is made.

P4 playable persistence follow-up (I-030; commits 779edb4/2a663ae): startup
continues a valid save, rejects corrupt/content-incompatible files without
replacing them, and recovers a death barrier into a committed next crypt run.
Headless regressions cover 20-action and floor-transition checkpoints, quit-save,
visible write failures, death invalidation/retry and interrupted cleanup.
Workspace format/clippy/tests/docs pass on Linux (165 passed, one ignored);
Windows workflow 42763594336 passed headless tests, lint, docs, executable build
and package upload. This does not verify an interactive Windows launch or
hands-on Continue, and does not close Q-012's crash/power-loss questions.

P4 dead-run records follow-up (I-031; commit 056b253): death now archives a
text morgue before save cleanup, and startup/retry preserve or recreate the report
before clearing the death barrier. Archive failures are visible and keep recovery
blocked; a pending new-run save retries even after its one-frame outcome has
been consumed. Identical retries do not duplicate or overwrite reports, and
conflicting reports remain untouched with explicit errors. Reports retain
known-only gear and label missing lifetime counters rather than counting a
bounded log. Linux format/clippy/tests/docs gates pass (173 passed, one ignored);
the isolated save suite passes all 27 tests. Windows workflow 42769587931
passed headless/workspace tests, lint, docs, executable build and package upload.
Windows hands-on acceptance, full run history/accounting (I-032) and combat
skill progression (Q-010) remain open. No art or combat-balance change is included.

Autonomous input/accounting follow-up: I-023 adds held movement/wait with
conservative interrupts, configurable session timings and guided key remapping.
B-009 adds cosmetic walking, matching camera/HP-bar follow and Normal/Fast/Off
handling; no action waits for animation. I-032's clear current scope adds per-run
lifetime player kills, snapshot v4/v2-v3 migrations with past totals unknown,
and text abandonment reports/barriers before replacement. Future skills,
character/difficulty settings, campaign victory and history UI are not claimed.
The art/Foundry effort, combat balance and hardware-dependent acceptance are
unchanged. Q-007/Q-012 remain provisional.

Linux workspace format, strict all-target Clippy, tests (190 passed, one ignored)
and warning-free API docs pass. The isolated save suite passes all 31 tests.
Timing tests measure initial delay/interval/no-burst behavior and the 25% HP
cutoff; render tests measure source/midpoint/destination, interruption, mode
changes, camera/bar alignment and unchanged core state. Recovery tests cover
abandonment, failed archives, mixed terminal barriers, legacy kill-count
migration and counters surviving feedback eviction. These are not Windows
interactive/4K/audio acceptance.

Delivery commits: baf2ac8, with typed archive-boundary errors in 4342f5d.
Native Windows workflow 42773843131 at 4342f5d passed format, headless and
workspace tests, strict lint, API docs, executable build, packaging and upload.
The downloadable artifact is `prl-windows-x86_64-4342f5d49398be7886d7110aa26cfdb1a837ec98`.
The earlier implementation run 42773301274 also passed.

A Linux Xvfb/software-rendered smoke exercised help, timing controls, guided
remapping/default reset, held waiting and two live retries; the resulting text
reports preserved committed action counts and marked the runs Abandoned.
With the delay/interval changed to 800/300 ms, stepping off entrance supplies
then holding Wait for 1.5 s recorded five actions (move + initial wait + three
repeats), without a command backlog. A separate clean Continue/movement/
`WM_DELETE_WINDOW` run exited normally, logged no application errors and saved
its one committed movement action. Direct X-window destruction is not a normal
close request and was excluded from quit-save acceptance. No physical audio
device, interactive Windows launch or 4K display was verified.

Native inventory follow-up (I-034/I-035; B-010 fixed), 2026-11-10:
equipment/grid/List/details/ground replace the text overlay. Actions use shared
core validation, stay open when safe and close after visible danger/damage;
independent warning preferences survive death/new runs/restarts outside snapshots.
Known Identify sources are chosen explicitly; fresh unknown scrolls are not
silently decoded. General Read remains deferred; packing/rotation/Organize
was not part of this workspace increment (see the later I-036 follow-up).

Linux workspace format, strict all-target clippy, tests (201 passed, one ignored),
warning-free API docs and native build pass. Nine inventory regressions cover
knowledge safety, free browsing, source consumption, safe/danger action recovery,
one-shot widget activation and independent overlapping warnings. The earlier
browser model still passes 11 tests. Native Xvfb/software rendering checks cover
pointer pickup/equip/Grid/List/Options, keyboard selection/review/checkbox/cancel,
1280x900/720 with actual 2x UI scale, scrolling and off-screen focus reveal.
Clean quit/Continue and warning disable/restart/re-enable pass. An intentionally
corrupt preference file remained untouched, visibly reported the error and was
replaced only after a deliberate option change. Idle widget replacement and
high-scale footer overflow found in this smoke were fixed before delivery.
See [inventory-ux.md](inventory-ux.md#native-workspace-verification-2026-11-10)
for limits. Windows/4K/human UX/audio acceptance and separate art gates stay open.

Delivery commit: 9265bb7. Native Windows workflow
[42788438271](https://github.com/JUUTC/prl/actions/runs/42788438271) passed format,
headless/workspace tests, strict lint, API docs, executable build, packaging and
upload. The uploaded artifact is
`prl-windows-x86_64-9265bb7d5eecc9ff5d838cb75fc9304e46303dd2`.
No packaged Windows launch was performed by this session.

Free organization follow-up (I-036, implementation commit 3d0ff6d), 2026-11-10:
atomic zero-cost same-bag placement, 90-degree rotation and explicit deterministic
best-effort Organize now work through headless commands. Orientation-aware
transfers and snapshot v5/v4 migration preserve items and run history.
Drag/drop uses real picking targets, click-place and keyboard share validation,
and List context returns after placement. Invalid moves, failed whole-bag
packing and interrupted drags preserve the original layout. No automatic pickup
repacking, unknown-scroll rules, stacks/locks or Foundry/art changes were added.

Linux format, strict all-target lint, workspace tests (212 passed, one existing
ignored probe), warning-free docs and native build pass. Native pointer/keyboard
checks cover rotation, placement, rejection/cancellation, explicit Organize,
List restoration, resize interruption, 1280x900/720 and actual 2x UI scale.
Free operations retained action count seven; normal equip/unequip advanced to
nine and subsequent packing remained free. Rotated v5 quit/Continue persisted
and no application errors appeared. See
[organization evidence](inventory-ux.md#native-organization-verification-2026-11-10).
Packaged Windows launch, 4K, physical audio, human UX acceptance and separate
art gates remain open.

Windows workflow
[42840683743](https://github.com/JUUTC/prl/actions/runs/42840683743) passed the
organization implementation at 3d0ff6d. The cancellation-feedback correction
in 1b723c6 passed the same final Linux gates and Windows workflow
[42841569929](https://github.com/JUUTC/prl/actions/runs/42841569929): format,
headless/workspace tests, strict lint, API docs, executable build, packaging and
upload. Final artifact:
`prl-windows-x86_64-1b723c6c370a2d33637cc5b3bf4428753ec7fe13`
(ID 13775054229). No packaged Windows launch was performed.

Headless play-probe evidence, 2026-12-13:
`crates/prl_gen/examples/play_probe.rs` drives bot policies through the
full playable crypt via real commands only: approach, floor one, floor two,
guardian, completion. The initial cautious-only sweep (heal above half HP,
nearest-hostile-first, equip once) completed 50/50 seeds with zero deaths,
run length 118-290 committed player actions, damage taken 43-170 (mean
~110), final HP 21-40 of 40, 3-9 heals per run, exactly 5 kills per run
(encounters are fixed content), ~21 pickups and 1-2 door opens; the identify
loop was never exercised and only one equip decision occurred per run.
The harness itself also produced `BlockedTerrain`/`CornerBlocked` rejection
spam when its naive pathfinder ignored the exact Q-008 corner rule: a harness
bug, but evidence that movement rules can confuse even an agent that knows
the map, worth watching for human players.

Follow-up probe sweep (same day, I-049), three configurations over seeds
1-50, all completing without harness errors after `cargo fmt`, strict
all-target clippy and the 11-test `prl_gen` suite passed:

| Policy | Outcome | Signals |
|---|---|---|
| cautious (heal >50%, equip, no identify) | 50/50 completed, 0 deaths | final HP 29-40 of 40; mean damage 90.7; 119-286 actions; 2 equips/run |
| cautious + identify (reward gear picked up at exits, both scrolls spent) | 50/50 completed, 0 deaths | 152/152 identify attempts succeeded (3 per run, both scrolls spent); mean damage 54.0; final HP 29-40; 4 equips/run; occasional `BackpackFull` rejection when supplies + rewards exceed the 60 kg cap |
| bold (no heals, no equip) | 0/50 completed, 50 deaths | died on floor 1 (8 seeds) or floor 2 (42); 40-52 total damage taken before death; 45-158 actions |

Findings recorded as
[I-049](backlog.md): difficulty pressure is near zero for a cautious
player and the whole range is decided by healing/equipment decisions — the
bold bracket dies every seed without ever reaching floor 3, which matters
for the I-007 arena retune, Q-004/Q-019 encounter numbers and the Q-010
challenge-gain model. The identify loop is now exercised and works end to
end (every scroll spent, every attempt accepted); identifying reward gear
roughly halves damage taken versus the no-identify cautious baseline in
this sample, so the loop has measurable value once its decision point is
visible to human players. With two equipment slots and fixed supplies there
is still little gear-comparison pressure (I-013/I-014), and the 60 kg cap
makes reward-gear pickup a real (if rare) decision. This is automated bot
evidence, not human feedback; Windows hands-on acceptance remains
I-001/I-004/I-005 and no balance change is included.

After P5, prioritize observed problems before breadth. The next slice can add a
minimal town/overworld link, dungeon resets, ranged/magic and character setup.
Housing, crafting, companions and NG+ remain later spec milestones. P0-P5 cover
selected parts of M1-M5 plus early setup/persistence; they do not mark those full
milestones complete.
