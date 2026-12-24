// The matter engine. Six loose layers lie on rock. The lowest three are grains and pastes in any mix, grains below;
// then melt, water and snow. What each layer is follows from its numbers: see "what the layers are" below.
//
//   Properties  fixed numbers for each material (Material) or for the world (Params)
//   State       what each column holds and remembers (Cell and held)
//   Behaviour   worked out from both, never stored: strength(), wet_grip(), frozen()
//   Transfers   whole units that leave one place and arrive in another, weighing the same
//
// Fast passes move matter in tiles that are awake: drive, friction, afford, settle, commit.
// Slow passes visit every tile once in 64 steps, asleep or not: warm (heat, drying,
// minerals, healing) and seep (groundwater). Then doze asks the motion law whether sleeping ground would still lie still.
//
// Lava heat is counted above its melting point, so it stays a small number however deep the lava.
// Depths are whole micrometres, and rock is measured from its tile's floor, so land can be any height.
// Heat is whole units of 100 J/m2.

const N = 6u;
const STEPS = array<vec2<i32>, 4>(vec2<i32>(1, 0), vec2<i32>(0, 1), vec2<i32>(-1, 0), vec2<i32>(0, -1));
const LAVA = 3u; const WATER = 4u; const SNOW = 5u;
// Heat and cargo. The first seven travel. Lava heat, water heat, silt and dissolved rock go
// with their layer. Soak (water in the gaps between grains), brine (rock dissolved in it) and
// cement (rock that came out of it) go with rubble and sand.
const HOT = 0u; const WARM = 1u; const SILT = 2u; const SALT = 3u; const SOAK = 4u; const BRINE = 5u; const CEMENT = 6u; const THAW = 7u;
// How well the lowest three layers and snow are bonded, one byte each.
const BOND = 8u;

struct Material { rho: f32, mu: f32, yield_pa: f32, eta: f32, manning: f32, seep: f32, lift_pa: f32, fall: f32, bond_pa: f32, snap: f32, heal: f32, cement_pa: f32, stiffen: f32, glow: f32,
    // pores: share of loose ground that is gaps, and `solid` the rest; `pore` the same as a fraction in whole numbers.
    // lot: rock breaks, and grains turn to rock, by so many units of rock and of this at a time. heat: J/kg K; solid_c, at_c: C.
    // lock: share of ice at which slush stops flowing, `melt` the rest; slick: friction of ice.
    pores: f32, solid: f32, pore: vec2<i32>, lot: vec2<i32>, spare: vec2<i32>, heat: f32, solid_c: f32, at_c: f32, lock: f32, melt: f32, slick: f32 }
struct Params {
    size: vec2<u32>, dx: f32, dt: f32,
    g: f32, air_c: f32, sun_w: f32, erode: f32,
    rock_pa: vec4<f32>,             // strength of each kind of rock, Pa
    mats: array<Material, 6>,
    // Quiet steps before a tile sleeps; then the speeds that count as quiet, um/s, for water and for the rest.
    rest: vec4<u32>,
    wet: vec4<f32>,                 // x: how strongly damp sand sticks, Pa; y: rock that water can dissolve, kg per kg;
                                    // z: share of sunlight that dries; w: how fast cement dissolves, 1/s
    dissolve: vec4<f32>,            // how fast each kind of rock dissolves, m/s
}
/// `kind` holds the kind of rock in its lowest two bits. Above them is the weight of whatever stands on the column.
struct Cell { rock: i32, h: array<i32, 6>, kind: u32 }
/// A solid thing, such as a foot, a crate or a pick: a box that keeps its shape. `z` is the height of its underside above
/// the floor of the tile under its middle. `push` is the force from whoever moves it, N.
struct Thing { at: vec2<f32>, z: i32, mass: f32, speed: vec3<f32>, grip: f32, half: vec2<f32>, bears: f32, spot: u32, push: vec3<f32>, give: f32, stiff: f32, tall: f32, stride: vec2<f32> }
struct Faces { x: array<f32, 6>, y: array<f32, 6> }
struct Moves { x: array<i32, 6>, y: array<i32, 6> }
struct Freight { x: array<i32, 7>, y: array<i32, 7> }   // what those moves carry; only meaningful where something moved
struct Share { part: array<f32, 6>, crack: i32, spare: u32 }  // spare: a bit for each layer keeping over half
/// ground: height of the tile's floor, m. The rest are notes of which layers and goods there are, a bit for each, so that
/// nothing is spent on what is not there: `holds` as the step began, `gets` since then, `near` with the tiles around it,
/// `keeps` that and what was near when it last ran. `slot` is its place among the running tiles, and `has` a bit for each page it owns.
struct Tile { calm: atomic<u32>, stamp: u32, ground: i32, holds: u32, gets: atomic<u32>, near: atomic<u32>, keeps: atomic<u32>, slot: u32, has: atomic<u32>, spare: u32 }
/// paused: 1 if there was no room for this step, so nothing may move until there is. again: this step was tried before.
/// lacks: an edit list that must go in whole found no room for some of it.
struct Awake { clock: u32, count: atomic<u32>, paused: u32, again: u32, things: u32, lacks: atomic<u32>, spare2: u32, spare3: u32, list: array<u32> }
/// One kind of page. Free pages wait in a ring: taken at `head`, handed back at `tail`, and none past `limit` may be taken
/// before the next pass. risk: pages that running tiles could still ask for in this step. extra: the same for the rest.
struct Pool { head: atomic<u32>, tail: atomic<u32>, limit: u32, cap: u32, first: u32, risk: atomic<u32>, extra: u32, spare: u32 }
struct Pools { kinds: array<Pool, 4>, free: array<u32> }
struct Edit { cell: u32, rock: i32, h: array<i32, 6>, hot_c: f32, kind: i32, soak: i32, bond: i32, warm: i32, cement: i32, salt: i32 }

@group(0) @binding(0) var<uniform> p: Params;
@group(0) @binding(1) var<storage, read_write> stock: array<i32>;
@group(0) @binding(2) var<storage, read_write> held: array<i32>;
@group(0) @binding(3) var<storage, read_write> vel: array<f32>;
@group(0) @binding(4) var<storage, read_write> star: array<f32>;
@group(0) @binding(5) var<storage, read_write> moved: array<i32>;
@group(0) @binding(6) var<storage, read_write> share: array<Share>;
@group(0) @binding(7) var<storage, read_write> tiles: array<Tile>;
@group(0) @binding(8) var<storage, read_write> awake: Awake;
@group(0) @binding(9) var<storage, read_write> ledger: array<atomic<u32>, 84>;
@group(0) @binding(10) var<storage, read> edits: array<Edit>;
@group(0) @binding(11) var<storage, read_write> stance: array<vec2<i32>>;
@group(0) @binding(12) var<storage, read_write> freight: array<i32>;
@group(0) @binding(13) var<storage, read_write> things: array<Thing>;
@group(0) @binding(14) var<storage, read_write> pages: array<u32>;
@group(0) @binding(15) var<storage, read_write> pools: Pools;
@group(1) @binding(0) var<storage, read_write> aimed: array<u32, 3>;

const UNIT = 1e-6;
const FILM = 50;
const COURANT = 0.5;
const ICE = 3.34;                   // heat to melt one unit of ice, in 100 J/m2
const SIDE = 16u;                   // tile side, cells
const SLOW = 64u;                   // heat runs on 1 tile in this many, with a longer step
// Ledger slots, each a 64-bit total: added and taken for the six layers and rock, then these.
const TAKEN = 7u; const STEAM = 14u; const HEAT_IN = 15u; const HEAT_OUT = 16u; const MELTED = 17u; const FROZEN = 18u; const CRACKED = 19u; const STRAINED = 20u; const REFUSED = 21u;
// Then two for each limit of the method: how often it acted, and how much it held back. `Limit` in lib.rs says of what.
const TOO_FAST = 22u; const SEEP_RATE = 24u; const SEEP_SHARE = 26u; const SAGS = 28u; const SOFT_PUSH = 30u; const STEEP = 32u; const ROUNDS = 34u; const SHED = 36u; const SILTED = 38u;
// Weight that rounding took out of the ground and put into it, in kg/m3 x um.
const DUST_OUT = 40u; const DUST_IN = 41u;
const TOO_HIGH = 1600000000;        // 1600 m: with 500 m between floors, still inside a 32-bit number
const TOO_HOT = 1900000000;

fn at(c: vec2<i32>) -> u32 { return u32(c.y) * p.size.x + u32(c.x); }
fn inside(c: vec2<i32>) -> bool { return all(c >= vec2(0)) && all(c < vec2<i32>(p.size)); }
fn across() -> u32 { return p.size.x / SIDE; }
fn tile_of(c: vec2<i32>) -> u32 { return (u32(c.y) / SIDE) * across() + u32(c.x) / SIDE; }
/// What to add to a height in column `o` to compare it with heights in column `c`.
fn lift(o: vec2<i32>, c: vec2<i32>) -> i32 {
    if all(((o ^ c) & vec2(~15)) == vec2(0)) { return 0; }
    return (tiles[tile_of(o)].ground - tiles[tile_of(c)].ground) * 1000000;
}
fn near(o: vec2<i32>, c: vec2<i32>) -> Cell { var t = stock_at(o); t.rock += lift(o, c); return t; }
fn wake(c: vec2<i32>) { atomicStore(&tiles[tile_of(c)].calm, 0u); }
fn book(slot: u32, amount: u32) {
    if amount == 0u { return; }
    let old = atomicAdd(&ledger[2u * slot], amount);
    if old + amount < old { atomicAdd(&ledger[2u * slot + 1u], 1u); }
}
/// Notes that a limit of the method acted. It never changes a result.
fn limited(slot: u32, amount: f32) { book(slot, 1u); book(slot + 1u, u32(clamp(amount, 0.0, 4e9))); }
/// Books heat that leaves, or arrives if it is negative.
fn leave(heat: i32) { if heat > 0 { book(HEAT_OUT, u32(heat)); } else { book(HEAT_IN, u32(-heat)); } }
/// Rounds up or down so that small rates are not lost. Each `seed` has its own starting point, and every step moves
/// on by the golden ratio, which spreads the ups and downs evenly in time. Independent random rounding is as fair on
/// average, but its errors pile up like a random walk.
fn whole(x: f32, seed: u32) -> i32 {
    var v = seed * 747796405u + 2891336453u;
    v = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u;
    v = ((v >> 22u) ^ v) + awake.clock * 2654435769u;
    return i32(floor(x + f32(v >> 8u) / 16777216.0));
}

/// Depth of one kind of matter turned into as much weight of another. What is left over is less than a unit. It is rounded
/// up or down so that nothing is gained or lost on average, and what rounding did is booked to the last bit.
fn turn(depth: i32, was: f32, now: f32, seed: u32) -> i32 {
    let a = u32(was); let b = u32(now); let n = u32(max(depth, 0)); let r = (n % b) * a; let rest = r % b; let out = i32((n / b) * a + r / b);
    if rest == 0u { return out; }
    if whole(f32(rest) / f32(b), seed) > 0 { book(DUST_IN, b - rest); return out + 1; }
    book(DUST_OUT, rest); return out;
}

/// What `part` of a pool carries with it. Tiny flows round up or down in turn, so cargo keeps pace with
/// its carrier, but only where the giver keeps enough that rounding can never overdraw it.
fn cargo(pool: i32, part: f32, spare: bool, seed: u32) -> i32 {
    let x = f32(abs(pool)) * abs(part) * 0.999999;
    var n = i32(x);
    if spare && abs(pool) >= 20 { n = whole(x, seed); }
    return select(-n, n, (part > 0.0) == (pool > 0));
}

// ---- storage ----
// Every number of a column lies on a page with the same number of the 255 others in its tile. A tile owns pages only for
// what is there, and a pass looks only at what its notes name. So matter that is not there costs neither time nor room, and
// nothing outside this part knows how things are stored. Which page a tile gets may differ from run to run; no law may ask.
//
// pages: 32 to a tile. 0 to 14 are the notes' own bits: a layer (depth and two speeds) or a good. 16 to 28 are the same
// again for tiles that run: a layer's working numbers, and what travels with it. Page 0 is empty, for all that is not there.

const GOODS = 6u;                   // notes: bits 0 to 5 are the layers, and from here on what they carry, HOT to BOND
const RUNS = 16u;
var<private> sees: u32 = 0x7fffu;
var<private> keeps: u32 = 0x7fffu;
/// Look only at what is in or beside this tile.
fn look(c: vec2<i32>) { let t = tile_of(c); sees = atomicLoad(&tiles[t].near); keeps = atomicLoad(&tiles[t].keeps); }
fn on(notes: u32, k: u32) -> bool { return (notes >> k & 1u) != 0u; }
fn bit(amount: i32, k: u32) -> u32 { return select(0u, 1u << k, amount != 0); }
fn spot(c: vec2<i32>) -> u32 { return (u32(c.y) % SIDE) * SIDE + u32(c.x) % SIDE; }

fn pool_of(j: u32) -> u32 { return select(select(select(3u, 2u, j < RUNS + GOODS), 1u, j < RUNS), 0u, j < GOODS); }
/// Gives tile t its page j, if it has none and there is one left.
fn take(t: u32, j: u32) {
    let b = 1u << j;
    if (atomicLoad(&tiles[t].has) & b) != 0u || (atomicOr(&tiles[t].has, b) & b) != 0u { return; }
    let k = pool_of(j); let n = atomicAdd(&pools.kinds[k].head, 1u);
    if n >= pools.kinds[k].limit { atomicAnd(&tiles[t].has, ~b); return; }
    pages[t * 32u + j] = pools.free[pools.kinds[k].first + n % pools.kinds[k].cap];
}
/// Hands a page back. It must hold only zeros, except for working numbers that are written before they are read.
fn give(t: u32, j: u32) {
    let k = pool_of(j); let id = pages[t * 32u + j];
    if k == 2u { for (var i = 0u; i < 512u; i++) { moved[id * 512u + i] = 0; } }
    pools.free[pools.kinds[k].first + atomicAdd(&pools.kinds[k].tail, 1u) % pools.kinds[k].cap] = id;
    pages[t * 32u + j] = 0u; atomicAnd(&tiles[t].has, ~(1u << j));
}
// What a tile's threads found that it has no page for. One of them fetches the pages for all: own tile, right, lower.
var<workgroup> asked: array<atomic<u32>, 3>;
fn ask(n: u32, c: vec2<i32>, notes: u32) { let more = notes & ~atomicLoad(&tiles[tile_of(c)].has); if more != 0u { atomicOr(&asked[n], more); } }
fn fetch(n: u32, t: u32) { let more = atomicLoad(&asked[n]); if more == 0u { return; } for (var j = 0u; j < 15u; j++) { if on(more, j) { take(t, j); } } }

fn rock_of(c: vec2<i32>) -> u32 { return tile_of(c) * 512u + spot(c); }
fn kind_of(c: vec2<i32>) -> u32 { return rock_of(c) + 256u; }
/// Where layer k of a column lies in `stock`, after rock and kind of all columns; 0 if its tile has none.
fn layer_of(c: vec2<i32>, k: u32) -> u32 { let id = pages[tile_of(c) * 32u + k]; return select(0u, 2u * p.size.x * p.size.y + id * 256u + spot(c), id != 0u); }
fn layer_at(c: vec2<i32>, k: u32) -> i32 { let i = layer_of(c, k); return select(0, stock[i], i != 0u); }
fn stock_at(c: vec2<i32>) -> Cell {
    let t = tile_of(c) * 32u; let l = spot(c); let i = rock_of(c); let first = 2u * p.size.x * p.size.y + l; var s = Cell(); s.rock = stock[i]; s.kind = bitcast<u32>(stock[i + 256u]);
    for (var k = 0u; k < N; k++) { if on(sees, k) { s.h[k] = stock[first + pages[t + k] * 256u]; } }
    return s;
}
fn held_at(c: vec2<i32>) -> array<i32, 9> {
    let t = tile_of(c) * 32u + GOODS; let l = spot(c); var q: array<i32, 9>;
    for (var j = 0u; j < 9u; j++) { if on(sees, GOODS + j) { q[j] = held[pages[t + j] * 256u + l]; } }
    return q;
}
fn notes_of(s: Cell, q: array<i32, 9>) -> u32 {
    // Written out, since the graphics driver crashed on the loop.
    return bit(s.h[0], 0u) | bit(s.h[1], 1u) | bit(s.h[2], 2u) | bit(s.h[3], 3u) | bit(s.h[4], 4u) | bit(s.h[5], 5u) | bit(q[0], 6u) | bit(q[1], 7u)
        | bit(q[2], 8u) | bit(q[3], 9u) | bit(q[4], 10u) | bit(q[5], 11u) | bit(q[6], 12u) | bit(q[7], 13u) | bit(q[8], 14u);
}
/// Puts a column back, and notes what is in it. Its tile must own a page for all of that by now.
fn put(c: vec2<i32>, s: Cell, q: array<i32, 9>) {
    let notes = notes_of(s, q); let to = keeps | notes; let t = tile_of(c); let l = spot(c); let i = rock_of(c); let first = 2u * p.size.x * p.size.y + l;
    stock[i] = s.rock; stock[i + 256u] = bitcast<i32>(s.kind);
    for (var k = 0u; k < N; k++) { if on(to, k) { let id = pages[t * 32u + k]; if id != 0u { stock[first + id * 256u] = s.h[k]; } } }
    for (var j = 0u; j < 9u; j++) { if on(to, GOODS + j) { let id = pages[t * 32u + GOODS + j]; if id != 0u { held[id * 256u + l] = q[j]; } } }
    if (notes & ~atomicLoad(&tiles[t].gets)) != 0u { atomicOr(&tiles[t].gets, notes); }
}
/// Notes a layer that a pass before the running ones has just made, for this step too.
fn appears(c: vec2<i32>, k: u32) {
    atomicOr(&tiles[tile_of(c)].gets, 1u << k);
    for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) { let o = c + i32(SIDE) * vec2(i, j); if inside(o) { atomicOr(&tiles[tile_of(o)].near, 1u << k); atomicOr(&tiles[tile_of(o)].keeps, 1u << k); } } }
}
fn vel_at(c: vec2<i32>) -> Faces {
    var f = Faces(); if !inside(c) { return f; } let t = tile_of(c) * 32u; let l = spot(c);
    for (var k = 0u; k < N; k++) { if on(sees, k) { let i = pages[t + k] * 512u + l; f.x[k] = vel[i]; f.y[k] = vel[i + 256u]; } }
    return f;
}
fn put_vel(c: vec2<i32>, f: Faces) {
    let t = tile_of(c) * 32u; let l = spot(c);
    for (var k = 0u; k < N; k++) { if on(keeps, k) { let i = pages[t + k] * 512u + l; vel[i] = f.x[k]; vel[i + 256u] = f.y[k]; } }
}
fn star_at(c: vec2<i32>) -> Faces {
    var f = Faces(); if !inside(c) { return f; } let t = tile_of(c) * 32u + RUNS; let l = spot(c);
    for (var k = 0u; k < N; k++) { if on(sees, k) { let i = pages[t + k] * 512u + l; f.x[k] = star[i]; f.y[k] = star[i + 256u]; } }
    return f;
}
fn put_star(c: vec2<i32>, f: Faces) {
    let t = tile_of(c) * 32u + RUNS; let l = spot(c);
    for (var k = 0u; k < N; k++) { if on(keeps, k) { let i = pages[t + k] * 512u + l; star[i] = f.x[k]; star[i + 256u] = f.y[k]; } }
}
/// Moves of a sleeping tile are left over from its last step and must read as zero.
fn moved_at(c: vec2<i32>) -> Moves {
    var f = Moves(); if !inside(c) || tiles[tile_of(c)].stamp != awake.clock { return f; } let t = tile_of(c) * 32u + RUNS; let l = spot(c);
    for (var k = 0u; k < N; k++) { if on(sees, k) { let i = pages[t + k] * 512u + l; f.x[k] = moved[i]; f.y[k] = moved[i + 256u]; } }
    return f;
}
fn put_moved(c: vec2<i32>, f: Moves) {
    let t = tile_of(c) * 32u + RUNS; let l = spot(c);
    for (var k = 0u; k < N; k++) { if on(keeps, k) { let i = pages[t + k] * 512u + l; moved[i] = f.x[k]; moved[i + 256u] = f.y[k]; } }
}
/// Freight is written only where something moved, so what its own tile left out is old, not zero.
fn freight_at(c: vec2<i32>) -> Freight {
    var f = Freight(); let t = tile_of(c) * 32u + RUNS + GOODS; let l = spot(c); let notes = sees & atomicLoad(&tiles[tile_of(c)].near);
    for (var j = 0u; j < 7u; j++) { if on(notes, GOODS + j) { let i = pages[t + j] * 512u + l; f.x[j] = freight[i]; f.y[j] = freight[i + 256u]; } }
    return f;
}
fn put_freight(c: vec2<i32>, f: Freight) {
    let t = tile_of(c) * 32u + RUNS + GOODS; let l = spot(c);
    for (var j = 0u; j < 7u; j++) { if on(sees, GOODS + j) { let i = pages[t + j] * 512u + l; freight[i] = f.x[j]; freight[i + 256u] = f.y[j]; } }
}
fn share_of(c: vec2<i32>) -> u32 { return tiles[tile_of(c)].slot * 256u + spot(c); }

// ---- which tiles run ----

@compute @workgroup_size(1)
fn reset() {
    awake.again = awake.paused;
    if awake.again == 0u { awake.clock += 1u; atomicStore(&awake.count, 0u); }
    for (var k = 0u; k < 4u; k++) {
        let head = min(atomicLoad(&pools.kinds[k].head), pools.kinds[k].limit); let back = select(0u, pools.kinds[k].cap, head >= pools.kinds[k].cap);
        atomicStore(&pools.kinds[k].head, head - back); atomicStore(&pools.kinds[k].tail, atomicLoad(&pools.kinds[k].tail) - back); pools.kinds[k].limit -= back;
        atomicStore(&pools.kinds[k].risk, 0u);
    }
}

@compute @workgroup_size(256)
fn gather(@builtin(global_invocation_id) id: vec3<u32>) {
    let t = id.y * 65280u + id.x;
    let w = across(); let n = w * (p.size.y / SIDE);
    if t >= n || awake.again == 1u { return; }
    tiles[t].holds = atomicLoad(&tiles[t].gets);
    let x = i32(t % w); let y = i32(t / w);
    for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) {
        let a = x + i; let b = y + j;
        if a < 0 || b < 0 || a >= i32(w) || b >= i32(n / w) { continue; }
        if atomicLoad(&tiles[u32(b) * w + u32(a)].calm) < p.rest.x {
            let slot = atomicAdd(&awake.count, 1u);
            awake.list[slot] = t; tiles[t].slot = slot; tiles[t].stamp = awake.clock;
            return;
        }
    } }
}

@compute @workgroup_size(256)
fn age(@builtin(global_invocation_id) id: vec3<u32>) {
    let t = id.y * 65280u + id.x;
    let w = across(); let high = p.size.y / SIDE;
    if t >= w * high { return; }
    let runs = tiles[t].stamp == awake.clock;
    if awake.again == 0u {
        atomicAdd(&tiles[t].calm, 1u);
        if runs {
            // Its notes are written afresh as it runs, so what has left is forgotten.
            var notes = 0u;
            for (var b = max(t / w, 1u) - 1u; b <= min(t / w + 1u, high - 1u); b++) { for (var a = max(t % w, 1u) - 1u; a <= min(t % w + 1u, w - 1u); a++) { notes |= tiles[b * w + a].holds; } }
            atomicStore(&tiles[t].keeps, notes | atomicLoad(&tiles[t].near)); atomicStore(&tiles[t].near, notes); atomicStore(&tiles[t].gets, 0u);
        }
    }
    // Fit its pages to that: working numbers only while it runs. Asleep, it hands back what was fetched but never filled.
    let has = atomicLoad(&tiles[t].has); var want = has & 0x7fffu & (atomicLoad(&tiles[t].keeps) | atomicLoad(&tiles[t].gets));
    if runs { let k = atomicLoad(&tiles[t].keeps); want = k | (k & 0x3fu) << RUNS | (atomicLoad(&tiles[t].near) & 0x1fc0u) << RUNS; }
    if want != has { for (var j = 0u; j < 29u; j++) { if on(has & ~want, j) { give(t, j); } else if on(want & ~has, j) { take(t, j); } } }
    if !runs { return; }
    // What could still appear while it runs: broken rock, grains out of silt, water out of the ground; silt, and salt out of brine.
    let none = ~want; let soak = GOODS + SOAK; let silt = GOODS + SILT;
    let more = (none >> DEBRIS & 1u) + (none >> CARRIED & want >> silt & 1u) + (none >> WATER & want >> soak & 1u); if more > 0u { atomicAdd(&pools.kinds[0].risk, more); }
    let goods = (none >> silt & want >> CARRIED & 1u) + (none >> (GOODS + SALT) & want >> soak & 1u); if goods > 0u { atomicAdd(&pools.kinds[1].risk, goods); }
    if awake.things > 0u && (none >> DEBRIS & 1u) == 1u { atomicAdd(&pools.kinds[2].risk, 1u); }
}

/// Goes ahead only if there is room for all that this step could ask for. If not, the world stands still, whole.
@compute @workgroup_size(1)
fn aim() {
    let count = atomicLoad(&awake.count); var short = count * 256u > arrayLength(&share);
    for (var k = 0u; k < 4u; k++) {
        let head = atomicLoad(&pools.kinds[k].head); let tail = atomicLoad(&pools.kinds[k].tail);
        short = short || head > pools.kinds[k].limit || tail - min(head, pools.kinds[k].limit) < atomicLoad(&pools.kinds[k].risk) + pools.kinds[k].extra;
        atomicStore(&pools.kinds[k].head, min(head, pools.kinds[k].limit)); pools.kinds[k].limit = tail;
    }
    awake.paused = u32(short);
    aimed[0] = 256u; aimed[1] = select((count + 255u) / 256u, 0u, short); aimed[2] = 1u;
}

/// Room for the rubble that a solid thing may break loose, before any of them does.
@compute @workgroup_size(1)
fn clear(@builtin(workgroup_id) g: vec3<u32>) {
    let b = things[g.x]; if b.mass <= 0.0 || awake.paused == 1u { return; }
    let last = vec2<i32>(p.size / SIDE) - 1;
    let lo = clamp(vec2<i32>((b.at - b.half) / p.dx - 2.0) / 16, vec2(0), last); let hi = clamp(vec2<i32>((b.at + b.half) / p.dx + 2.0) / 16, vec2(0), last);
    for (var y = max(lo.y - 1, 0); y <= min(hi.y + 1, last.y); y++) { for (var x = max(lo.x - 1, 0); x <= min(hi.x + 1, last.x); x++) {
        let t = u32(y) * across() + u32(x);
        if tiles[t].stamp == awake.clock { take(t, RUNS + DEBRIS); }
        if tiles[t].stamp == awake.clock || all(vec2(x, y) >= lo) && all(vec2(x, y) <= hi) { take(t, DEBRIS); }
    } }
}

fn cell_of(group: vec3<u32>, local: vec3<u32>) -> vec2<i32> {
    let i = group.y * 256u + group.x;
    if i >= atomicLoad(&awake.count) { return vec2(-1); }
    let t = awake.list[i];
    return vec2<i32>(vec2(t % across(), t / across()) * SIDE + local.xy);
}

// ---- the one motion law ----


/// What stands on a column, kg/m2.
fn stood(s: Cell) -> f32 { return f32(s.kind >> 2u) * 0.25; }
fn top(s: Cell) -> i32 { return s.rock + s.h[0] + s.h[1] + s.h[2] + s.h[3] + s.h[4] + s.h[5]; }
/// Depth of layer k on each side that stands above the higher of the two floors.
fn meet(a: i32, ha: i32, b: i32, hb: i32) -> vec2<f32> {
    let sill = max(a, b);
    return vec2(f32(max(a + ha - sill, 0)), f32(max(b + hb - sill, 0)));
}
/// A heavy liquid on a light one sinks in. Layers cannot swap, and left alone that turns into noise from cell to cell. So
/// the two push on each other with the lighter of their weights, which gives the forces of the same stack sorted by
/// density. Energy still never rises. This only pushes: whether anything moves is up to the contact law, so strength
/// resists it. Matter that holds by friction neither sinks in nor lets through what lies on it.
/// `sunk` returns the push to take off layer k, as depth. Which pairs there can be follows from the material numbers, so
/// `Params::sinking` in lib.rs writes these three out for just those pairs. Loops over all pairs cost half of `drive` again.
// <sinking>
// What the layers are, and which liquids sink into which, are written here for each world by `Params::shader`. These
// lines stand for the materials the engine comes with.
const GRAINS = 2u; const ALL_GRAINS = 3u; const DEBRIS = 0u; const CARRIED = 1u; const LIFTS = true;
fn pored(k: u32) -> bool { return k < GRAINS; }
fn loose(s: Cell) -> i32 { return s.h[0] + s.h[1]; }
fn paste(s: Cell) -> i32 { return s.h[2]; }
fn shield(s: Cell) -> i32 { return s.h[2] + s.h[3]; }
fn pairs(s: Cell, t: Cell) -> bool { return false; }
fn sinks(k: u32) -> bool { return false; }
fn sunk(k: u32, s: Cell, t: Cell, m: vec2<f32>) -> f32 { return 0.0; }
// </sinking>
fn upwind(m: vec2<f32>, u: f32) -> f32 { return select(m.y, m.x, u > 0.0); }

fn carry(u: f32, near: vec4<f32>, q: vec4<f32>, depth: f32) -> f32 {
    let w = max(q * vec4(1.0, -1.0, 1.0, -1.0), vec4(0.0)) * p.dt / (p.dx * max(depth, f32(FILM)) * UNIT);
    return dot(w, near - u) / max(w.x + w.y + w.z + w.w, 1.0);
}

@compute @workgroup_size(16, 16)
fn drive(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let c = cell_of(g, l);
    if c.x < 0 { return; }
    look(c);
    let ex = vec2(1, 0); let ey = vec2(0, 1);
    let s = stock_at(c); let hs = held_at(c);
    let vc = vel_at(c); let ve = vel_at(c + ex); let vw = vel_at(c - ex); let vs = vel_at(c + ey); let vn = vel_at(c - ey);
    let mc = moved_at(c); let me = moved_at(c + ex); let mw = moved_at(c - ex); let ms = moved_at(c + ey); let mn = moved_at(c - ey);
    let mne = moved_at(c - ey + ex); let msw = moved_at(c - ex + ey);
    let flow = 0.5 * UNIT * p.dx / p.dt; let fall = p.g * p.dt / p.dx * UNIT;
    var out = Faces();
    if inside(c + ex) {
        let t = near(c + ex, c);
        let sat = both_full(s, hs, t, held_at(c + ex));
        var above = (stood(t) - stood(s)) / UNIT; let both = pairs(s, t); var zs = top(s); var zt = top(t);
        for (var i = 0u; i < N; i++) {
            let k = N - 1u - i; let rho = p.mats[k].rho + select(0.0, p.mats[k].pores * p.mats[WATER].rho * sat, pored(k));
            zs -= s.h[k]; zt -= t.h[k];
            if s.h[k] + t.h[k] > 0 {
                let m = meet(zs, s.h[k], zt, t.h[k]);
                var push = m.y - m.x + above / rho;
                if both && sinks(k) { push -= sunk(k, s, t, m); }
                out.x[k] = vc.x[k] - fall * push
                    + carry(vc.x[k], vec4(vw.x[k], ve.x[k], vn.x[k], vs.x[k]),
                        flow * vec4(f32(mw.x[k] + mc.x[k]), f32(mc.x[k] + me.x[k]), f32(mn.y[k] + mne.y[k]), f32(mc.y[k] + me.y[k])),
                        0.5 * f32(s.h[k] + t.h[k]));
            }
            above += rho * f32(t.h[k] - s.h[k]);
        }
    }
    if inside(c + ey) {
        let t = near(c + ey, c);
        let sat = both_full(s, hs, t, held_at(c + ey));
        var above = (stood(t) - stood(s)) / UNIT; let both = pairs(s, t); var zs = top(s); var zt = top(t);
        for (var i = 0u; i < N; i++) {
            let k = N - 1u - i; let rho = p.mats[k].rho + select(0.0, p.mats[k].pores * p.mats[WATER].rho * sat, pored(k));
            zs -= s.h[k]; zt -= t.h[k];
            if s.h[k] + t.h[k] > 0 {
                let m = meet(zs, s.h[k], zt, t.h[k]);
                var push = m.y - m.x + above / rho;
                if both && sinks(k) { push -= sunk(k, s, t, m); }
                out.y[k] = vc.y[k] - fall * push
                    + carry(vc.y[k], vec4(vn.y[k], vs.y[k], vw.y[k], ve.y[k]),
                        flow * vec4(f32(mn.y[k] + mc.y[k]), f32(mc.y[k] + ms.y[k]), f32(mw.x[k] + msw.x[k]), f32(mc.x[k] + ms.x[k])),
                        0.5 * f32(s.h[k] + t.h[k]));
            }
            above += rho * f32(t.h[k] - s.h[k]);
        }
    }
    put_star(c, out);
}

fn lava_c(h: i32, hot: i32) -> f32 { return p.mats[LAVA].solid_c + f32(hot) * 100.0 / max(p.mats[LAVA].rho * p.mats[LAVA].heat * f32(h) * UNIT, 1e-3); }

/// The gaps in loose ground, less whatever cement has filled. A tenth of the water clings and never drains.
fn gaps(s: Cell, cement: i32) -> i32 { var n = 0; for (var k = 0u; k < GRAINS; k++) { n += gap_in(k, s.h[k]); } return max(n - cement, 0); }
fn gap_in(k: u32, h: i32) -> i32 { return p.mats[k].pore.x * (h / p.mats[k].pore.y); }
/// Share of this ground that is gaps, and that is grain.
fn porous(s: Cell) -> vec2<f32> {
    let a = vec2(p.mats[GRAINS - 1u].pores, p.mats[GRAINS - 1u].solid); let all = f32(max(loose(s), 1)); var n = a;
    for (var k = 0u; k + 1u < GRAINS; k++) { n += (vec2(p.mats[k].pores, p.mats[k].solid) - a) * (f32(s.h[k]) / all); }
    return n;
}
/// How full the draining gaps are, 0 to 1. They fill from the bottom.
fn full(s: Cell, soak: i32, cement: i32) -> f32 {
    let cap = gaps(s, cement); let held = cap / 10;
    if cap - held < 1 { return 0.0; }
    return clamp(f32(soak - held) / f32(cap - held), 0.0, 1.0);
}
fn blend(a: f32, ha: i32, b: f32, hb: i32) -> f32 { return (a * f32(ha) + b * f32(hb)) / max(f32(ha + hb), 1.0); }
fn both_full(s: Cell, a: array<i32, 9>, t: Cell, b: array<i32, 9>) -> f32 {
    return blend(full(s, a[SOAK], a[CEMENT]), loose(s), full(t, b[SOAK], b[CEMENT]), loose(t));
}
/// Share of grain friction left when the gaps are this full: water adds weight and lifts the grains apart.
fn wet_grip(k: u32, f: f32) -> f32 {
    let m = p.mats[k]; let rho = m.rho; let water = p.mats[WATER].rho;
    return (rho - m.solid * water * f) / (rho + m.pores * water * f);
}

/// Rock taller than this above its neighbour's ground breaks, in units.
fn stands(kind: u32) -> i32 { return i32(min(tall(0.84) * p.rock_pa[kind & 3u] / (p.mats[LAVA].rho * p.g), 2000.0) / UNIT); }
/// How tall a cut can stand is 4 tan(45 + angle/2) x strength / weight (Culmann).
fn tall(mu: f32) -> f32 { return 4.0 * (mu + sqrt(1.0 + mu * mu)); }

fn byte_of(k: u32) -> u32 { return select(k, 3u, k == SNOW) * 8u; }
fn bond(q: i32, k: u32) -> f32 { return f32((bitcast<u32>(q) >> byte_of(k)) & 255u) / 255.0; }
/// Heat below the melting point counts as frozen. One number gives both temperature and state.
fn frozen(water: i32, warm: i32) -> f32 { return clamp(-f32(warm) / max(ICE * f32(water), 1.0), 0.0, 1.0); }
/// Slush flows until its grains lock.
fn lock(f: f32) -> f32 { return max(f - p.mats[WATER].lock, 0.0) / p.mats[WATER].melt; }

/// Grains carry an uneven load instead of squeezing out from under it like a liquid. Rankine: the loaded side
/// leans with only Ka of its weight, and the free side pushes back with up to Kp of its own. `step` is the
/// difference in load across the face, kg/m2, of all that is not grains: grains lying on grains are one pile, and its own
/// slope is not a load on it. `weight` is that of the layer and twice the grains above it, so that a pile cut into
/// layers holds as much as the same pile whole. Returns how much of that push is held.
fn prop(mu: f32, weight: f32, step: f32) -> f32 {
    let r = mu + sqrt(1.0 + mu * mu); let kp = r * r; let ka = 1.0 / kp;
    return min((1.0 - ka) * step + 0.5 * (kp - ka) * weight, step);
}
/// Weight of all grains, kg/m2, and twice the mean weight of the grains above layer k at a face.
fn dry(s: Cell) -> f32 { var w = 0.0; for (var k = 0u; k < GRAINS; k++) { w += p.mats[k].rho * f32(s.h[k]) * UNIT; } return w; }
/// Weight of the grains above layer k in one column, kg/m2.
fn grains_above(k: u32, s: Cell) -> f32 { var w = 0.0; for (var i = k + 1u; i < GRAINS; i++) { w += p.mats[i].rho * f32(s.h[i]) * UNIT; } return w; }
fn dry_over(k: u32, s: Cell, t: Cell) -> f32 { var w = 0.0; for (var i = k + 1u; i < GRAINS; i++) { w += p.mats[i].rho * f32(s.h[i] + t.h[i]) * UNIT; } return w; }
/// Weight pressing on the layers below, kg/m2. Water is left out: it fills the gaps and lifts as much as it presses.
/// So is a thing afloat on it.
fn burden(s: Cell) -> f32 {
    var w = select(stood(s), 0.0, s.h[WATER] > FILM && s.h[SNOW] <= FILM);
    for (var k = 0u; k < N; k++) { if k != WATER { w += p.mats[k].rho * f32(s.h[k]) * UNIT; } }
    return w;
}
/// Everything that makes one layer of one column strong, beyond friction and ductile grip, in Pa.
/// The mechanics and the wake-up check both read it, so a new source of strength needs adding only here.
fn strength(k: u32, s: Cell, q: array<i32, 9>) -> f32 {
    if k == LAVA { return 0.0; }
    if k == WATER { return p.mats[k].bond_pa * lock(frozen(s.h[k], q[WARM])); }
    var pa = p.mats[k].bond_pa * bond(q[BOND], k);
    if pored(k) && (q[SOAK] | q[CEMENT]) != 0 {
        let ground = f32(max(loose(s), 1)); let cap = f32(gaps(s, q[CEMENT]));
        pa += p.mats[k].cement_pa * min(f32(q[CEMENT]) / max(porous(s).x * ground, 1e-6), 1.0) * bond(q[BOND], k);
        pa += p.wet.x * min(f32(q[SOAK]) / max(0.1 * cap, 1.0), 1.0) * (1.0 - full(s, q[SOAK], q[CEMENT]));
    }
    return pa;
}
/// Open water has no grip of its own, so it cannot be asked whether it would move: it always would, a little.
/// It leaves a note instead: the top of the ground, and its depth, or -1 while ice holds it.
fn stance_of(s: Cell, q: array<i32, 9>) -> vec2<i32> {
    return vec2(solid_top(s) + s.h[SNOW], select(s.h[WATER], -1, strength(WATER, s, q) > 0.0));
}
/// How much stiffer lava is than where its viscosity was measured.
fn stiff(a: Cell, ha: i32, b: Cell, hb: i32, u: f32) -> f32 {
    let t = select(lava_c(b.h[LAVA], hb), lava_c(a.h[LAVA], ha), u > 0.0);
    return exp(clamp(p.mats[LAVA].stiffen * (p.mats[LAVA].at_c - t), -3.0, 14.0));
}

// ---- contacts: how touching bodies slow and drag each other. See docs/current/05-contacts.md ----

/// A stack of up to six touching bodies, bottom to top. Nothing here knows what they are made of. Each has a mass, the
/// speed it would have if nothing touched it, and one contact with the body below, or with fixed ground: the most
/// impulse that passes without slipping, and how much more passes for each m/s of slip. A place with no mass is empty:
/// it holds on to what is below, so the next body up rests on that.
///
/// The steps below take their place in the stack as a plain number, never a counter. The numbers then stay in the
/// GPU's registers. With a counter they went through slow memory, and friction took three times as long.
struct Body { mass: f32, hold: f32, drag: f32, free: vec2<f32> }
const EMPTY = Body(0.0, 1e15, 0.0, vec2(0.0));
var<private> body: array<Body, 6>;
var<private> speed: array<vec2<f32>, 6>;
var<private> passed: array<vec2<f32>, 6>;   // impulse through each contact
var<private> way: array<vec3<f32>, 6>;      // direction of slip and its speed; zero while it sticks
var<private> push: array<vec2<f32>, 6>;     // what bears on each contact,
var<private> inertia: array<vec3<f32>, 6>;  // and the inertia behind it: xx, xy, yy. It differs with direction once something above slips
var<private> feel: vec2<f32>;               // passed from place to place: the push, or the speed or impulse next door
var<private> weigh: vec3<f32>;
var<private> yes: bool;
var<private> unsettled: bool;               // the rounds ran out

fn guess(i: u32) {
    let b = body[i]; feel += b.mass * b.free;
    yes = yes && dot(feel, feel) <= b.hold * b.hold;
    way[i] = select(way[i], vec3(1.0, 0.0, 1.0), b.hold == 0.0);
}
/// From the top down: what each body and all it carries makes the one below feel. A slipping contact resists more slip
/// by `along`. It resists a turn of the slip by `turn`, since friction always points straight against it. Leaving the
/// turn out also works, but takes many more rounds.
fn fold(i: u32) {
    let b = body[i]; let d = way[i];
    var k = weigh + vec3(b.mass, 0.0, b.mass); let w = feel + b.mass * b.free;
    inertia[i] = k; push[i] = w; feel = w;
    if d.z > 0.0 {
        let xx = d.x * d.x; let xy = d.x * d.y; let yy = d.y * d.y;
        // Inertia along the slip, across it, and between the two.
        let kd = k.x * xx + 2.0 * k.y * xy + k.z * yy; let kn = k.x * yy - 2.0 * k.y * xy + k.z * xx; let kx = (k.z - k.x) * xy + k.y * (xx - yy);
        let along = b.drag; let turn = b.drag + b.hold / max(d.z, 1e-9);
        let md = kd + along; let mn = kn + turn; let det = md * mn - kx * kx;
        let wd = dot(w, d.xy) - b.hold; let wn = d.x * w.y - d.y * w.x;
        feel = d.xy * (b.hold + along * (mn * wd - kx * wn) / det) + vec2(-d.y, d.x) * (turn / det * (md * wn - kx * wd));
        let qd = along * (mn * kd - kx * kx) / det; let qn = turn / det * (md * kn - kx * kx); let qx = turn / det * along * kx;
        k = vec3(qd * xx - 2.0 * qx * xy + qn * yy, (qd - qn) * xy + qx * (xx - yy), qd * yy + 2.0 * qx * xy + qn * xx);
    }
    weigh = k;
}
/// One Newton step for the slip speed z, where d = (z q + hold)^-1 w has length 1. 1/|d| is nearly straight in z, so
/// three steps are plenty (More and Sorensen).
fn reach(z: f32, q: vec3<f32>, hold: f32, w: vec2<f32>) -> f32 {
    let m = z * q + vec3(hold, 0.0, hold); let det = m.x * m.z - m.y * m.y;
    let d = vec2(m.z * w.x - m.y * w.y, m.x * w.y - m.y * w.x) / det;
    let e = vec2(q.x * d.x + q.y * d.y, q.y * d.x + q.z * d.y);
    let dd = dot(d, d);
    return z + (sqrt(dd) - 1.0) * dd * det / dot(d, vec2(m.z * e.x - m.y * e.y, m.x * e.y - m.y * e.x));
}
/// From the ground up: the speeds, and which contacts stick. `yes` stays true if none changed its mind.
fn unfold(i: u32) {
    let b = body[i]; let k = inertia[i]; let under = feel;
    let w = push[i] - vec2(k.x * under.x + k.y * under.y, k.y * under.x + k.z * under.y); let size = length(w);
    var now = vec3(0.0); passed[i] = w;
    if size > b.hold {
        let q = k + vec3(b.drag, 0.0, b.drag); let z = reach(reach(reach((size - b.hold) / (q.x + q.z), q, b.hold, w), q, b.hold, w), q, b.hold, w);
        let m = z * q + vec3(b.hold, 0.0, b.hold); let det = m.x * m.z - m.y * m.y;
        now = vec3(normalize(vec2(m.z * w.x - m.y * w.y, m.x * w.y - m.y * w.x) / det), z);
        passed[i] = now.xy * (b.hold + b.drag * z); feel = under + now.xy * z;
    }
    // A round already allows for the turn, so what it leaves wrong is the turn squared. With no hold, direction is nothing.
    let turn = now.xy - way[i].xy;
    yes = yes && (dot(turn, turn) < 1e-6 || (b.hold == 0.0 && way[i].z > 0.0));
    way[i] = now;
}
/// Speeds straight from the impulses, so momentum is exact. What sticks to the ground is left exactly still.
fn finish(i: u32, loose: bool) {
    speed[i] = vec2(0.0);
    if body[i].mass > 0.0 { if loose { speed[i] = body[i].free - (passed[i] - feel) / body[i].mass; } feel = passed[i]; }
}
/// Puts one contact right, as if the others were done.
var<private> ease_below: f32;
fn repair(i: u32) {
    let b = body[i]; if b.mass == 0.0 { return; }
    let own = 1.0 / b.mass; let ease = own + ease_below;
    let r = speed[i] - feel + ease * passed[i]; let size = length(r);
    var now = r / ease; way[i] = vec3(0.0);
    if size > ease * b.hold { let z = (size - ease * b.hold) / (1.0 + ease * b.drag); way[i] = vec3(r / size, z); now = r * (1.0 - z / size) / ease; }
    feel = speed[i] - (now - passed[i]) * own; passed[i] = now; ease_below = own;
}

/// Solves the whole stack at once. What one body gives, its neighbour gets, so contacts never make or lose momentum.
/// One to three rounds nearly always settle it. If not, contacts are put right one by one before the next round, and an
/// unsettled end has its impulses weakened if they would leave more motion than there was.
/// If every contact can bear its load without slipping, nothing moves, exactly.
fn slide() {
    feel = vec2(0.0); yes = true;
    guess(5u); guess(4u); guess(3u); guess(2u); guess(1u); guess(0u);
    if yes { speed = array<vec2<f32>, 6>(); return; }
    for (var round = 0u; round < 6u; round++) {
        feel = vec2(0.0); weigh = vec3(0.0);
        fold(5u); fold(4u); fold(3u); fold(2u); fold(1u); fold(0u);
        feel = vec2(0.0); yes = true;
        unfold(0u); unfold(1u); unfold(2u); unfold(3u); unfold(4u); unfold(5u);
        let l0 = !yes || way[0].z > 0.0; let l1 = l0 || way[1].z > 0.0; let l2 = l1 || way[2].z > 0.0; let l3 = l2 || way[3].z > 0.0; let l4 = l3 || way[4].z > 0.0;
        feel = vec2(0.0);
        finish(5u, l4 || way[5].z > 0.0); finish(4u, l4); finish(3u, l3); finish(2u, l2); finish(1u, l1); finish(0u, l0);
        if yes { return; }
        feel = vec2(0.0); ease_below = 0.0;
        repair(0u); repair(1u); repair(2u); repair(3u); repair(4u); repair(5u);
    }
    unsettled = true; feel = vec2(0.0);
    finish(5u, true); finish(4u, true); finish(3u, true); finish(2u, true); finish(1u, true); finish(0u, true);
    // Weakening every impulse by the same share keeps them equal and opposite. This is the share at which motion energy
    // is back where it started; below it, energy is lost.
    var along = 0.0; var square = 0.0;
    for (var i = 0u; i < 6u; i++) { let d = speed[i] - body[i].free; along -= body[i].mass * dot(body[i].free, d); square += body[i].mass * dot(d, d); }
    let share = clamp(2.0 * along / max(square, 1e-20), 0.0, 1.0);
    for (var i = 0u; i < 6u; i++) { speed[i] = mix(body[i].free, speed[i], share); }
}

/// Six layer speeds: along the face and across it.
struct Speeds { v: array<vec2<f32>, 6> }

/// Where a walk up the layers at one face has got to. `cap`, `give` and `under` are what the body below offers: the grip
/// of its top, how easily it shears, and its speed. `rests` is the share of the snow's weight that water does not lift.
struct Walk { rests: f32, zs: i32, zt: i32, load: f32, step: f32, sat: f32, cap: f32, give: f32, under: vec2<f32> }
fn walk(s: Cell, hs: array<i32, 9>, t: Cell, ht: array<i32, 9>) -> Walk {
    let a = burden(s); let b = burden(t);
    // What stands on snow presses it down too.
    let snow = p.mats[SNOW].rho * f32(s.h[SNOW] + t.h[SNOW]) + select(0.0, (stood(s) + stood(t)) / UNIT, s.h[SNOW] + t.h[SNOW] > FILM); let water = p.mats[WATER].rho * f32(s.h[WATER] + t.h[WATER]);
    return Walk(max(1.0 - water / max(snow, 1.0), 0.0), s.rock, t.rock, 0.5 * (a + b), a - b - dry(s) + dry(t), both_full(s, hs, t, ht), 1e30, 0.0, vec2(0.0));
}

/// The layers in the order they touch. Snow in water too shallow to float it stands on what is under the water, and the
/// water drains around it. Only snow that floats is carried by water alone.
fn next_up(i: u32, w: Walk) -> u32 { return select(i, 9u - i, i >= WATER && w.rests > 0.0); }

/// The contact law, and the only one: moving ground and the sleep check both come through here. Takes the next layer up
/// and gives the body it makes at this face, with its contact with the body below. No mass means it is not there.
/// A contact slips where it is weakest: at the foot of the layer above or the top of the layer below. What a layer
/// holds inside itself, such as a tall cut or a load leaning on grains, is added after, since it never meets the layer below.
fn contact(w: ptr<function, Walk>, k: u32, s: Cell, hs: array<i32, 9>, t: Cell, ht: array<i32, 9>, v: vec2<f32>, dt: f32) -> Body {
    let nothing = Body(0.0, 0.0, 0.0, vec2(0.0));
    if s.h[k] + t.h[k] == 0 { return nothing; }
    let q = p.mats[k];
    if k != WATER { (*w).load = max((*w).load - 0.5 * q.rho * f32(s.h[k] + t.h[k]) * UNIT, 0.0); if !pored(k) { (*w).step -= q.rho * f32(s.h[k] - t.h[k]) * UNIT; } }
    // The grains above press with the weight of the side they come from, as the layer itself does. Otherwise a sand cut in
    // two would grip less at its front than the same sand whole.
    var load = (*w).load; if pored(k) { load += select(-0.5, 0.5, v.x > 0.0) * (grains_above(k, s) - grains_above(k, t)); }
    var zs = (*w).zs; var zt = (*w).zt;
    // Taken out of turn, each of the two still lies where it lies.
    if (*w).rests > 0.0 { if k == SNOW { zs += s.h[WATER]; zt += t.h[WATER]; } else if k == WATER { zs -= s.h[SNOW]; zt -= t.h[SNOW]; } }
    let m = meet(zs, s.h[k], zt, t.h[k]); let units = upwind(m, v.x);
    (*w).zs += s.h[k]; (*w).zt += t.h[k];
    if units < f32(FILM) { return nothing; }
    let h = units * UNIT;
    var soften = 1.0; if k == LAVA { soften = stiff(s, hs[HOT], t, ht[HOT], v.x); }
    var wet = 1.0; var mass = q.rho * h;
    if pored(k) { wet = wet_grip(k, (*w).sat); mass += p.mats[k].pores * p.mats[WATER].rho * (*w).sat * h; }
    let firm = q.yield_pa * sqrt(soften) + blend(strength(k, s, hs), s.h[k], strength(k, t, ht), t.h[k]);
    // The slip surface under a tall cut is as long as the cut is high, however fine the grid.
    let cut = min(abs(m.y - m.x) * UNIT, h);
    var inside_it = firm * max(tall(q.mu) * cut * cut / (h * p.dx) - 1.0, 0.0);
    if pored(k) && (*w).step != 0.0 { inside_it += p.g * prop(q.mu * wet, q.rho * h + dry_over(k, s, t), abs((*w).step)) * h / p.dx; }
    let foot = q.mu * p.g * (wet * mass + load) + firm;
    // Liquids shear, or tumble over what is below; solids do neither. Two in contact shear one after the other.
    let rub = q.rho * p.g * q.manning * q.manning * length(v - (*w).under) / pow(h, 1.0 / 3.0);
    var mine = 0.0; if q.mu == 0.0 { mine = 1.0 / max(3.0 * q.eta * soften / h + rub, 1e-9); }
    var drag = 0.0; if mine + (*w).give > 0.0 { drag = 1.0 / (mine + (*w).give); }
    let hold = min(foot, (*w).cap) * select(1.0, (*w).rests, k == SNOW && (*w).rests > 0.0) + inside_it;
    (*w).cap = q.mu * wet * p.g * load + firm; (*w).give = mine; (*w).under = v;
    return Body(mass, hold * dt, drag * dt, v);
}

/// Puts layer k in place i of the stack. What slipped last step, by `was`, probably still does. `feel` is the speed below.
fn stack(i: u32, k: u32, w: ptr<function, Walk>, s: Cell, hs: array<i32, 9>, t: Cell, ht: array<i32, 9>, v: vec2<f32>, was: f32) {
    let b = contact(w, k, s, hs, t, ht, v, p.dt);
    body[i] = EMPTY; way[i] = vec3(0.0);
    if b.mass > 0.0 {
        let slid = vec2(was, v.y) - feel; let fast = length(slid);
        way[i] = select(vec3(0.0), vec3(slid / max(fast, 1e-20), fast), slid.x != 0.0);
        feel += slid; body[i] = b;
    }
}
/// Speeds after a step of all the layers that meet at one face.
fn touch(s: Cell, hs: array<i32, 9>, t: Cell, ht: array<i32, 9>, free: Speeds, was: array<f32, 6>) -> Speeds {
    var w = walk(s, hs, t, ht); feel = vec2(0.0);
    stack(0u, 0u, &w, s, hs, t, ht, free.v[0], was[0]); stack(1u, 1u, &w, s, hs, t, ht, free.v[1], was[1]);
    stack(2u, 2u, &w, s, hs, t, ht, free.v[2], was[2]); stack(3u, 3u, &w, s, hs, t, ht, free.v[3], was[3]);
    let snow_first = next_up(4u, w) == SNOW;
    if snow_first { stack(4u, SNOW, &w, s, hs, t, ht, free.v[5], was[5]); stack(5u, WATER, &w, s, hs, t, ht, free.v[4], was[4]); }
    else { stack(4u, WATER, &w, s, hs, t, ht, free.v[4], was[4]); stack(5u, SNOW, &w, s, hs, t, ht, free.v[5], was[5]); }
    slide();
    return Speeds(array(speed[0], speed[1], speed[2], speed[3], select(speed[4], speed[5], snow_first), select(speed[5], speed[4], snow_first)));
}

/// Notes the matter that would have crossed this face, had no speed been cut off, and a stack that did not settle.
fn cut_off(r: Speeds, most: f32, s: Cell, t: Cell) {
    if unsettled { limited(ROUNDS, 0.0); unsettled = false; }
    let m = max(max(max(abs(r.v[0].x), abs(r.v[1].x)), max(abs(r.v[2].x), abs(r.v[3].x))), max(abs(r.v[4].x), abs(r.v[5].x)));
    if m <= most { return; }
    var zs = s.rock; var zt = t.rock;
    for (var k = 0u; k < N; k++) {
        let v = r.v[k].x;
        if abs(v) > most { let lost = abs(wish(v - sign(v) * most, zs, s.h[k], zt, t.h[k])); if lost > 0.0 { limited(TOO_FAST, lost); } }
        zs += s.h[k]; zt += t.h[k];
    }
}

@compute @workgroup_size(16, 16)
fn friction(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let c = cell_of(g, l);
    if c.x < 0 { return; }
    look(c);
    let ex = vec2(1, 0); let ey = vec2(0, 1);
    let s = stock_at(c); let u = star_at(c); let hs = held_at(c); let before = vel_at(c);
    let e = star_at(c + ex); let n = star_at(c - ey); let ne = star_at(c - ey + ex);
    let so = star_at(c + ey); let w = star_at(c - ex); let sw = star_at(c - ex + ey);
    let most = COURANT * p.dx / p.dt;
    var out = Faces(); var free = Speeds();
    if inside(c + ex) {
        for (var k = 0u; k < N; k++) { free.v[k] = vec2(u.x[k], 0.25 * (u.y[k] + e.y[k] + n.y[k] + ne.y[k])); }
        let r = touch(s, hs, near(c + ex, c), held_at(c + ex), free, before.x);
        for (var k = 0u; k < N; k++) { out.x[k] = clamp(r.v[k].x, -most, most); }
        cut_off(r, most, s, near(c + ex, c));
    }
    if inside(c + ey) {
        for (var k = 0u; k < N; k++) { free.v[k] = vec2(u.y[k], 0.25 * (u.x[k] + so.x[k] + w.x[k] + sw.x[k])); }
        let r = touch(s, hs, near(c + ey, c), held_at(c + ey), free, before.y);
        for (var k = 0u; k < N; k++) { out.y[k] = clamp(r.v[k].x, -most, most); }
        cut_off(r, most, s, near(c + ey, c));
    }
    put_vel(c, out);
}

fn wish(u: f32, a: i32, ha: i32, b: i32, hb: i32) -> f32 {
    if u == 0.0 { return 0.0; }
    return u * upwind(meet(a, ha, b, hb), u) * p.dt / p.dx;
}
fn solid_top(s: Cell) -> i32 { return s.rock + s.h[0] + s.h[1] + s.h[2] + s.h[3]; }

@compute @workgroup_size(16, 16)
fn afford(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let c = cell_of(g, l);
    if c.x < 0 { return; }
    look(c);
    let s = stock_at(c); let u = vel_at(c);
    var out: array<f32, 6>; var drop = 0;
    for (var d = 0u; d < 4u; d++) {
        let o = c + STEPS[d];
        if !inside(o) { continue; }
        let t = near(o, c);
        drop = max(drop, s.rock - solid_top(t));
        var v = u.x;
        if d == 1u { v = u.y; } else if d == 2u { v = vel_at(o).x; } else if d == 3u { v = vel_at(o).y; }
        var zs = s.rock; var zt = t.rock;
        for (var k = 0u; k < N; k++) {
            if d < 2u { out[k] += max(wish(v[k], zs, s.h[k], zt, t.h[k]), 0.0); }
            else { out[k] -= min(wish(v[k], zt, t.h[k], zs, s.h[k]), 0.0); }
            zs += s.h[k]; zt += t.h[k];
        }
    }
    var r = Share();
    for (var k = 0u; k < N; k++) {
        if out[k] < 0.5 * f32(s.h[k]) { r.spare |= 1u << k; }
        r.part[k] = min(1.0, f32(s.h[k]) * 0.999999 / max(out[k], 1e-6)); }
    // Brittle failure: a face taller than its rock can hold sheds its excess, as rubble of the same weight.
    let over = drop - stands(s.kind);
    let quick = i32(2.0 * p.dt / UNIT); r.crack = select(0, min(over, quick), over > 1);
    if over > quick { limited(SHED, f32(over - quick)); }
    share[share_of(c)] = r;
}

@compute @workgroup_size(16, 16)
fn settle(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let c = cell_of(g, l);
    if c.x < 0 { return; }
    look(c);
    let s = stock_at(c); let u = vel_at(c); let mine = share[share_of(c)]; let hs = held_at(c);
    var out = Moves(); var load = Freight(); var any = false;
    for (var d = 0u; d < 2u; d++) {
        let o = c + select(vec2(0, 1), vec2(1, 0), d == 0u);
        // Both sides must be running, or one would give what the other never books.
        if !inside(o) || tiles[tile_of(o)].stamp != awake.clock { continue; }
        let t = near(o, c); let theirs = share[share_of(o)]; let ht = held_at(o);
        // Reset by hand: a bare declaration inside a loop kept the last direction's values.
        var m = array<i32, 6>(0, 0, 0, 0, 0, 0); var q = array<i32, 7>(0, 0, 0, 0, 0, 0, 0);
        var zs = s.rock; var zt = t.rock;
        for (var k = 0u; k < N; k++) {
            let v = select(u.y[k], u.x[k], d == 0u);
            m[k] = i32(wish(v, zs, s.h[k], zt, t.h[k]) * select(theirs.part[k], mine.part[k], v > 0.0));
            zs += s.h[k]; zt += t.h[k];
        }
        if (m[0] | m[1] | m[2] | m[3] | m[4] | m[5]) == 0 { continue; }
        any = true;
        for (var j = 0u; j < 4u; j++) {
            let k = select(WATER, LAVA, j == HOT);
            let seed = at(c) * 2u + d + j * 104729u; let bit = 1u << k;
            if m[k] > 0 { q[j] = cargo(hs[j], f32(m[k]) / f32(s.h[k]), (mine.spare & bit) != 0u, seed); }
            else if m[k] < 0 { q[j] = cargo(ht[j], f32(m[k]) / f32(t.h[k]), (theirs.spare & bit) != 0u, seed); }
        }
        // Each grain takes its share of what lies between the grains with it.
        // Three plain lines, not an inner loop: that loop crashed the graphics driver.
        for (var k = 0u; k < GRAINS; k++) {
            if m[k] == 0 { continue; }
            let ours = m[k] > 0;
            let seed = at(c) * 2u + d + k * 15485863u; let spare = (select(theirs.spare, mine.spare, ours) & ALL_GRAINS) == ALL_GRAINS;
            let part = f32(m[k]) / f32(select(loose(t), loose(s), ours));
            q[SOAK] += cargo(select(ht[SOAK], hs[SOAK], ours), part, spare, seed);
            q[BRINE] += cargo(select(ht[BRINE], hs[BRINE], ours), part, spare, seed + 7u);
            q[CEMENT] += cargo(select(ht[CEMENT], hs[CEMENT], ours), part, spare, seed + 13u);
        }
        if d == 0u { out.x = m; load.x = q; } else { out.y = m; load.y = q; }
    }
    put_moved(c, out);
    if any { put_freight(c, load); }
}

@compute @workgroup_size(16, 16)
fn commit(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let c = cell_of(g, l); let live = c.x >= 0; var s = Cell(); var q: array<i32, 9>; var busy = false;
    if live {
    look(c);
    let i = at(c); let m = moved_at(c); let w = moved_at(c - vec2(1, 0)); let n = moved_at(c - vec2(0, 1));
    let v = vel_at(c);
    s = stock_at(c); q = held_at(c);
    for (var k = 0u; k < N; k++) {
        s.h[k] += w.x[k] - m.x[k] + n.y[k] - m.y[k];
        busy = busy || max(abs(v.x[k]), abs(v.y[k])) > UNIT * f32(select(p.rest.z, p.rest.y, k == WATER));
    }
    // Cargo follows its carriers, so columns where nothing moved have none to look up.
    if (m.x[0] | m.x[1] | m.x[2] | m.x[3] | m.x[4] | m.x[5] | m.y[0] | m.y[1] | m.y[2] | m.y[3] | m.y[4] | m.y[5]) != 0 {
        let f = freight_at(c);
        for (var j = 0u; j < 7u; j++) { q[j] -= f.x[j] + f.y[j]; }
    }
    if (w.x[0] | w.x[1] | w.x[2] | w.x[3] | w.x[4] | w.x[5]) != 0 { let f = freight_at(c - vec2(1, 0)); for (var j = 0u; j < 7u; j++) { q[j] += f.x[j]; } }
    if (n.y[0] | n.y[1] | n.y[2] | n.y[3] | n.y[4] | n.y[5]) != 0 { let f = freight_at(c - vec2(0, 1)); for (var j = 0u; j < 7u; j++) { q[j] += f.y[j]; } }
    // Moving breaks bonds: the less slip it takes, the more brittle the stuff. New arrivals come loose.
    // Only sliding over the layer below counts: ground that rides along keeps its bonds.
    let west = vel_at(c - vec2(1, 0)); let north = vel_at(c - vec2(0, 1)); var bonds = 0u; var under = vec4(0.0);
    for (var k = 0u; k < N; k++) {
        if s.h[k] < FILM { continue; }
        let here = vec4(v.x[k], v.y[k], west.x[k], north.y[k]); let slid = abs(here - under);
        if k != WATER || p.mats[WATER].rho * f32(s.h[WATER]) >= p.mats[SNOW].rho * f32(s.h[SNOW]) { under = here; }
        if k == LAVA || k == WATER { continue; }
        var b = bond(q[BOND], k) * 255.0;
        if b == 0.0 { continue; }
        let old = s.h[k] - (w.x[k] - m.x[k] + n.y[k] - m.y[k]);
        let slip = max(max(slid.x, slid.y), max(slid.z, slid.w)) * p.dt;
        b *= min(f32(old) / f32(s.h[k]), 1.0) * max(1.0 - slip / p.mats[k].snap, 0.0);
        bonds |= u32(clamp(whole(b, i + 11u * k), 0, 255)) << byte_of(k);
    }
    q[BOND] = bitcast<i32>(bonds);
    let lot = p.mats[DEBRIS].lot.x; let crack = min(share[share_of(c)].crack, s.rock) / lot * lot;
    if crack > 0 { s.rock -= crack; s.h[DEBRIS] += turn(crack, p.mats[LAVA].rho, p.mats[DEBRIS].rho, i + 53u); book(CRACKED, u32(crack)); busy = true; }
    // Moving water picks up grains it touches; slow water drops them. Whatever lies on top of them shields them.
    if s.h[WATER] > FILM {
        let vw = vel_at(c - vec2(1, 0)); let vn = vel_at(c - vec2(0, 1));
        let h = f32(s.h[WATER]) * UNIT;
        let speed = length(0.5 * vec2(v.x[WATER] + vw.x[WATER], v.y[WATER] + vn.y[WATER]));
        let r = p.mats[WATER].manning;
        let shear = p.mats[WATER].rho * p.g * r * r * speed * speed / pow(h, 1.0 / 3.0);
        let lift = select(0.0, p.erode * max(shear - p.mats[CARRIED].lift_pa, 0.0) * p.dt / UNIT, LIFTS && shield(s) <= FILM);
        let sink = min(p.mats[CARRIED].fall * p.dt / h, 1.0) * f32(q[SILT]);
        let room = max(3 * (s.h[WATER] / 10) - q[SILT], 0);
        let d = clamp(whole(lift - sink, i), -q[SILT], min(s.h[CARRIED], room));
        let denied = min(lift - sink, f32(s.h[CARRIED])) - f32(room); if denied > 1.0 { limited(SILTED, denied); }
        s.h[CARRIED] -= d; q[SILT] += d;
    } else { s.h[CARRIED] += q[SILT]; q[SILT] = 0; }
    if loose(s) == 0 { s.rock += q[CEMENT]; q[CEMENT] = 0; }
    // Ground that thinned or washed away lets go of the water it can no longer hold.
    let spill = max(q[SOAK] - gaps(s, q[CEMENT]), 0);
    if spill > 0 {
        let salt = cargo(q[BRINE], f32(spill) / f32(q[SOAK]), true, i + 47u); let all = min(select(salt, q[BRINE], spill == q[SOAK]), q[BRINE]);
        q[BRINE] -= all; q[SALT] += all; q[SOAK] -= spill; s.h[WATER] += spill;
    }
    if top(s) > TOO_HIGH || max(q[HOT], max(abs(q[WARM]), q[THAW])) > TOO_HOT { book(STRAINED, 1u); }
    ask(0u, c, notes_of(s, q));
    }
    workgroupBarrier();
    if live && all(l.xy == vec2(0u)) { fetch(0u, tile_of(c)); }
    storageBarrier(); workgroupBarrier();
    if !live { return; }
    put(c, s, q);
    // Only ground about to fall asleep needs to leave a note of what its answer rested on.
    if atomicLoad(&tiles[tile_of(c)].calm) + 2u >= p.rest.x { stance[at(c)] = stance_of(s, q); }
    if busy { wake(c); }
}

// ---- solid things ----

// A thing with a height (`tall`) takes up room in whatever flows, and that carries, drags and holds it. One without is weight on
// top of the columns under it, and nothing more. Then whether it stands, sinks or floats is left to the
// motion law: matter that cannot hold the weight is squeezed out from under it, and water leaves until it floats.

const REACH = 16u;                  // a thing and one cell around it must fit in this many cells
/// One column under or beside a thing: height above its underside, depth over density of what lies on the rock, whether
/// that is moving, the most it can press back (Pa), the area it bears on, its slope, whether it keeps a shape of its own, and
/// how well the thing touches it, 0 to 1.
struct Prop { top: f32, soft: f32, flows: f32, most: f32, area: f32, slope: vec2<f32>, firm: f32, touch: f32, wet: f32, stream: vec2<f32>, sea: vec2<f32>, lifts: f32, grabs: vec2<f32> }
/// How it holds sideways: friction, stickiness (Pa), viscous drag (Pa s/m) and density if it is a liquid.
struct Hold { mu: f32, stick: f32, thick: f32, liquid: f32, mass: vec2<f32>, flow: vec2<f32> }
var<workgroup> props: array<Prop, 256>;
var<workgroup> holds: array<Hold, 256>;
var<workgroup> seas: array<vec2<f32>, 256>;  // surface of what flows round a body, and how much it counts
var<workgroup> level: f32;                    // the surface it lies in
var<workgroup> wall: array<atomic<u32>, 4>;   // is there a step too high to ride over: right, left, down, up
var<workgroup> bedrocks: array<i32, 256>;   // rock level under each thread's cell, for the unilateral floor
var<workgroup> fall_to: f32;                  // vertical speed after the step
var<workgroup> spring: vec3<f32>;             // stiffness, damping (both Pa/m), and sag after the last step
var<workgroup> ease_off: f32;                 // how far the spring was let out this step
var<workgroup> surge: vec2<f32>;              // change of speed of the water it swims in
var<workgroup> kick: vec2<f32>;               // change of speed of the loose matter it stands on
var<workgroup> blow: f32;                     // energy spent on bare rock by a sudden stop, J/m2

/// Pressure of one column once the thing has moved up by `rise`. The spring is only a means to find out which load the
/// ground can bear. Its sag is taken out of the height that is reported.
fn presses(a: Prop, rise: f32) -> f32 {
    let sag = a.top - rise;
    return select(0.0, clamp(a.touch * (spring.x * sag + spring.y * (sag - spring.z)), 0.0, a.most), sag > 0.0);
}
/// Buried rock bears: a Winkler foundation on the rock under the cell, in parallel with the loose
/// spring. `dz` is the anchor minus the rock top in units (exact i32 first, so raised worlds keep
/// precision); `give` is last step's sag, so anchor plus give is the underside; `rise` is this round's
/// travel, so the force sees the candidate position and stays bracketable in the bisection. The elastic
/// part keys to the underside (static support: a body resting on rock feels the base; silent while it
/// rides above it). Capped at the cell's crushing strength; the cap only binds hundreds of metres deep,
/// where no live body belongs. Rock never thins, so no follow-stability cap applies; the loose spring
/// is untouched. Dissipation of fast rock approaches lives in the anchor brake below, not here.
const ROCK_C = 3.0;
const ROCK_BRAKE = 0.35;
fn rock_bearing(dz: i32, give: f32, rise: f32, slab: f32, dx: f32, most: f32) -> f32 {
    let pen = max(0.0, -(f32(dz) * UNIT + give + rise));
    if pen <= 0.0 { return 0.0; }
    return min(ROCK_C * slab / dx * pen, most);
}
/// The contact law of slide() for a single contact: what a push `w` leaves after it met `hold` and `drag`.
fn met(w: vec2<f32>, m: f32, hold: f32, drag: f32) -> vec2<f32> {
    let size = length(w);
    if size <= hold { return w; }
    return w / size * (hold + drag * (size - hold) / (m + drag));
}

/// Matter that a body can be in rather than on: it has no friction of its own and is not frozen.
fn flows(k: u32, s: Cell, q: array<i32, 9>) -> bool { return k < SNOW && p.mats[k].mu == 0.0 && !(k == WATER && strength(WATER, s, q) > 0.0); }
/// Snow on water floats while it weighs less than the water that would take its place. Then it holds a body by its strength, not
/// as ground does.
fn snow_afloat(s: Cell, q: array<i32, 9>) -> bool {
    return s.h[SNOW] > FILM && s.h[WATER] > FILM && flows(WATER, s, q) && p.mats[SNOW].rho * f32(s.h[SNOW]) < p.mats[WATER].rho * f32(s.h[WATER]);
}
fn bare_of(c: vec2<i32>, first: vec2<i32>, last: vec2<i32>, mid: vec2<i32>, rock: i32, b: Thing) -> f32 {
    let o = vec2(select(0, select(1, -1, c.x < first.x), c.x < first.x || c.x > last.x), select(0, select(1, -1, c.y < first.y), c.y < first.y || c.y > last.y));
    return f32(rock - b.z) * UNIT - b.give - goes_on(c, o, mid).y;
}
/// How far the ground goes on rising past `c` in direction `o`, m: the smaller of the steps before and after it. A slope goes
/// on, a ledge does not. x for all solid ground, y for rock alone.
fn goes_on(c: vec2<i32>, o: vec2<i32>, mid: vec2<i32>) -> vec2<f32> {
    if !inside(c - o) || !inside(c + o) { return vec2(0.0); }
    let a = near(c - o, mid); let b = near(c, mid); let e = near(c + o, mid);
    return UNIT * vec2(f32(max(min(solid_top(b) - solid_top(a), solid_top(e) - solid_top(b)), 0)), f32(max(min(b.rock - a.rock, e.rock - b.rock), 0)));
}

@compute @workgroup_size(16, 16)
fn press(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>, @builtin(local_invocation_index) j: u32) {
    if awake.paused == 1u { return; }
    let n = g.x; var b = things[n]; let there = b.mass > 0.0;   // no mass: it has been taken away, and only its weight is left to lift
    let mid = clamp(vec2<i32>(b.at / p.dx), vec2(0), vec2<i32>(p.size) - 1);
    // Take last step's weight away before putting down this step's.
    let was = vec2<i32>(vec2(b.spot & 65535u, b.spot >> 16u) + l.xy);
    // A body with a height lies in what flows round it. The surface there is that of the ring of columns just outside it, where it
    // presses on nothing; if there is none, that of the columns under it, with the room it takes, which they keep as load.
    if b.tall > 0.0 {
        let f = vec2<i32>(floor((b.at - b.half) / p.dx)); let e = vec2<i32>(ceil((b.at + b.half) / p.dx)) - 1; let c = f - 1 + vec2<i32>(l.xy); seas[j] = vec2(0.0);
        if inside(c) && all(c <= e + 1) {
            let s = near(c, mid); let q = held_at(c); var k = N; for (var i = 0u; i < N; i++) { if s.h[i] > FILM { k = i; } }
            let own = all(c >= f) && all(c <= e);
            if k < N && (flows(k, s, q) || snow_afloat(s, q)) { seas[j] = vec2(f32(top(s)) * UNIT + select(0.0, stood(s) / p.mats[k].rho, own), select(1.0, 1e-6, own)); }
        }
        workgroupBarrier();
        if j == 0u { var a = vec2(0.0); for (var i = 0u; i < 256u; i++) { a += vec2(seas[i].x * seas[i].y, seas[i].y); } level = a.x / max(a.y, 1e-12); }
    }
    storageBarrier(); workgroupBarrier();
    var before = 0u;
    if inside(was) { let i = kind_of(was); before = bitcast<u32>(stock[i]) >> 2u; stock[i] &= 3; }
    storageBarrier();
    // Cells whose middle lies under it, or the nearest one if it is smaller than a cell. Its weight always rests on its true area.
    let lo = vec2<i32>(ceil((b.at - b.half) / p.dx - 0.5)); let hi = max(vec2<i32>(ceil((b.at + b.half) / p.dx - 0.5)) - 1, lo);
    var first = lo; var last = hi; if b.tall > 0.0 { first = vec2<i32>(floor((b.at - b.half) / p.dx)); last = max(vec2<i32>(ceil((b.at + b.half) / p.dx)) - 1, first); }
    for (var i = 0u; i < 2u; i++) { if 2.0 * b.half[i] < p.dx && b.tall == 0.0 { first[i] = mid[i]; last[i] = mid[i]; } }
    let c = first - 1 + vec2<i32>(l.xy);
    let whole_area = 4.0 * b.half.x * b.half.y; let count = f32((last.x - first.x + 1) * (last.y - first.y + 1));
    let mine = there && inside(c) && all(c >= first) && all(c <= last);
    var a = Prop(-1e6, 0.0, 0.0, 0.0, 0.0, vec2(0.0), 0.0, 1.0, 0.0, vec2(0.0), vec2(0.0), 0.0, vec2(0.0)); var h = Hold();
    var s = Cell(); var k = N; var swims = 0u; let slab = b.mass * p.g / whole_area;
    if l.x == 0u && l.y < 4u { atomicStore(&wall[l.y], 0u); }
    workgroupBarrier();
    if inside(c) {
        s = near(c, mid); let q = held_at(c);
        bedrocks[j] = s.rock;
        for (var i = 0u; i < N; i++) { if s.h[i] > FILM { k = i; } }
        let deep = f32(top(s) - s.rock) * UNIT;
        // A point narrower than a cell goes through a skin of grains thinner than itself, such as its own chips.
        if pored(k) && 2.0 * max(b.half.x, b.half.y) < p.dx && deep < min(b.half.x, b.half.y) { k = N; }
        let ice = k == WATER && strength(WATER, s, q) > 0.0;
        let dives = b.tall > 0.0 && k < N && (flows(k, s, q) || snow_afloat(s, q)); var ground = top(s);
        if dives {
            let over = max(min(b.at + b.half, vec2<f32>(c + 1) * p.dx) - max(b.at - b.half, vec2<f32>(c) * p.dx), vec2(0.0)); let base = over.x * over.y;
            let under = f32(b.z) * UNIT + b.give; let wide = b.half.x + b.half.y; let part = base / whole_area;
            let v = vel_at(c); let w = vel_at(c - vec2(1, 0)); let n = vel_at(c - vec2(0, 1)); let runs = tiles[tile_of(c)].stamp == awake.clock;
            let e = c + vec2(1, 0); let d = c + vec2(0, 1); var i = k;
            loop {
                let m = p.mats[i]; let up = select(f32(ground) * UNIT, max(level - f32(top(s) - ground) * UNIT, f32(ground - s.h[i]) * UNIT), i == k || (i == WATER && k == SNOW)); ground -= s.h[i];
                let long = max(min(up, under + b.tall) - max(f32(ground) * UNIT, under), 0.0);
                if long > 0.0 && base > 0.0 {
                    swims |= 1u << i;
                    let mass = m.rho * base * long; let run = 0.5 * vec2(v.x[i] + w.x[i], v.y[i] + n.y[i]);
                    a.wet += base * long; a.lifts += mass; a.stream += mass * run;
                    // Strength and thickness: 5.14 times under a base (Prandtl), 9 times against a side (Broms), and along its skin.
                    let holds = m.yield_pa + strength(i, s, q) + m.eta * length(b.speed - vec3(b.stride + run, 0.0)) / wide;
                    a.grabs += holds * vec2(9.0 * wide * long * part, 4.0 * wide * long * part + select(0.0, 5.14 * base, f32(ground) * UNIT <= under));
                    let unit = 0.5 * m.rho * UNIT * p.dx * p.dx;
                    if runs { if inside(e) { a.sea.x += unit * f32(s.h[i] + layer_at(e, i)); } if inside(d) { a.sea.y += unit * f32(s.h[i] + layer_at(d, i)); } }
                }
                if i == 0u || !flows(i - 1u, s, q) { break; } i -= 1u;
            }
            k = N; for (var i = 0u; i < SNOW; i++) { if s.h[i] > FILM && !flows(i, s, q) { k = i; } }
        }
        a.top = f32(ground - b.z) * UNIT;
        if k < N {
            a.soft = (deep - f32(top(s) - ground) * UNIT) / p.mats[k].rho;
            let v = vel_at(c); let w = vel_at(c - vec2(1, 0)); let n = vel_at(c - vec2(0, 1));
            a.flows = f32(max(max(abs(v.x[k]), abs(v.y[k])), max(abs(w.x[k]), abs(n.y[k]))) > UNIT * f32(p.rest.z));
        }
        if mine {
            a.area = whole_area / count;
            a.firm = f32(k == N || pored(k) || k == SNOW || ice);
            a.most = tall(0.84) * p.rock_pa[s.kind & 3u];
            if k < N {
                a.most = 1e30; if !pored(k) && k != SNOW && !ice { a.most = 3.0 * slab; }
                h.mu = p.mats[k].mu; h.stick = p.mats[k].yield_pa + strength(k, s, q);
                if pored(k) { h.mu *= wet_grip(k, full(s, q[SOAK], q[CEMENT])); }
                if p.mats[k].mu == 0.0 && !ice { h.liquid = p.mats[k].rho; h.thick = 3.0 * p.mats[k].eta / max(f32(s.h[k]) * UNIT, 1e-3); }
                if ice { h.mu = p.mats[WATER].slick; }
                // Only running tiles can be pushed along; the rest stands for the ground.
                if tiles[tile_of(c)].stamp == awake.clock {
                    let e = c + vec2(1, 0); let d = c + vec2(0, 1); let unit = 0.5 * p.mats[k].rho * UNIT * p.dx * p.dx;
                    if inside(e) { h.mass.x = unit * f32(s.h[k] + layer_at(e, k)); h.flow.x = vel[pages[tile_of(c) * 32u + k] * 512u + spot(c)]; }
                    if inside(d) { h.mass.y = unit * f32(s.h[k] + layer_at(d, k)); h.flow.y = vel[pages[tile_of(c) * 32u + k] * 512u + 256u + spot(c)]; }
                }
            }
            // Slope of what it stands on. Counting the neighbours outside gives what presses on its sides too, and makes
            // this exactly the push that the motion law gives the matter. A step in the rock is not a slope, and a steep side of
            // loose ground leans on it no harder than a slope it can keep.
            for (var i = 0u; i < 2u; i++) {
                var o = vec2(0); o[i] = 1; var z = vec2(ground);
                for (var e = 0u; e < 2u; e++) {
                    let d = c + select(-o, o, e == 1u); if !inside(d) { continue; }
                    let t = near(d, mid); let most = i32(0.6 * p.dx / UNIT); let far = c + select(o, -o, e == 1u); var bend = 0; if inside(far) { bend = t.rock + near(far, mid).rock - 2 * s.rock; } let step = solid_top(t) - solid_top(s) + t.h[SNOW] - s.h[SNOW];
                    if abs(t.rock - s.rock) < most && abs(step) > most { limited(STEEP, f32(abs(step) - most)); }
                    if abs(t.rock - s.rock) >= most && inside(far) && abs(bend) < most { z[e] = select(top(t), solid_top(t), dives); } // steep, but it goes on: a slope
                    if abs(t.rock - s.rock) < most { z[e] = select(top(t) - step, ground, dives) + clamp(step, -most, most); }
                }
                a.slope[i] = f32(z.y - z.x) * UNIT / (2.0 * p.dx);
            }
        } else if all(c <= last + 1) {
            let o = vec2(select(0, select(1, -1, c.x < first.x), c.x < first.x || c.x > last.x), select(0, select(1, -1, c.y < first.y), c.y < first.y || c.y > last.y)); let on_top = goes_on(c, o, mid);
            // Loose ground beside it bears up to what it can sideways (Rankine), from nothing as it is no higher than the thing.
            let up = f32(solid_top(s) - b.z) * UNIT - b.give - on_top.x; let bare = f32(s.rock - b.z) * UNIT - b.give - on_top.y;
            var w = 0.0; var mu = 0.0; var weak = 0.0; let q = held_at(c);
            for (var i = 0u; i < 4u; i++) { let m = p.mats[i].rho * f32(s.h[i]); w += m; mu += m * p.mats[i].mu; weak += f32(s.h[i]) * (p.mats[i].yield_pa + strength(i, s, q)); }
            let high = min(max(up, 0.0), f32(solid_top(s) - s.rock) * UNIT); let thick = max(f32(solid_top(s) - s.rock), 1.0);
            mu = mu / max(w, 1e-9); let root = mu + sqrt(1.0 + mu * mu);
            a.firm = 0.0; a.soft = 0.0; if k < N { a.soft = f32(top(s) - s.rock) * UNIT / p.mats[k].rho; }
            h.stick = (0.5 * w / thick * p.g * root * root * high * high + 2.0 * weak / thick * root * high) * p.dx;
            h.mu = -1.0; if bare <= 0.6 * p.dx { if c.x > last.x || c.x < first.x { h.flow.x = select(-1.0, 1.0, c.x > last.x); } if c.y > last.y || c.y < first.y { h.flow.y = select(-1.0, 1.0, c.y > last.y); } }
        }
        if !mine && all(c <= last + 1) && bare_of(c, first, last, mid, s.rock, b) > 0.6 * p.dx {
            let row = c.y >= first.y && c.y <= last.y; let line = c.x >= first.x && c.x <= last.x;
            if row { atomicStore(&wall[select(1u, 0u, c.x > last.x)], 1u); }
            if line { atomicStore(&wall[select(3u, 2u, c.y > last.y)], 1u); }
        }
    }
    props[j] = a; holds[j] = h;
    workgroupBarrier();
    if j == 0u && there {
        // The stiffest spring that the matter in and around the footprint can follow, and just enough damping to stop it
        // without a bounce. Where matter flows the two share that limit, or they would shake each other. One spring for
        // the whole thing: if each column had its own, thinning ground would stiffen it and make energy.
        var soft = 0.0; var flows = false;
        for (var i = 0u; i < 256u; i++) { soft = max(soft, props[i].soft); flows = flows || (props[i].area * props[i].flows > 0.0); }
        let stiff = min(0.12 * (p.dx / p.dt) * (p.dx / p.dt) / max(soft, 1e-9), 1e9);
        var damp = 2.0 * sqrt(stiff * b.mass / whole_area) / p.dt; if flows { damp = min(damp, stiff); }
        // The spring keeps its length, not its load: when the ground changes, the force changes with it, as a spring
        // does. Shifting the ground to preserve the load teleported the reported height by metres once the (z, give)
        // split had drifted, which is what threw crates off changing ground. So there is no retune shift at all.
        ease_off = 0.0; b.stiff = stiff; spring = vec3(stiff, damp, b.give);
        for (var i = 0u; i < 256u; i++) { props[i].top -= ease_off; }
        // It is stiff and stays level, so on ground that keeps a shape it rests on the high points. Liquids level themselves.
        // The rank fade is a rigid-plane approximation: past half a cell it assigns literally zero contact,
        // which is unphysical (a spring's influence does not vanish discontinuously) and numerically singular
        // (total -> 0 divides the gauge by near-zero, and the anchor free-falls through its own pit). The
        // floor keeps the approximation's spirit — high points still dominate four to one — while bounding its
        // error: no cell under the body is ever completely out of contact. Pit floors keep quarter support,
        // so sunk bodies stay engaged; dips under a spanning body still fade toward the floor.
        var high_point = -1e6;
        for (var i = 0u; i < 256u; i++) { if props[i].area > 0.0 { high_point = max(high_point, props[i].top); } }
        for (var i = 0u; i < 256u; i++) { if props[i].firm > 0.0 { props[i].touch = max(clamp(1.0 - (high_point - props[i].top) / (0.5 * p.dx), 0.0, 1.0), 0.25); } }
        // TRIALLED AND REVERTED (Dec 2026): a body-side viscous damper toward half critical fixed the
        // launch energy but voided legitimate drop energy indiscriminately — sand press 38cm -> 7cm,
        // water 38cm -> 23cm — because a body-side damper cannot tell created jiggle energy (which must
        // not exist) from drop energy (which belongs in matter as compaction/splash, booked). Dissipation
        // must live in the matter response with a ledger entry, not in the body solve. See rest-lane.
        // Vertical: the one speed at which its weight, its push and the ground agree. More speed down always meets more resistance.
        // Water carries the part of it that is under water, and drags on it from every side (a blunt body, Cd about 1).
        // The water it must take along counts as half its own volume.
        var wet = 0.0; var lifts = 0.0; var stream = vec2(0.0); var grabs = vec2(0.0);
        for (var i = 0u; i < 256u; i++) { wet += props[i].wet; lifts += props[i].lifts; stream += props[i].stream; grabs += props[i].grabs; }
        stream /= max(lifts, 1e-9); let heavy = b.mass + 0.5 * lifts; let thick_of = lifts / max(whole_area * b.tall, 1e-9);
        var free = b.speed.z + (b.push.z - b.mass * p.g + p.g * lifts) / heavy * p.dt;
        free = sign(free) * max(abs(free) - grabs.y / heavy * p.dt, 0.0);
        free /= 1.0 + 0.5 * whole_area * min(4.0 * thick_of, lifts / max(wet, 1e-9)) * abs(b.speed.z) / heavy * p.dt;
        var low = free; var high = free;
        for (var i = 0u; i < 256u; i++) { if props[i].area > 0.0 { high = max(high, props[i].top / p.dt); } }
        // Anchor brake: a dive puts the anchor through rock while the body rides high, and only the
        // anchor's crossing dissipates it. Constant across rounds (from the free trajectory, not each
        // round's velocity, so it cannot distort the solve): kills about half the approach speed per step
        // while the anchor is through rock, nothing at rest or in slow presses. Gated on speed as well as
        // position, so quasi-static presses never feel it. Dissipative only (into immovable rock, which
        // books nothing), so it can never create energy however the rounds probe.
        var rockbrake = 0.0;
        // Speed-gated on the anchor crossing rock: a quasi-static press sinks centimetres per step and
        // never feels this (its free velocity stays far above the gate); a real impact arrives metres per
        // step. The gate has operating margin on both sides — the press lives near -0.1, impacts arrive
        // past -2 — so unlike a depth gate it cannot flicker into a hover governor. Fires through the
        // whole dive including below cleared rock, so the anchor cannot outrun the dissipation the way a
        // loose-cover gate lets it. Motion-only (unbooked): it fires in fast transients the matter cannot
        // follow in a step anyway, and quasi-static load stays fully booked so the ground yields under it.
        // Bare rock impacts keep their booked blow-to-chip path: the brake slows the arrival, the blow
        // still books the stopped energy.
        if free < -2.0 {
            let step = i32(free * p.dt / UNIT);
            for (var i = 0u; i < 256u; i++) { if props[i].area > 0.0 && b.z + step <= bedrocks[i] { rockbrake += props[i].area; } }
            rockbrake *= ROCK_BRAKE * (ROCK_C * slab / p.dx) * -free;
        }
        for (var r = 0u; r < 26u; r++) {
            let v = 0.5 * (low + high); var lift = rockbrake;
            for (var i = 0u; i < 256u; i++) { lift += (presses(props[i], v * p.dt) + rock_bearing(b.z - bedrocks[i], spring.z, v * p.dt, slab, p.dx, props[i].most)) * props[i].area; }
            if b.mass * (v - free) < lift * p.dt { low = v; } else { high = v; }
        }
        // The rock force joins the bisection through the candidate travel, so the solved velocity feels
        // it: rock and spring split the weight instead of stacking past it, and friction stays at grip
        // times weight. A position-only rock term welded bodies to bare rock. The loose spring is untouched,
        // so rest on deep ground behaves identically; only bodies whose underside reaches rock feel the
        // Winkler base. Rock must push, not just block: a velocity floor trialled earlier pinned the anchor
        // without developing force and left bodies hovering.
        fall_to = high;
        // A blow is over long before the step is, so its force never shows. Its energy does.
        var bare = 0.0; for (var i = 0u; i < 256u; i++) { if props[i].soft == 0.0 && presses(props[i], high * p.dt) + rock_bearing(b.z - bedrocks[i], spring.z, high * p.dt, slab, p.dx, props[i].most) > 0.0 { bare += props[i].area; } }
        blow = 0.0; if bare > 0.0 && b.speed.z < 0.0 { blow = max(0.5 * b.mass * (b.speed.z * b.speed.z - high * high) / bare, 0.0); }
        // Sideways: first against loose matter, which is pushed along, then against bare rock.
        var force = b.push.xy; var hold = 0.0; var firm = 0.0; var drag = 0.0; var mass = vec2(0.0); var flow = vec2(0.0); var sag = 0.0; var total = 0.0;
        for (var i = 0u; i < 256u; i++) {
            let a = props[i]; if a.area == 0.0 { continue; }
            let rockpa = rock_bearing(b.z - bedrocks[i], spring.z, high * p.dt, slab, p.dx, a.most);
            let pa = presses(a, high * p.dt) + rockpa; if pa == 0.0 { continue; }
            let h = holds[i]; force -= pa * a.area * a.slope; total += pa * a.area;
            sag += (pa - rockpa) * a.area * (a.top - high * p.dt) + rockpa * a.area * (f32(bedrocks[i] - b.z) * UNIT - high * p.dt);
            let draft = select(0.0, pa / (max(h.liquid, 1.0) * p.g), h.liquid > 0.0); let side = 2.0 * (b.half.x + b.half.y) * draft / count;
            let grip = (min(b.grip, select(h.mu, b.grip, h.stick > 0.0)) * pa) * f32(h.liquid == 0.0);
            let holds_here = min(grip, h.mu * pa + h.stick) * a.area + select(0.0, h.stick * (a.area + 2.0 * side), h.liquid > 0.0);
            if min(h.mass.x, h.mass.y) > 0.0 {
                hold += holds_here; mass += h.mass; flow += h.mass * h.flow;
                drag += h.thick * a.area + 0.25 * h.liquid * side * length(b.speed.xy - b.stride - h.flow);
            } else { firm += select(holds_here, b.grip * pa * a.area, h.stick + h.mu == 0.0 && h.liquid == 0.0); }
        }
        var v = b.speed.xy + force / b.mass * p.dt; kick = vec2(0.0); surge = vec2(0.0);
        if min(mass.x, mass.y) > 0.0 {
            let m = 1.0 / (1.0 / b.mass + 1.0 / min(mass.x, mass.y));
            let give = met((v - b.stride - flow / mass) * m, m, hold * p.dt, drag * p.dt);
            v -= give / b.mass; kick = give / mass;
        }
        if wet > 0.0 { var sea = vec2(0.0); for (var i = 0u; i < 256u; i++) { sea += props[i].sea; } let was = v; let u = v - b.stride - stream; let c = 0.5 * (b.half.x + b.half.y) * b.tall * thick_of * length(u) / heavy * p.dt; v -= u * c / (1.0 + c);
            let left = v - b.stride - stream; v -= left * min(grabs.x / heavy * p.dt / max(length(left), 1e-9), 1.0); surge = select(vec2(0.0), heavy * (was - v) / max(sea, vec2(1e-9)), sea > vec2(0.0)); }
        v -= met((v - b.stride) * b.mass, b.mass, firm * p.dt, 0.0) / b.mass;
        var side = vec4(0.0);
        for (var i = 0u; i < 256u; i++) { let h = holds[i]; if h.mu != -1.0 || (h.flow.x != 0.0 && h.flow.y != 0.0) { continue; }
            if h.flow.x > 0.0 { side.x += h.stick; } if h.flow.x < 0.0 { side.y += h.stick; } if h.flow.y > 0.0 { side.z += h.stick; } if h.flow.y < 0.0 { side.w += h.stick; } }
        let against = vec2(select(side.y, side.x, v.x > 0.0), select(side.w, side.z, v.y > 0.0)) * p.dt / b.mass;
        v = sign(v) * max(abs(v) - against, vec2(0.0));
        // A step too high to ride over stops it. It must be pushed or lifted over.
        if (v.x > 0.0 && atomicLoad(&wall[0]) == 1u && b.at.x + b.half.x + v.x * p.dt > (f32(last.x) + 1.5) * p.dx) || (v.x < 0.0 && atomicLoad(&wall[1]) == 1u && b.at.x - b.half.x + v.x * p.dt < (f32(first.x) - 0.5) * p.dx) { v.x = 0.0; }
        if (v.y > 0.0 && atomicLoad(&wall[2]) == 1u && b.at.y + b.half.y + v.y * p.dt > (f32(last.y) + 1.5) * p.dx) || (v.y < 0.0 && atomicLoad(&wall[3]) == 1u && b.at.y - b.half.y + v.y * p.dt < (f32(first.y) - 0.5) * p.dx) { v.y = 0.0; }
        // Ground that keeps its shape moves a thing out of itself, but it stands still, so it gives it no speed upwards.
        var kept = 0.0; for (var i = 0u; i < 256u; i++) { if props[i].firm > 0.0 { kept += (presses(props[i], high * p.dt) + rock_bearing(b.z - bedrocks[i], spring.z, high * p.dt, slab, p.dx, props[i].most)) * props[i].area; } }
        b.speed = vec3(v, select(high, min(high, max(free, 0.0)), kept > 0.5 * total)); b.bears = total; if total == 0.0 && b.tall > 0.0 { ease_off = b.give; } b.give = select(0.0, sag / max(total, 1e-9), total > 0.0);
        if b.give > 0.1 * p.dx { limited(SAGS, b.give / UNIT); }
        b.at = clamp(b.at + v * p.dt, b.half, vec2<f32>(p.size) * p.dx - b.half);
    }
    workgroupBarrier();
    var chip = 0.0; var weight = 0u;
    if mine {
        let now = props[j]; let pa = presses(now, fall_to * p.dt) + rock_bearing(b.z - bedrocks[j], spring.z, fall_to * p.dt, slab, p.dx, now.most);
        if k < N && now.most < 1e29 {
            let sag = now.top - fall_to * p.dt; let over = now.touch * (spring.x * sag + spring.y * (sag - spring.z)) - now.most;
            if sag > 0.0 && over > 0.0 { limited(SOFT_PUSH, over * a.area * p.dt); }
        }
        weight = min(u32(pa * a.area / (p.g * p.dx * p.dx) * 4.0 + 0.5), 0x3fffffffu);
        if now.wet > 0.0 { weight = u32(now.lifts / (p.dx * p.dx) * 4.0 + 0.5); 
            for (var e = 0u; e < SNOW; e++) { let i = pages[tile_of(c) * 32u + e] * 512u; if i == 0u || !on(swims, e) { continue; }
                if now.sea.x > 0.0 { vel[i + spot(c)] += surge.x; } if now.sea.y > 0.0 { vel[i + 256u + spot(c)] += surge.y; } } }
        stock[kind_of(c)] |= bitcast<i32>(weight << 2u);
        if h.mass.x > 0.0 { let i = pages[tile_of(c) * 32u + k] * 512u; if i != 0u { vel[i + spot(c)] += kick.x; } }
        if h.mass.y > 0.0 { let i = pages[tile_of(c) * 32u + k] * 512u; if i != 0u { vel[i + 256u + spot(c)] += kick.y; } }
        // Pressed harder than it can bear, bare rock breaks as deep as the thing went in: 2 rock to 3 rubble. A blow goes
        // as deep as its energy lasts, less what the rock takes up as a spring (it is about 400 times stiffer than strong).
        if k == N && pa > 0.0 {
            chip = max(blow / now.most - sqrt(now.area) / 800.0, 0.0);
            if pa >= now.most { chip = max(chip, now.top - fall_to * p.dt - now.most / spring.x); }
        }
        if k == N && chip > 0.0 {
            let lot = p.mats[DEBRIS].lot.x; let d = min(i32(chip * a.area / (p.dx * p.dx) / UNIT), s.rock) / lot * lot;
            if d > 0 { stock[rock_of(c)] -= d; stock[layer_of(c, DEBRIS)] += turn(d, p.mats[LAVA].rho, p.mats[DEBRIS].rho, at(c) + 61u); appears(c, DEBRIS); book(CRACKED, u32(d)); wake(c); }
        }
    }
    props[j].area = select(0.0, chip, k == N);
    if weight > 0u && length(kick) > UNIT * f32(p.rest.z) { wake(c); }
    storageBarrier(); workgroupBarrier();
    // A changed weight can move sleeping ground.
    if inside(was) && abs(i32(before) - i32(bitcast<u32>(stock[kind_of(was)]) >> 2u)) > i32(before / 64u) + 1 { wake(was); }
    if j == 0u && !there { things[n].spot = 0xffffffffu; }
    if j == 0u && there {
        // Broken rock does not spring back, so the thing starts again from the new surface.
        var deep = 0.0; for (var i = 0u; i < 256u; i++) { deep = max(deep, props[i].area); }
        let now = clamp(vec2<i32>(b.at / p.dx), vec2(0), vec2<i32>(p.size) - 1);
        b.z += i32(round((fall_to * p.dt + deep + ease_off) / UNIT)) + (tiles[tile_of(mid)].ground - tiles[tile_of(now)].ground) * 1000000;
        b.spot = u32(max(first.x - 1, 0)) | (u32(max(first.y - 1, 0)) << 16u);
        things[n] = b;
    }
}

// ---- slow changes: heat, drying, minerals, healing. One tile in SLOW per step ----

const CP_WATER = 4186.0;

@compute @workgroup_size(16, 16)
fn warm(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let t = (g.y * 256u + g.x) * SLOW + awake.clock % SLOW;
    let live = t < across() * (p.size.y / SIDE) && awake.paused == 0u; var s = Cell(); var q: array<i32, 9>;
    let c = vec2<i32>(vec2(t % across(), t / across()) * SIDE + l.xy);
    let i = at(c); let dt = p.dt * f32(SLOW);
    if live {
    s = stock_at(c); q = held_at(c);
    // Lava loses heat to snow, water or sky, then freezes from what it can no longer hold.
    if s.h[LAVA] > 0 {
        let temp = lava_c(s.h[LAVA], q[HOT]); let k = temp + 273.0; let a = p.air_c + 273.0;
        let covered = s.h[WATER] > FILM || s.h[SNOW] > FILM;
        let watts = select(p.mats[LAVA].glow * 5.67e-8 * (k * k * k * k - a * a * a * a), 1000.0 * temp, covered);
        let melt = p.mats[LAVA].solid_c * p.mats[LAVA].rho * p.mats[LAVA].heat * f32(s.h[LAVA]) * UNIT / 100.0;
        let d = clamp(whole(min(watts * dt / 100.0, 1e9), i), 0, min(q[HOT], 1000000000) + i32(min(melt, 1e9)));
        q[HOT] -= d;
        if s.h[SNOW] > FILM { q[THAW] += d; } else if s.h[WATER] > FILM { q[WARM] += d; } else { book(HEAT_OUT, u32(d)); }
        if q[HOT] < 0 {
            // 10 units freeze and give back 108 of heat; their own warmth goes into the ground.
            let n = min((107 - q[HOT]) / 108, s.h[LAVA] / 10);
            let buried = i32(f32(q[HOT]) * (f32(10 * n) / f32(s.h[LAVA])));
            s.h[LAVA] -= 10 * n; s.rock += 10 * n; q[HOT] += 108 * n - buried;
            if s.h[LAVA] < 10 { s.rock += s.h[LAVA]; leave(q[HOT]); q[HOT] = 0; s.h[LAVA] = 0; }
            leave(buried); book(FROZEN, u32(n));
        }
    }
    // Snow: 100 units need 99 of heat and leave 30 of water, which weighs the same.
    if s.h[SNOW] >= 100 {
        let d = max(whole(max(0.3 * p.sun_w + 15.0 * p.air_c, 0.0) * dt / 100.0, i + 1u), 0);
        q[THAW] += d; book(HEAT_IN, u32(d));
        if s.h[WATER] > FILM { let e = max(q[WARM] / 8, 0); q[WARM] -= e; q[THAW] += e; }
        let n = min(q[THAW] / 99, s.h[SNOW] / 100);
        s.h[SNOW] -= 100 * n; s.h[WATER] += 30 * n; q[THAW] -= 99 * n; book(MELTED, u32(n));
    } else if q[THAW] > 0 { q[WARM] += q[THAW]; q[THAW] = 0; }
    // Water: what is hotter than boiling leaves as steam, 100 units for 2257 of heat.
    let boil = f32(s.h[WATER]) * UNIT * 1000.0 * CP_WATER;
    if f32(q[WARM]) > boil && s.h[WATER] >= 100 {
        let n = min(i32((f32(q[WARM]) - boil) / 2257.0), s.h[WATER] / 100);
        s.h[WATER] -= 100 * n; q[WARM] -= 2257 * n; book(STEAM, u32(n));
    }
    if s.h[WATER] < 100 { book(HEAT_OUT, u32(max(q[WARM], 0))); book(HEAT_IN, u32(max(-q[WARM], 0))); q[WARM] = 0; }
    else if s.h[SNOW] <= FILM {
        // Above melting, at melting, or below it: the same heat number says which.
        let ice = ICE * f32(s.h[WATER]); let w = f32(q[WARM]); let water_c = 100.0 / boil;
        let temp = select(select(0.0, (w + ice) * water_c * 2.0, w < -ice), w * water_c, w > 0.0);
        let d = whole(15.0 * (temp - p.air_c) * dt / 100.0, i + 2u);
        q[WARM] -= d; if d > 0 { book(HEAT_OUT, u32(d)); } else { book(HEAT_IN, u32(-d)); }
    }
    // Sunlight dries open water first, then the ground: 100 units leave for 2257 of heat.
    let loose = loose(s); let bare = s.h[SNOW] <= FILM && s.h[LAVA] <= FILM;
    if bare && p.sun_w > 0.0 {
        let n = max(whole(p.wet.z * p.sun_w * dt / 225700.0, i + 6u), 0);
        if s.h[WATER] >= 100 { let d = min(n, s.h[WATER] / 100); s.h[WATER] -= 100 * d; book(STEAM, u32(d)); book(HEAT_IN, u32(2257 * d)); }
        else if paste(s) <= FILM { let d = min(n, q[SOAK] / 100); q[SOAK] -= 100 * d; book(STEAM, u32(d)); book(HEAT_IN, u32(2257 * d)); }
    }
    // One mineral cycle, the same above and below ground. Water holds dissolved rock up to a limit.
    // Past it the rest crystallises: on bare rock as rock, between grains as cement that binds them.
    let holds = p.wet.y * p.mats[WATER].rho / p.mats[LAVA].rho;
    var grown = 0;
    let most = select(0, i32(holds * f32(s.h[WATER])), s.h[WATER] > FILM);
    if q[SALT] > most { if loose > 0 { grown = q[SALT] - most; } else { s.rock += q[SALT] - most; } q[SALT] = most; }
    else if loose + paste(s) + s.h[LAVA] <= FILM && s.h[WATER] > FILM {
        let part = 1.0 - exp(-p.dissolve[s.kind & 3u] * dt / (f32(s.h[WATER]) * UNIT));
        let d = clamp(whole(f32(most - q[SALT]) * part, i + 5u), 0, min(most - q[SALT], s.rock));
        s.rock -= d; q[SALT] += d;
    }
    let room = i32(holds * f32(q[SOAK]));
    if q[BRINE] > room { grown += q[BRINE] - room; q[BRINE] = room; }
    else if q[CEMENT] > 0 {
        let d = clamp(whole(f32(room - q[BRINE]) * (1.0 - exp(-p.wet.w * dt)), i + 8u), 0, min(room - q[BRINE], q[CEMENT]));
        q[CEMENT] -= d; q[BRINE] += d;
    }
    if grown > 0 {
        // New cement is whole; old cement keeps its cracks.
        for (var k = 0u; k < GRAINS; k++) {
            let b = (bond(q[BOND], k) * f32(q[CEMENT]) + f32(grown)) / f32(q[CEMENT] + grown) * 255.0;
            q[BOND] = bitcast<i32>((bitcast<u32>(q[BOND]) & ~(255u << byte_of(k))) | (u32(clamp(whole(b, i + 17u * k), 0, 255)) << byte_of(k)));
        }
        q[CEMENT] += grown;
    }
    // Grains whose gaps are nine tenths cement are rock again, and as heavy as before.
    if loose > 0 && f32(q[CEMENT]) > 0.9 * porous(s).x * f32(loose) {
        for (var k = 0u; k < GRAINS; k++) { let lot = p.mats[k].lot.y; let n = s.h[k] / lot * lot; s.h[k] -= n; s.rock += turn(n, p.mats[k].rho, p.mats[LAVA].rho, i + 59u + k); }
        s.rock += q[CEMENT]; q[CEMENT] = 0;
        s.h[WATER] += q[SOAK]; q[SALT] += q[BRINE]; q[SOAK] = 0; q[BRINE] = 0;
    }
    // Rest rebuilds bonds, each at its own rate.
    var bonds = bitcast<u32>(q[BOND]); let v = vel_at(c);
    for (var k = 0u; k < N; k++) {
        if k == LAVA || k == WATER || s.h[k] < FILM || p.mats[k].heal == 0.0 { continue; }
        if max(abs(v.x[k]), abs(v.y[k])) > UNIT * f32(p.rest.z) { continue; }
        let b = bond(q[BOND], k) * 255.0;
        let up = u32(clamp(whole(b + (255.0 - b) * (1.0 - exp(-p.mats[k].heal * dt)), i + 13u * k), 0, 255));
        bonds = (bonds & ~(255u << byte_of(k))) | (up << byte_of(k));
    }
    q[BOND] = bitcast<i32>(bonds);
    ask(0u, c, notes_of(s, q));
    }
    workgroupBarrier();
    if live && all(l.xy == vec2(0u)) { fetch(0u, t); }
    storageBarrier(); workgroupBarrier();
    if live { put(c, s, q); }
}

// ---- water under the ground: slow too ----

struct Wet { rock: i32, grains: array<i32, 3>, loose: i32, pool: i32, salt: i32, free: i32, head: i32, open: i32, ease: f32 }
var<workgroup> wet: array<Wet, 289>;
var<workgroup> creep: array<vec4<i32>, 256>;

fn wet_at(c: vec2<i32>, up: i32) -> Wet {
    if !inside(c) { return Wet(0, array(0, 0, 0), 0, 0, 0, 0, 0, -1, 0.0); }
    var s = stock_at(c); s.rock += up; let q = held_at(c); let f = full(s, q[SOAK], q[CEMENT]); let loose = loose(s); let grains = array(s.h[0], s.h[1], s.h[2]);
    // Paste and lava seal the ground. Open water presses on ground that is already full.
    let open = select(0, 1, s.h[WATER] > FILM && paste(s) + s.h[LAVA] <= FILM && (loose == 0 || f > 0.98));
    // Cement narrows the gaps (Kozeny and Carman): flow goes as gaps cubed over solid squared.
    let n = porous(s); let gap = n.x - min(f32(q[CEMENT]) / f32(max(loose, 1)), n.x);
    let ease = pow(gap / max(n.x, 1e-6), 3.0) * pow(n.y / (1.0 - gap), 2.0);
    if open == 1 { return Wet(s.rock, grains, loose, s.h[WATER], q[SALT], s.h[WATER], s.rock + loose + s.h[WATER], 1, ease); }
    return Wet(s.rock, grains, loose, q[SOAK], q[BRINE], max(q[SOAK] - gaps(s, q[CEMENT]) / 10, 0), s.rock + i32(f32(loose) * f), 0, ease);
}
/// How easily water crosses a column below height z, m2/s.
fn pass_under(w: Wet, z: i32) -> f32 {
    var up = z - w.rock; var sum = 0.0;
    for (var k = 0u; k < GRAINS; k++) { sum += p.mats[k].seep * f32(clamp(up, 0, w.grains[k])); up -= w.grains[k]; }
    return w.ease * UNIT * sum;
}
/// Darcy's law across one face: units of water and of the rock dissolved in it. Never enough to overshoot level.
fn darcy(a: Wet, b: Wet, seed: u32) -> vec2<i32> {
    if a.open < 0 || b.open < 0 || a.loose + b.loose == 0 || a.head == b.head { return vec2(0); }
    let fall = a.head - b.head;
    var giver = a; if fall < 0 { giver = b; }
    let rate = max(pass_under(a, giver.head), pass_under(b, giver.head)) * p.dt * f32(SLOW) / (p.dx * p.dx);
    let wants = whole(min(rate, 0.072) * f32(abs(fall)), seed); let q = min(wants, giver.free / 5);
    if rate > 0.072 { limited(SEEP_RATE, (rate - 0.072) * f32(abs(fall))); }
    if wants > q { limited(SEEP_SHARE, f32(wants - q)); }
    if q <= 0 { return vec2(0); }
    return select(-1, 1, fall > 0) * vec2(q, cargo(giver.salt, f32(q) / f32(giver.pool), true, seed + 31u));
}

/// One tile in every 8 x 8 block at a time, so no two neighbours ever run together
/// and each tile can settle its own right and lower edges with the next one.
@compute @workgroup_size(16, 16)
fn seep(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let slot = awake.clock % SLOW;
    let t = g.xy * 8u + vec2(slot % 8u, slot / 8u);
    let live = all(t < p.size / SIDE) && awake.paused == 0u;
    let c = vec2<i32>(t * SIDE + l.xy); let j = l.y * 17u + l.x;
    if live {
        wet[j] = wet_at(c, 0);
        if l.x == 15u { wet[j + 1u] = wet_at(c + vec2(1, 0), lift(c + vec2(1, 0), c)); }
        if l.y == 15u { wet[j + 17u] = wet_at(c + vec2(0, 1), lift(c + vec2(0, 1), c)); }
    }
    workgroupBarrier();
    if live { creep[l.y * 16u + l.x] = vec4(darcy(wet[j], wet[j + 1u], at(c)), darcy(wet[j], wet[j + 17u], at(c) + 7919u)); }
    workgroupBarrier();
    var own = Whole(); var right = Whole(); var lower = Whole(); let ex = vec2(1, 0); let ey = vec2(0, 1);
    let mine = creep[l.y * 16u + l.x]; let goes_right = live && l.x == 15u && mine.x != 0; let goes_down = live && l.y == 15u && mine.z != 0;
    if live {
        var west = vec2(0); var north = vec2(0); let none = vec2(0);
        if l.x > 0u { west = creep[l.y * 16u + l.x - 1u].xy; }
        if l.y > 0u { north = creep[(l.y - 1u) * 16u + l.x].zw; }
        own = seat(c, max(west, none) + max(north, none) + max(-mine.xy, none) + max(-mine.zw, none), max(-west, none) + max(-north, none) + max(mine.xy, none) + max(mine.zw, none), wet[j].open == 1, true);
        ask(0u, c, notes_of(own.s, own.q));
        if goes_right { right = seat(c + ex, max(mine.xy, none), max(-mine.xy, none), wet[j + 1u].open == 1, false); ask(1u, c + ex, notes_of(right.s, right.q)); }
        if goes_down { lower = seat(c + ey, max(mine.zw, none), max(-mine.zw, none), wet[j + 17u].open == 1, false); ask(2u, c + ey, notes_of(lower.s, lower.q)); }
    }
    workgroupBarrier();
    if live && all(l.xy == vec2(0u)) { let t = tile_of(c); fetch(0u, t); fetch(1u, t + 1u); fetch(2u, t + across()); }
    storageBarrier(); workgroupBarrier();
    if live { put(c, own.s, own.q); }
    if goes_right { put(c + ex, right.s, right.q); }
    if goes_down { put(c + ey, lower.s, lower.q); }
}
struct Whole { s: Cell, q: array<i32, 9> }
/// Settle one column's gains and losses of water (x) and dissolved rock (y).
fn seat(c: vec2<i32>, gain: vec2<i32>, loss: vec2<i32>, open: bool, drink: bool) -> Whole {
    let i = at(c); var s = stock_at(c); var q = held_at(c);
    if open { s.h[WATER] -= loss.x; q[SALT] -= loss.y; } else { q[SOAK] -= loss.x; q[BRINE] -= loss.y; }
    q[SOAK] += gain.x; q[BRINE] += gain.y;
    let cap = gaps(s, q[CEMENT]);
    if drink && lock(frozen(s.h[WATER], q[WARM])) == 0.0 && paste(s) + s.h[LAVA] <= FILM && cap > q[SOAK] && s.h[WATER] > 0 {
        var top = 0u; for (var k = 0u; k < GRAINS; k++) { if s.h[k] > 0 { top = k; } }
        let d = min(min(whole(p.mats[top].seep * p.dt * f32(SLOW) / UNIT, i + 3u), cap - q[SOAK]), s.h[WATER]);
        let salt = select(min(cargo(q[SALT], f32(d) / f32(s.h[WATER]), true, i + 41u), q[SALT]), q[SALT], d == s.h[WATER]);
        q[SOAK] += d; s.h[WATER] -= d; q[BRINE] += salt; q[SALT] -= salt;
    }
    let spill = max(q[SOAK] - cap, 0);
    if spill > 0 {
        let salt = select(min(cargo(q[BRINE], f32(spill) / f32(q[SOAK]), true, i + 43u), q[BRINE]), q[BRINE], spill == q[SOAK]);
        q[SOAK] -= spill; s.h[WATER] += spill; q[BRINE] -= salt; q[SALT] += salt;
    }
    return Whole(s, q);
}

// ---- may sleeping ground go on sleeping? ----

/// Would anything between two columns at rest be on the move by the next look? The same push and the same contacts as
/// moving ground, over one long step from rest, so whatever moves ground wakes it. Quiet speeds count as still.
/// Open water is left to its note, but it still leans on what lies below it.
fn stirs(s: Cell, hs: array<i32, 9>, t: Cell, ht: array<i32, 9>) -> bool {
    if s.rock - solid_top(t) > stands(s.kind) + 1 || t.rock - solid_top(s) > stands(t.kind) + 1 { return true; }
    let sat = both_full(s, hs, t, ht); let dt = p.dt * f32(SLOW); let fall = p.g * dt / p.dx * UNIT;
    var above = (stood(t) - stood(s)) / UNIT; let both = pairs(s, t); var zs = top(s); var zt = top(t); var free = Speeds();
    for (var i = 0u; i < N; i++) {
        let k = N - 1u - i; let rho = p.mats[k].rho + select(0.0, p.mats[k].pores * p.mats[WATER].rho * sat, pored(k));
        zs -= s.h[k]; zt -= t.h[k];
        if s.h[k] + t.h[k] > 0 {
            let m = meet(zs, s.h[k], zt, t.h[k]);
            var push = m.y - m.x + above / rho;
            if both && sinks(k) { push -= sunk(k, s, t, m); }
            free.v[k] = vec2(-fall * push, 0.0);
        }
        above += rho * f32(t.h[k] - s.h[k]);
    }
    // The first round of slide(), without its arrays, which cost far more here than the sum itself. Nothing passes
    // through a contact with no hold but a little drag, so what floats on one is left out of what bears on those below.
    var push = 0.0; var inertia = 0.0; var afloat = false; var w = walk(s, hs, t, ht);
    for (var i = 0u; i < N; i++) {
        let k = next_up(i, w); let b = contact(&w, k, s, hs, t, ht, free.v[k], dt);
        afloat = afloat || (b.mass > 0.0 && b.hold == 0.0);
        if !afloat { push += b.mass * b.free.x; inertia += b.mass; }
    }
    afloat = false; w = walk(s, hs, t, ht); var under = 0.0; var out = false;
    for (var i = 0u; i < N; i++) {
        let k = next_up(i, w); let b = contact(&w, k, s, hs, t, ht, free.v[k], dt);
        if b.mass == 0.0 { continue; }
        afloat = afloat || b.hold == 0.0;
        if afloat { push = b.mass * b.free.x; inertia = b.mass; }
        let bears = push - inertia * under;
        under += sign(bears) * max(abs(bears) - b.hold, 0.0) / (inertia + b.drag);
        push -= b.mass * b.free.x; inertia -= b.mass;
        out = out || (abs(under) > UNIT * f32(p.rest.z) && (k != WATER || b.hold > 0.0));
    }
    return out;
}

/// Runs on the tiles seep has just finished with, for the same reason: no two neighbours at once.
@compute @workgroup_size(16, 16)
fn doze(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let slot = awake.clock % SLOW;
    let t = g.xy * 8u + vec2(slot % 8u, slot / 8u);
    if any(t >= p.size / SIDE) || awake.paused == 1u { return; }
    let c = vec2<i32>(t * SIDE + l.xy);
    if tiles[tile_of(c)].stamp == awake.clock { return; }
    let s = stock_at(c); let q = held_at(c);
    let was = stance[at(c)]; let now = stance_of(s, q);
    if abs(now.y - was.y) > 50 || (now.y < 0) != (was.y < 0) || abs(now.x - was.x) > 1000 { wake(c); return; }
    let e = c + vec2(1, 0); let b = c + vec2(0, 1);
    if inside(e) && stirs(s, q, near(e, c), held_at(e)) { wake(c); return; }
    if inside(b) && stirs(s, q, near(b, c), held_at(b)) { wake(c); }
}

/// What an edit may bring to a column that has none yet.
fn brings(e: Edit) -> u32 {
    return bit(max(e.h[0], 0), 0u) | bit(max(e.h[1], 0), 1u) | bit(max(e.h[2], 0), 2u) | bit(max(e.h[3], 0), 3u) | bit(max(e.h[4], 0), 4u) | bit(max(e.h[5], 0), 5u) | bit(max(e.h[3], 0), GOODS + HOT)
        | bit(e.warm, GOODS + WARM) | bit(max(e.salt, 0), GOODS + SALT) | bit(max(e.soak, 0), GOODS + SOAK) | bit(max(e.cement, 0), GOODS + CEMENT) | bit(select(0, e.bond, e.bond != -1), GOODS + BOND);
}
@compute @workgroup_size(1)
fn fresh() { atomicStore(&awake.lacks, 0u); }
/// Room for edits, before they are made.
@compute @workgroup_size(64)
fn ready(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= arrayLength(&edits) || awake.paused == 1u { return; }
    let e = edits[id.x]; let t = tile_of(vec2<i32>(vec2(e.cell % p.size.x, e.cell / p.size.x))); let more = brings(e) & ~atomicLoad(&tiles[t].has);
    for (var j = 0u; j < 15u; j++) { if on(more, j) { take(t, j); } }
}

fn roomy(e: Edit) -> bool { return (brings(e) & ~atomicLoad(&tiles[tile_of(vec2<i32>(vec2(e.cell % p.size.x, e.cell / p.size.x)))].has)) == 0u; }
/// Only for lists that go in whole or not at all.
@compute @workgroup_size(64)
fn check(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x < arrayLength(&edits) && !roomy(edits[id.x]) { atomicStore(&awake.lacks, 1u); }
}

@compute @workgroup_size(64)
fn edit(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= arrayLength(&edits) { return; }
    let e = edits[id.x];
    let c = vec2<i32>(vec2(e.cell % p.size.x, e.cell / p.size.x));
    // No room: nothing is added, taken or booked.
    if awake.paused == 1u || atomicLoad(&awake.lacks) == 1u || !roomy(e) { book(REFUSED, 1u); return; }
    var s = stock_at(c); var q = held_at(c);
    var hot = i32((e.hot_c - p.mats[LAVA].solid_c) * p.mats[LAVA].rho * p.mats[LAVA].heat * f32(e.h[LAVA]) * UNIT / 100.0);
    if e.h[LAVA] < 0 {
        hot = -q[HOT];
        if -e.h[LAVA] < s.h[LAVA] { hot = clamp(i32(f32(q[HOT]) * (f32(e.h[LAVA]) / f32(s.h[LAVA]))), -abs(q[HOT]), abs(q[HOT])); }
    }
    q[HOT] += hot; leave(-hot);
    // Dug ground takes what lies between its grains with it.
    var out = 0; for (var k = 0u; k < GRAINS; k++) { out -= min(max(e.h[k], -s.h[k]), 0); }
    let dug = f32(out) / f32(max(loose(s), 1));
    for (var j = SOAK; j <= CEMENT; j++) {
        let d = clamp(i32(f32(q[j]) * dug), 0, q[j]);
        q[j] -= d; book(TAKEN + select(6u, WATER, j == SOAK), u32(d));
    }
    let glue = max(e.cement, 0); q[CEMENT] += glue; q[SALT] += max(e.salt, 0); book(6u, u32(glue + max(e.salt, 0)));
    let damp = max(e.soak, -q[SOAK]); q[SOAK] += damp;
    if damp > 0 { book(WATER, u32(damp)); } else { book(TAKEN + WATER, u32(-damp)); }
    let rock = max(e.rock, -s.rock);
    s.rock += rock;
    if rock > 0 { book(6u, u32(rock)); } else { book(TAKEN + 6u, u32(-rock)); }
    for (var k = 0u; k < N; k++) {
        let d = max(e.h[k], -s.h[k]);
        s.h[k] += d;
        if d > 0 { book(k, u32(d)); } else { book(TAKEN + k, u32(-d)); }
    }
    q[WARM] += e.warm;
    if e.warm > 0 { book(HEAT_IN, u32(e.warm)); } else { book(HEAT_OUT, u32(-e.warm)); }
    if e.bond != -1 { q[BOND] = e.bond; }
    if e.kind >= 0 { s.kind = (s.kind & ~3u) | u32(e.kind); }
    put(c, s, q);
    wake(c);
}
