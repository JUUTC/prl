//! Headless play harness: drives the shipped crypt playtest with a simple bot
//! policy and reports engagement signals (actions, HP economy, deaths, loot).
//!
//! This is a diagnostic tool, not gameplay: it never changes rules or content.
//! Run with `cargo run -p prl_gen --example play_probe -- [seeds]`.
// Diagnostic example: the harness intentionally prints its report and uses
// direct unwraps on validated content/fixtures, as the test suites do.
#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::enum_glob_use
)]

use std::collections::{BTreeMap, VecDeque};

use prl_content::{EquipSlot, ItemKind};
use prl_core::{
    BACKPACK, Command, CommandResult, CoreState, Direction, EQUIPMENT, StairDirection,
    TransferItems,
};
use prl_gen::CryptPlaytest;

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
    door_opens: usize,
    rejected: BTreeMap<String, usize>,
    messages_seen: usize,
    final_hp: u16,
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

fn issue(state: &mut CoreState, report: &mut RunReport, command: Command) {
    let before = state
        .outcomes()
        .last()
        .map_or(0, |outcome| outcome.sequence);
    match state.issue(command) {
        CommandResult::Accepted { .. } => {}
        CommandResult::Rejected { reason, .. } => {
            let counter = report.rejected.entry(format!("{reason:?}")).or_insert(0);
            *counter += 1;
        }
    }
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

fn supply_upkeep(state: &mut CoreState, report: &mut RunReport) {
    while let Some(command) = state.pickup_command() {
        issue(state, report, command);
        report.pickups += 1;
    }
    for slot in [EquipSlot::MainHand, EquipSlot::Body] {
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
            .map(|item| item.id)
        else {
            continue;
        };
        let equipped = state
            .inventory()
            .unwrap()
            .items()
            .any(|held| held.container == EQUIPMENT);
        if equipped {
            continue;
        }
        issue(
            state,
            report,
            Command::Transfer(TransferItems {
                item,
                destination: EQUIPMENT,
                cell: None,
            }),
        );
        report.equips += 1;
    }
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

/// Plays one seed with a cautious bot: pick up supplies, heal below half,
/// hunt the nearest visible hostile, otherwise head for the exit.
fn play_seed(seed: u64) -> RunReport {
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
            issue(
                &mut state,
                &mut report,
                Command::Stairs(StairDirection::Down),
            );
            continue;
        }
        let wounded = player.max_hp() - player.hp() >= 12;
        if wounded {
            heal(&mut state, &mut report);
        }
        if state.pickup_command().is_some() {
            supply_upkeep(&mut state, &mut report);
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
    }
    report.actions = state.clock().player_actions();
    report
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seeds: Vec<u64> = if args.is_empty() {
        (1..=10).collect()
    } else {
        args.iter().filter_map(|arg| arg.parse().ok()).collect()
    };
    println!(
        "seed | result | actions | hp | kills | dmg taken | heals | pickups | equips | ids | doors | floors"
    );
    for seed in seeds {
        let report = play_seed(seed);
        let result = if report.completed {
            "COMPLETED"
        } else if report.died {
            "DIED"
        } else {
            "STALLED"
        };
        println!(
            "{:>4} | {:<9} | {:>7} | {:>3} | {:>5} | {:>9} | {:>5} | {:>7} | {:>6} | {:>3} | {:>5} | {:?}",
            report.seed,
            result,
            report.actions,
            report.final_hp,
            report.enemies_killed,
            report.damage_taken,
            report.healing_used,
            report.pickups,
            report.equips,
            report.identifies,
            report.door_opens,
            report.floors_visited
        );
        if !report.rejected.is_empty() {
            println!("     rejections: {:?}", report.rejected);
        }
    }
}
