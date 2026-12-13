//! Headless play harness: drives the shipped crypt playtest with bot policies
//! and reports engagement signals (actions, HP economy, deaths, loot, IDs).
//!
//! Policies bracket the difficulty: `cautious` heals generously above half HP
//! and equips once; `bold` never heals and skips equipment, forcing every
//! scrap to be taken on base stats. `identify` additionally exercises the
//! identify loop: at each floor exit (once HP is safely above the quaff
//! threshold) one carried scroll is read on the highest-rarity unidentified
//! gear, so both carried scrolls are spent by the final exit.
//!
//! This is a diagnostic tool, not gameplay: it never changes rules or content.
//! Run with `cargo run -p prl_gen --example play_probe -- [--policy=<name>]
//! [--no-equip] [--no-heal] [--summary] [seeds]`.
// Diagnostic example: the harness intentionally prints its report and uses
// direct unwraps on validated content/fixtures, as the test suites do.
#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::enum_glob_use,
    clippy::struct_excessive_bools
)]

use std::collections::{BTreeMap, VecDeque};

use prl_content::{EquipSlot, ItemKind};
use prl_core::{
    BACKPACK, Command, CommandResult, CoreState, Direction, EQUIPMENT, StairDirection,
    TransferItems,
};
use prl_gen::CryptPlaytest;

/// Bot behaviour bracketing the difficulty range (I-049).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Policy {
    /// Generous healing above half HP, equips the best gear once.
    Cautious,
    /// Never heals, never equips: base stats only.
    Bold,
}

impl Policy {
    const fn name(self) -> &'static str {
        match self {
            Self::Cautious => "cautious",
            Self::Bold => "bold",
        }
    }
}

/// One completed bot run and its measured signals.
#[derive(Debug, Default)]
struct RunReport {
    seed: u64,
    died: bool,
    completed: bool,
    actions: u64,
    floors_visited: Vec<usize>,
    enemies_killed: usize,
    damage_taken: u32,
    healing_used: usize,
    pickups: usize,
    equips: usize,
    identifies: usize,
    identify_attempts: usize,
    door_opens: usize,
    rejected: BTreeMap<String, usize>,
    messages_seen: usize,
    final_hp: u16,
    final_max_hp: u16,
}

/// Aggregate signals over every seed of one policy.
#[derive(Debug, Default)]
struct Summary {
    runs: usize,
    completed: usize,
    died: usize,
    stalled: usize,
    identifies: usize,
    identify_attempts: usize,
    min_final_hp: u16,
    max_final_hp: u16,
    total_damage: u64,
    min_actions: u64,
    max_actions: u64,
}

fn config() -> CryptPlaytest {
    ron::from_str(include_str!(
        "../../../assets/packs/prl/data/dungeons/crypt_playtest.ron"
    ))
    .unwrap()
}

/// BFS over walkable cells; returns the first move command toward `target`.
fn step_command(state: &CoreState, target: prl_core::Position) -> Command {
    let start = state.player().unwrap().position();
    if start == target {
        return Command::Wait;
    }
    let blocked_by_actor = |position: prl_core::Position| -> bool {
        state
            .actors()
            .any(|actor| actor.position() == position && !actor.is_player())
    };

    // BFS over terrain treating closed doors as openable so the route can
    // reach them; the first step opens a door instead of walking into it.
    // Terrain follows the exact gameplay rule (Q-008 corner blocking). An
    // actor on the route is attacked by bumping into it, so it never reroutes.
    let blocked = |position: prl_core::Position| -> bool {
        state.map().tile(position).is_none_or(|tile| {
            let definition = state.tile_definition(&tile.definition).unwrap();
            definition.blocks_movement && !(definition.door && tile.door_open)
        })
    };
    let step_ok =
        |from: prl_core::Position, to: prl_core::Position, direction: Direction| -> bool {
            let tile = state.map().tile(to);
            let door = tile.is_some_and(|tile| {
                let definition = state.tile_definition(&tile.definition).unwrap();
                definition.door && !tile.door_open
            });
            if door {
                return true;
            }
            if blocked(to) {
                return false;
            }
            // Q-008 corner rule, mirroring can_step exactly.
            if direction.is_diagonal() {
                let (dx, dy) = direction.delta();
                return !blocked(prl_core::Position::new(from.x + dx, from.y))
                    && !blocked(prl_core::Position::new(from.x, from.y + dy));
            }
            true
        };

    let mut previous = BTreeMap::from([(start, None)]);
    let mut queue = VecDeque::from([start]);
    while let Some(cell) = queue.pop_front() {
        if cell == target {
            break;
        }
        for direction in Direction::ALL {
            let Some(next) = cell.offset(direction) else {
                continue;
            };
            if previous.contains_key(&next) || !step_ok(cell, next, direction) {
                continue;
            }
            previous.insert(next, Some((cell, direction)));
            queue.push_back(next);
        }
    }
    // Walk the full path from the player: `previous` maps each cell to the
    // step that reached it, so follow parents back to `start` and take the
    // first step from there. This avoids emitting a move toward a far cell
    // that the first step cannot legally take.
    let mut cell = target;
    let mut first: Option<(prl_core::Position, Direction)> = None;
    while let Some((parent, direction)) = previous[&cell] {
        if parent == start {
            first = Some((cell, direction));
            break;
        }
        cell = parent;
    }
    let Some((cell, direction)) = first else {
        return Command::Wait;
    };
    // Open a closed door on the first step instead of walking into it;
    // otherwise move (bumping an actor attacks it).
    let tile = state.map().tile(cell).unwrap();
    let definition = state.tile_definition(&tile.definition).unwrap();
    if definition.door && !tile.door_open && !blocked_by_actor(cell) {
        return Command::OpenDoor(direction);
    }
    Command::Move(direction)
}

/// Issues one command, records rejections and returns whether it was accepted.
/// Rejections also produce outcomes, so callers must use this result rather
/// than scanning the outcome log to detect acceptance.
fn issue(state: &mut CoreState, report: &mut RunReport, command: Command) -> bool {
    let before = state
        .outcomes()
        .last()
        .map_or(0, |outcome| outcome.sequence);
    let accepted = match state.issue(command) {
        CommandResult::Accepted { .. } => true,
        CommandResult::Rejected { reason, .. } => {
            let counter = report.rejected.entry(format!("{reason:?}")).or_insert(0);
            *counter += 1;
            false
        }
    };
    for outcome in state.outcomes().iter().filter(|o| o.sequence > before) {
        use prl_core::OutcomeKind::*;
        match outcome.kind {
            Attacked { target, damage, .. } if target == state.player_id() => {
                report.damage_taken += u32::from(damage);
            }
            ActorDied { actor, .. } if actor != state.player_id() => {
                report.enemies_killed += 1;
            }
            _ => {}
        }
    }
    accepted
}

fn heal(state: &mut CoreState, report: &mut RunReport) -> bool {
    let player = state.player().unwrap();
    if player.max_hp() - player.hp() < 12 {
        return false;
    }
    let potion = state
        .inventory()
        .unwrap()
        .items()
        .find(|item| {
            item.container == BACKPACK
                && matches!(
                    state.inventory().unwrap().definition(item).unwrap().kind,
                    ItemKind::Healing { .. }
                )
        })
        .map(|item| item.id);
    if let Some(potion) = potion {
        issue(state, report, Command::Quaff(potion));
        report.healing_used += 1;
        return true;
    }
    false
}

/// Picks up supplies and equips the best gear for each slot. Stops at the
/// first rejected transfer (full backpack, overweight or no gear) so callers
/// never retry the same failing command.
fn supply_upkeep(state: &mut CoreState, report: &mut RunReport, equip: bool) {
    while let Some(command) = state.pickup_command() {
        let accepted = issue(state, report, command);
        report.pickups += usize::from(accepted);
        if !accepted {
            return;
        }
    }
    if !equip {
        return;
    }
    for slot in [EquipSlot::MainHand, EquipSlot::Body] {
        // Equip the best candidate only while nothing of this slot is worn,
        // or the worn piece is strictly worse; equal-or-better worn gear is
        // kept so the loop cannot swap the same item back and forth.
        let worn = state
            .inventory()
            .unwrap()
            .items()
            .find(|held| {
                held.container == EQUIPMENT
                    && state
                        .inventory()
                        .unwrap()
                        .definition(held)
                        .is_some_and(|definition| definition.kind == ItemKind::Gear(slot))
            })
            .and_then(|held| state.inventory().unwrap().definition(held));
        let worn_rarity = worn.map(|definition| definition.rarity);
        let Some(item) = state
            .inventory()
            .unwrap()
            .items()
            .filter(|item| {
                item.container == BACKPACK
                    && state.inventory().unwrap().definition(item).unwrap().kind
                        == ItemKind::Gear(slot)
            })
            .max_by_key(|item| {
                (
                    state.inventory().unwrap().definition(item).unwrap().rarity,
                    item.id,
                )
            })
            .filter(|item| {
                let candidate = state.inventory().unwrap().definition(item).unwrap();
                worn_rarity.is_none_or(|held| held < candidate.rarity)
            })
            .map(|item| item.id)
        else {
            continue;
        };
        let accepted = issue(
            state,
            report,
            Command::Transfer(TransferItems {
                item,
                destination: EQUIPMENT,
                cell: None,
            }),
        );
        report.equips += usize::from(accepted);
        if !accepted {
            return;
        }
    }
}

/// Exercises the identify loop once HP is safely above the quaff threshold:
/// spend one carried Identify scroll on the highest-rarity unidentified gear
/// (the planner accepts backpack and equipment targets alike, so equipped
/// reward gear is identified in place without unequipping). Returns whether
/// an attempt was made.
fn try_identify(state: &mut CoreState, report: &mut RunReport) -> bool {
    // No HP guard: the bot only identifies at exits, a safe moment, and an
    // earlier safety threshold silently blocked the whole loop (I-049).
    let inventory = state.inventory().unwrap();
    let Some(scroll) = inventory
        .items()
        .find(|item| {
            item.container == BACKPACK
                && state.inventory().unwrap().definition(item).unwrap().kind == ItemKind::Identify
        })
        .map(|item| item.id)
    else {
        return false;
    };
    // Any unidentified carried item is a valid target: reward gear, and
    // unknown consumables whose anonymous appearance hides the effect.
    let target = inventory
        .items()
        .filter(|item| {
            !item.identified
                && matches!(item.container, BACKPACK | EQUIPMENT)
                && state
                    .inventory()
                    .unwrap()
                    .definition(item)
                    .is_some_and(|definition| !matches!(definition.kind, ItemKind::Identify))
        })
        .max_by_key(|item| {
            (
                state.inventory().unwrap().definition(item).unwrap().rarity,
                item.id,
            )
        })
        .map(|item| item.id);
    let Some(target) = target else {
        return false;
    };
    report.identify_attempts += 1;
    let before = state
        .outcomes()
        .last()
        .map_or(0, |outcome| outcome.sequence);
    let accepted = matches!(
        state.issue(Command::Identify { scroll, target }),
        CommandResult::Accepted { .. }
    );
    if accepted
        && state
            .outcomes()
            .iter()
            .filter(|outcome| outcome.sequence > before)
            .any(|outcome| matches!(outcome.kind, prl_core::OutcomeKind::ItemsChanged))
    {
        report.identifies += 1;
    }
    true
}

/// At an exit, picks up ground reward gear until one Magic piece is carried
/// (or the bag refuses more), spends both carried Identify scrolls, then
/// re-evaluates equipment. A full bag simply leaves the reward gear behind.
fn exit_identify(state: &mut CoreState, report: &mut RunReport, equip: bool) {
    let mut reward_carried = false;
    for _ in 0..8 {
        let Some(command) = state.pickup_command() else {
            break;
        };
        let accepted = issue(state, report, command);
        report.pickups += usize::from(accepted);
        if !accepted {
            break;
        }
        reward_carried = state.inventory().unwrap().items().any(|held| {
            held.container == BACKPACK
                && state
                    .inventory()
                    .unwrap()
                    .definition(held)
                    .is_some_and(|definition| {
                        matches!(definition.kind, ItemKind::Gear(_))
                            && definition.rarity >= prl_content::Rarity::Magic
                    })
        });
        if reward_carried {
            break;
        }
    }
    if reward_carried {
        try_identify(state, report);
        try_identify(state, report);
    }
    // Re-evaluate gear now that reward pieces may be carried.
    supply_upkeep(state, report, equip);
}

/// Prints a small ASCII view of the active floor around the player for debugging.
fn debug_dump(state: &CoreState) {
    let player = state.player().unwrap().position();
    println!(
        "debug: player at {:?}, map {:?} {}x{}",
        player,
        state.map().definition(),
        state.map().width(),
        state.map().height()
    );
    for y in 0..i32::from(state.map().height()) {
        let mut row = String::new();
        for x in 0..i32::from(state.map().width()) {
            let position = prl_core::Position::new(x, y);
            let glyph = if position == player {
                '@'
            } else if state.actors().any(|actor| actor.position() == position) {
                'x'
            } else {
                match state.map().tile(position) {
                    Some(tile) => {
                        let definition = state.tile_definition(&tile.definition).unwrap();
                        if definition.blocks_movement && !(definition.door && tile.door_open) {
                            '#'
                        } else if definition.door {
                            '+'
                        } else {
                            '.'
                        }
                    }
                    None => '?',
                }
            };
            row.push(glyph);
        }
        println!("  {row}");
    }
}

/// Plays one seed with the given policy flags; `identify` additionally
/// exercises the identify loop before descending.
fn play_seed(seed: u64, heal_allowed: bool, equip: bool, identify: bool) -> RunReport {
    let config = config();
    let base = prl_content::ContentPack::placeholder().unwrap();
    let mut state = config.build(&base, seed).unwrap();
    let mut report = RunReport {
        seed,
        ..RunReport::default()
    };
    let mut last_floor = None;
    for _ in 0..3000 {
        if state.is_player_dead() {
            report.died = true;
            break;
        }
        if state.slice_completed() {
            report.completed = true;
            break;
        }
        let floor = state.floor_number().unwrap_or(0);
        if last_floor != Some(floor) {
            report.floors_visited.push(floor);
            last_floor = Some(floor);
        }
        let player = state.player().unwrap();
        let position = player.position();
        let exit = state.floor_plan().unwrap().exit;
        // Hunt every hostile on the floor (the map is fully known to the bot),
        // nearest first; bumping into one attacks it.
        let hostile_target = state
            .actors()
            .filter(|actor| actor.is_hostile())
            .min_by_key(|actor| (position.chebyshev_distance(actor.position()), actor.id()))
            .map(prl_core::Actor::position);
        if position == exit && !state.actors().any(prl_core::Actor::is_hostile) {
            if identify {
                exit_identify(&mut state, &mut report, equip);
            }
            issue(
                &mut state,
                &mut report,
                Command::Stairs(StairDirection::Down),
            );
            continue;
        }
        let wounded = player.max_hp() - player.hp() >= 12;
        if wounded && heal_allowed {
            heal(&mut state, &mut report);
        }
        if state.pickup_command().is_some() {
            supply_upkeep(&mut state, &mut report, equip);
        }
        let target = hostile_target.unwrap_or(exit);
        let command = step_command(&state, target);
        if matches!(command, Command::OpenDoor(_)) {
            report.door_opens += 1;
        }
        if std::env::var("PRL_PROBE_DEBUG").is_ok() && report.actions < 30 {
            debug_dump(&state);
            println!("  command: {command:?} target: {target:?} at {position:?}");
        }
        let before = state
            .outcomes()
            .last()
            .map_or(0, |outcome| outcome.sequence);
        issue(&mut state, &mut report, command);
        if std::env::var("PRL_PROBE_DEBUG").is_ok() && report.rejected.values().sum::<usize>() == 1
        {
            for outcome in state.outcomes().iter().filter(|o| o.sequence > before) {
                println!("  outcome after {command:?}: {:?}", outcome.kind);
            }
        }
    }
    report.messages_seen = state.messages().len();
    if let Some(player) = state.player() {
        report.final_hp = player.hp();
        report.final_max_hp = player.max_hp();
    }
    report.actions = state.clock().player_actions();
    report
}

/// Parsed command-line options for one probe invocation.
struct Options {
    policy: Policy,
    heal: bool,
    equip: bool,
    identify: bool,
    summary: bool,
    seeds: Vec<u64>,
}

fn parse_options(args: &[String]) -> Options {
    let mut policy = Policy::Cautious;
    let mut equip = true;
    let mut heal_enabled = true;
    let mut identify = false;
    let mut summary = false;
    let mut seeds = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--summary" => summary = true,
            "--no-equip" => equip = false,
            "--no-heal" => heal_enabled = false,
            "--identify" => identify = true,
            other => match other.strip_prefix("--policy=") {
                Some("cautious") => policy = Policy::Cautious,
                Some("bold") => {
                    policy = Policy::Bold;
                    heal_enabled = false;
                    equip = false;
                }
                Some(_) | None => seeds.push(other),
            },
        }
    }
    let seeds: Vec<u64> = if seeds.is_empty() {
        (1..=10).collect()
    } else {
        seeds.iter().filter_map(|arg| arg.parse().ok()).collect()
    };
    Options {
        policy,
        heal: heal_enabled,
        equip,
        identify,
        summary,
        seeds,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Options {
        policy,
        heal: heal_enabled,
        equip,
        identify,
        summary,
        seeds,
    } = parse_options(&args);
    println!(
        "policy: {} | seeds: {} | identify: {} | equip: {} | heal: {}",
        policy.name(),
        seeds.len(),
        identify,
        equip,
        heal_enabled
    );
    println!(
        "seed | result | actions | hp | kills | dmg taken | heals | pickups | equips | ids/att | doors | floors"
    );
    let mut totals = Summary {
        min_final_hp: u16::MAX,
        min_actions: u64::MAX,
        ..Summary::default()
    };
    for seed in &seeds {
        let report = play_seed(*seed, heal_enabled, equip, identify);
        let result = if report.completed {
            "COMPLETED"
        } else if report.died {
            "DIED"
        } else {
            "STALLED"
        };
        println!(
            "{:>4} | {:<9} | {:>7} | {:>3} | {:>5} | {:>9} | {:>5} | {:>7} | {:>6} | {:>3}/{:<3} | {:>5} | {:?}",
            report.seed,
            result,
            report.actions,
            format!("{}/{}", report.final_hp, report.final_max_hp),
            report.enemies_killed,
            report.damage_taken,
            report.healing_used,
            report.pickups,
            report.equips,
            report.identifies,
            report.identify_attempts,
            report.door_opens,
            report.floors_visited
        );
        if !report.rejected.is_empty() {
            println!("     rejections: {:?}", report.rejected);
        }
        totals.runs += 1;
        match result {
            "COMPLETED" => totals.completed += 1,
            "DIED" => totals.died += 1,
            _ => totals.stalled += 1,
        }
        totals.identifies += report.identifies;
        totals.identify_attempts += report.identify_attempts;
        totals.min_final_hp = totals.min_final_hp.min(report.final_hp);
        totals.max_final_hp = totals.max_final_hp.max(report.final_hp);
        totals.total_damage += u64::from(report.damage_taken);
        totals.min_actions = totals.min_actions.min(report.actions);
        totals.max_actions = totals.max_actions.max(report.actions);
    }
    if summary {
        let runs = totals.runs.max(1);
        println!(
            "SUMMARY policy={} runs={} completed={} died={} stalled={} min_final_hp={} max_final_hp={} mean_damage={}.{} actions={}..{} ids={}/{} attempts={}",
            policy.name(),
            totals.runs,
            totals.completed,
            totals.died,
            totals.stalled,
            totals.min_final_hp,
            totals.max_final_hp,
            totals.total_damage / runs as u64,
            (totals.total_damage * 10 / runs as u64) % 10,
            totals.min_actions,
            totals.max_actions,
            totals.identifies,
            totals.identify_attempts,
            totals.identify_attempts,
        );
    }
}
