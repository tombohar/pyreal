//! The dungeon hunt's part of the travel, ported from the parts of RynthAi's
//! `RynthAiPlugin.DunHunt.cs` that read the dungeon map (`HuntWorldClosed`, the walking distances
//! `TickDunHunt` asks for, `LayDunHuntWalk`) and the explore's `ScanShutDoorsInto`,
//! `ScanBlockersInto` and `CloseStuckOpening` the hunt shares. The hunt itself ([`super::hunt`])
//! lives with the controller, which sends what it saw; this answers in one go: where each shut door
//! and each thing in a doorway stands on the map, the opening the walk was stuck in, the walking
//! distance (and first hop) to every cell the character can walk to, and the walk to a goal when
//! one is asked for. Places are metres in the landblock's own space.
//!
//! The walking distances are taken over the floor map where it has the character's floor
//! ([`super::floor_patrol`]): the cells reached on the floor, joined where their floors join, so
//! stairs and ramps count without RynthAi's `StairFinder`; over the cells' portals otherwise.
//! Either way the shut doors' openings, the openings of things in doorways, the openings the walk
//! got stuck in and the openings the portals close are taken out first, lava and acid cells are
//! kept out of, and the spots it got stuck at, the server's smaller harmful spots and the portals
//! are walked round like a portal's circle. A walk is laid by the route maker
//! ([`super::route_maker::try_build_route`], the floor's way first) to the goal's spot.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::explore::{door_openings, doorway_at};
use super::explore_run::BLOCKER_IN_DOORWAY_METERS;
use super::explore_travel::{BlockerCandidate, BlockerDoorway, DoorCandidate};
use super::floor_patrol::floor_graph;
use super::graph::Graph;
use super::map::DungeonMap;
use super::pathfinder::{cell_at, LaidRoute};
use super::patrol::{try_get_dun_world, DunBuildRefusal, DunRouteWorld, PatrolAsk, PatrolOutcome};
use super::portals::{portal_closed_openings, without_openings};
use super::route_maker::{
    try_build_route, walk_distances_from, DunTarget, RouteAnswer, RouteExtras, RouteWorld,
};
use super::stuck::try_find_stuck_opening;
use super::RouteShape;

/// What the dungeon hunt asks of the travel, carried in a [`super::RouteAsk::Hunt`]. The openings
/// the walk got stuck in, the spots it got stuck at and the stuck itself are the
/// [`PatrolAsk`]'s own.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HuntAsk {
    /// The dungeon's cells with their visible-cell lists are wanted back: the hunt sees with them
    /// between answers. Asked once a landblock.
    pub want_graph: bool,
    /// The openings of the shut doors and of the things in doorways known, closed for the walk.
    pub closed: BTreeSet<u64>,
    /// Doors seen shut since, to be placed in their openings (`ScanShutDoorsInto`).
    pub door_candidates: Vec<DoorCandidate>,
    /// Things seen that may stand in a doorway (`ScanBlockersInto`).
    pub blocker_candidates: Vec<BlockerCandidate>,
    /// The walk to this spot is laid too (`LayDunHuntWalk`).
    pub lay: Option<(f64, f64, f64)>,
}

/// A walk laid to a goal (`LayDunHuntWalk`): walked once from the point after the character's own
/// spot.
#[derive(Debug, Clone, PartialEq)]
pub struct HuntWalk {
    pub route: LaidRoute,
    /// The cell each point stands in.
    pub cells: Vec<u32>,
    /// How far it goes, metres.
    pub metres: f64,
}

/// What the travel answers the dungeon hunt with, in a [`RouteAnswer::Hunt`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HuntAnswer {
    /// The dungeon's cells, when the ask wanted them.
    pub graph: Option<Graph>,
    /// The character's cell on the map (`DunRouteWorld.StartCell`): its own when the map has it,
    /// else the nearest.
    pub start_cell: u32,
    /// The walking distance from the character to every cell it can walk to, metres
    /// (`WalkDistances`), and the cell next to the start each walk starts through.
    pub walk: BTreeMap<u32, f64>,
    pub first_hop: BTreeMap<u32, u32>,
    /// The distances were taken over the floor map; else over the cells.
    pub on_floor: bool,
    /// Each candidate door's openings by id, empty for a door in none.
    pub doors_placed: Vec<(u32, BTreeSet<u64>)>,
    /// Each candidate thing's doorway by id, `None` for a thing in none.
    pub blockers_placed: Vec<(u32, Option<BlockerDoorway>)>,
    /// The walk to the ask's spot, or why there is none.
    pub lay: Option<Result<HuntWalk, String>>,
}

/// The hunt's ask answered. The doors and things seen are placed on the map and their openings
/// closed, then a walk stuck for good closes what it was stuck at (in the outcome's `stuck`), then
/// the walking distances are taken and the walk asked for laid.
#[must_use]
pub fn hunt_outcome(
    ask: &PatrolAsk,
    h: &HuntAsk,
    map: Option<&DungeonMap>,
    surface_hazards: Option<&BTreeSet<u32>>,
) -> PatrolOutcome {
    let mut log = Vec::new();
    let w = match try_get_dun_world(
        ask,
        map,
        surface_hazards,
        "/ra dunhunt",
        "Dungeon hunt",
        &mut log,
    ) {
        Ok(w) => w,
        Err(e) => {
            let mut o = PatrolOutcome::refused(e.0, &e.1);
            o.log = log;
            return o;
        }
    };
    let Some(m) = map else {
        return PatrolOutcome::refused(DunBuildRefusal::Other, "Dungeon hunt: no dungeon map.");
    };
    let mut answer = HuntAnswer {
        start_cell: w.start_cell,
        graph: h.want_graph.then(|| m.graph.clone()),
        ..HuntAnswer::default()
    };

    // The doors shut to the character and the things in doorways, placed on the map.
    let mut closed: BTreeSet<u64> = h.closed.clone();
    closed.extend(ask.stuck_edges.iter().copied());
    for c in &h.door_candidates {
        let s = &c.sighting;
        let edges: BTreeSet<u64> =
            door_openings(&m.graph, Some(&m.geometry), s.cell, s.x, s.y, s.z)
                .into_iter()
                .collect();
        closed.extend(edges.iter().copied());
        answer.doors_placed.push((s.id, edges));
    }
    for b in &h.blocker_candidates {
        let (edges, dw) = doorway_at(
            &m.graph,
            &m.geometry,
            b.x,
            b.y,
            b.z,
            BLOCKER_IN_DOORWAY_METERS,
        );
        let placed = dw.filter(|_| !edges.is_empty()).map(|d| BlockerDoorway {
            edges: edges.iter().copied().collect(),
            cell_a: d.cell_a,
            cell_b: d.cell_b,
        });
        if let Some(p) = &placed {
            closed.extend(p.edges.iter().copied());
        }
        answer.blockers_placed.push((b.id, placed));
    }

    // Stuck for good where the map says the way is open: that opening (or the spot) is closed.
    let mut stuck_spots = ask.stuck_spots.clone();
    let mut stuck = None;
    if let Some(s) = &ask.stuck {
        let found = try_find_stuck_opening(
            &s.route,
            map,
            &closed,
            s.count,
            s.active_idx,
            s.cell,
            s.at,
            "Dungeon hunt",
            &s.things,
            &s.note,
            &mut log,
        );
        if let Some(f) = &found {
            match &f.spot {
                Some(spot) => stuck_spots.push(spot.clone()),
                None => closed.extend(f.keys.iter().copied()),
            }
        }
        stuck = found;
    }

    // The hunt's world (`HuntWorldClosed`): the openings the portals close, with the rest, out of
    // the graph; the spots it got stuck at and the harmful spots walked round like portals.
    let hazards = w.hazards.as_ref();
    let at = (w.x, w.y, w.z);
    // ORDER-OK: lookup only.
    let mut shut: HashSet<u64> = closed.iter().copied().collect();
    if !w.portals.is_empty() {
        shut.extend(portal_closed_openings(
            w.graph,
            w.geo,
            hazards,
            &w.portals,
            w.start_cell,
            Some(at),
            None,
        ));
    }
    let graph: Cow<'_, Graph> = if shut.is_empty() {
        Cow::Borrowed(w.graph)
    } else {
        Cow::Owned(without_openings(w.graph, &shut, w.start_cell).into_owned())
    };
    let mut portals = w.portals.clone();
    portals.extend(stuck_spots);
    portals.extend(ask.hazard_spots.iter().cloned());

    // The walking distances, over the floor map when it has the character's floor.
    let floor = w
        .geo
        .and_then(|g| floor_graph(&graph, w.start_cell, hazards, g, w.wall, &portals, Some(at)));
    let mut hops = BTreeMap::new();
    match floor.filter(|(f, _)| f.len() >= 2) {
        Some((f, from)) => {
            answer.walk = walk_distances_from(&f, from, hazards, Some(&mut hops));
            answer.on_floor = true;
        }
        None => {
            answer.walk = walk_distances_from(&graph, w.start_cell, hazards, Some(&mut hops));
        }
    }
    answer.first_hop = hops;

    if let Some(goal) = h.lay {
        answer.lay = Some(lay_walk(&w, &graph, portals, goal));
    }
    PatrolOutcome {
        result: Err((DunBuildRefusal::Other, String::new())),
        log,
        cells: Vec::new(),
        stuck,
        explore: None,
        route: Some(Box::new(RouteAnswer::Hunt(Box::new(answer)))),
    }
}

/// The walk from the character to `goal` over `graph` (`LayDunHuntWalk` on foot): the route
/// maker's walk to a spot, the character's own spot left out.
fn lay_walk(
    w: &DunRouteWorld<'_>,
    graph: &Graph,
    portals: Vec<super::PatrolPortal>,
    goal: (f64, f64, f64),
) -> Result<HuntWalk, String> {
    let rw = RouteWorld {
        w: DunRouteWorld {
            landblock: w.landblock,
            player_cell: w.player_cell,
            start_cell: w.start_cell,
            x: w.x,
            y: w.y,
            z: w.z,
            graph,
            geo: w.geo,
            hazards: w.hazards.clone(),
            all_hazards: w.all_hazards.clone(),
            portals,
            wall: w.wall,
        },
        extras: RouteExtras::default(),
    };
    let b = try_build_route(&rw, &DunTarget::Position(goal.0, goal.1, goal.2))?;
    let mut points = b.points;
    if points.is_empty() {
        return Err("no walk laid".to_owned());
    }
    // The character's own spot is the route's first point: walked from the next one.
    if points.len() > 1 {
        points.remove(0);
    }
    let cells = points.iter().map(|p| cell_at(graph, w.geo, p)).collect();
    Ok(HuntWalk {
        route: LaidRoute {
            shape: RouteShape::Once,
            points,
        },
        cells,
        metres: b.meters,
    })
}
