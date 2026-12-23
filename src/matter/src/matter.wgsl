// The matter engine. Six loose layers lie on rock, bottom to top: rubble, sand,
// mud, lava, water, snow.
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
const RUBBLE = 0u; const SAND = 1u; const MUD = 2u; const LAVA = 3u; const WATER = 4u; const SNOW = 5u;
// Heat and cargo. The first seven travel. Lava heat, water heat, silt and dissolved rock go
// with their layer. Soak (water in the gaps between grains), brine (rock dissolved in it) and
// cement (rock that came out of it) go with rubble and sand.
const HOT = 0u; const WARM = 1u; const SILT = 2u; const SALT = 3u; const SOAK = 4u; const BRINE = 5u; const CEMENT = 6u; const THAW = 7u;
// How well rubble, sand, mud and snow are bonded, one byte each.
const BOND = 8u;

struct Material { rho: f32, mu: f32, yield_pa: f32, eta: f32, manning: f32, seep: f32, a: f32, b: f32, bond_pa: f32, snap: f32, heal: f32, cement_pa: f32 }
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
struct Cell { rock: i32, h: array<i32, 6>, kind: u32 }
struct Faces { x: array<f32, 6>, y: array<f32, 6> }
struct Moves { x: array<i32, 6>, y: array<i32, 6> }
struct Freight { x: array<i32, 7>, y: array<i32, 7> }   // what those moves carry; only meaningful where something moved
struct Share { part: array<f32, 6>, crack: i32, spare: u32 }  // spare: a bit for each layer keeping over half
struct Tile { calm: atomic<u32>, stamp: u32, ground: i32 }   // ground: height of the tile's floor, m
struct Awake { clock: u32, count: atomic<u32>, list: array<u32> }
struct Edit { cell: u32, rock: i32, h: array<i32, 6>, hot_c: f32, kind: i32, soak: i32, bond: i32, warm: i32, cement: i32, salt: i32 }

@group(0) @binding(0) var<uniform> p: Params;
@group(0) @binding(1) var<storage, read_write> stock: array<Cell>;
@group(0) @binding(2) var<storage, read_write> held: array<array<i32, 9>>;
@group(0) @binding(3) var<storage, read_write> vel: array<Faces>;
@group(0) @binding(4) var<storage, read_write> star: array<Faces>;
@group(0) @binding(5) var<storage, read_write> moved: array<Moves>;
@group(0) @binding(6) var<storage, read_write> share: array<Share>;
@group(0) @binding(7) var<storage, read_write> tiles: array<Tile>;
@group(0) @binding(8) var<storage, read_write> awake: Awake;
@group(0) @binding(9) var<storage, read_write> ledger: array<atomic<u32>, 42>;
@group(0) @binding(10) var<storage, read> edits: array<Edit>;
@group(0) @binding(11) var<storage, read_write> stance: array<vec2<i32>>;
@group(0) @binding(12) var<storage, read_write> freight: array<Freight>;
@group(1) @binding(0) var<storage, read_write> aimed: array<u32, 3>;

const UNIT = 1e-6;
const FILM = 50;
const COURANT = 0.5;
const ICE = 3.34;                   // heat to melt one unit of ice, in 100 J/m2
const SIDE = 16u;                   // tile side, cells
const SLOW = 64u;                   // heat runs on 1 tile in this many, with a longer step
// Ledger slots, each a 64-bit total: added and taken for the six layers and rock, then these.
const TAKEN = 7u; const STEAM = 14u; const HEAT_IN = 15u; const HEAT_OUT = 16u; const MELTED = 17u; const FROZEN = 18u; const CRACKED = 19u; const STRAINED = 20u;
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
fn near(o: vec2<i32>, c: vec2<i32>) -> Cell { var t = stock[at(o)]; t.rock += lift(o, c); return t; }
fn wake(c: vec2<i32>) { atomicStore(&tiles[tile_of(c)].calm, 0u); }
fn book(slot: u32, amount: u32) {
    if amount == 0u { return; }
    let old = atomicAdd(&ledger[2u * slot], amount);
    if old + amount < old { atomicAdd(&ledger[2u * slot + 1u], 1u); }
}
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

/// What `part` of a pool carries with it. Tiny flows round up or down in turn, so cargo keeps pace with
/// its carrier, but only where the giver keeps enough that rounding can never overdraw it.
fn cargo(pool: i32, part: f32, spare: bool, seed: u32) -> i32 {
    let x = f32(abs(pool)) * abs(part) * 0.999999;
    var n = i32(x);
    if spare && abs(pool) >= 20 { n = whole(x, seed); }
    return select(-n, n, (part > 0.0) == (pool > 0));
}

// ---- which tiles run ----

@compute @workgroup_size(1)
fn reset() { awake.clock += 1u; atomicStore(&awake.count, 0u); }

@compute @workgroup_size(256)
fn gather(@builtin(global_invocation_id) id: vec3<u32>) {
    let t = id.y * 65280u + id.x;
    let w = across(); let n = w * (p.size.y / SIDE);
    if t >= n { return; }
    let x = i32(t % w); let y = i32(t / w);
    for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) {
        let a = x + i; let b = y + j;
        if a < 0 || b < 0 || a >= i32(w) || b >= i32(n / w) { continue; }
        if atomicLoad(&tiles[u32(b) * w + u32(a)].calm) < p.rest.x {
            awake.list[atomicAdd(&awake.count, 1u)] = t;
            tiles[t].stamp = awake.clock;
            return;
        }
    } }
}

@compute @workgroup_size(256)
fn age(@builtin(global_invocation_id) id: vec3<u32>) {
    let t = id.y * 65280u + id.x;
    if t < across() * (p.size.y / SIDE) { atomicAdd(&tiles[t].calm, 1u); }
}

@compute @workgroup_size(1)
fn aim() { aimed[0] = 256u; aimed[1] = (atomicLoad(&awake.count) + 255u) / 256u; aimed[2] = 1u; }

fn cell_of(group: vec3<u32>, local: vec3<u32>) -> vec2<i32> {
    let i = group.y * 256u + group.x;
    if i >= atomicLoad(&awake.count) { return vec2(-1); }
    let t = awake.list[i];
    return vec2<i32>(vec2(t % across(), t / across()) * SIDE + local.xy);
}

// ---- the one motion law ----

fn vel_at(c: vec2<i32>) -> Faces { if inside(c) { return vel[at(c)]; } return Faces(); }
fn star_at(c: vec2<i32>) -> Faces { if inside(c) { return star[at(c)]; } return Faces(); }
/// A sleeping tile still holds its last flow, which was settled long ago, so only tiles running now count.
fn moved_at(c: vec2<i32>) -> Moves { if inside(c) && tiles[tile_of(c)].stamp == awake.clock { return moved[at(c)]; } return Moves(); }

fn top(s: Cell) -> i32 { return s.rock + s.h[0] + s.h[1] + s.h[2] + s.h[3] + s.h[4] + s.h[5]; }
/// Depth of layer k on each side that stands above the higher of the two floors.
fn meet(a: i32, ha: i32, b: i32, hb: i32) -> vec2<f32> {
    let sill = max(a, b);
    return vec2(f32(max(a + ha - sill, 0)), f32(max(b + hb - sill, 0)));
}
/// Lava is denser than mud, and a heavy liquid on a light one sinks in. Layers cannot swap, and left alone
/// that turns into noise from cell to cell. So lava and mud push on each other with the lighter of their two
/// weights, which gives the forces of the same stack sorted by density. Energy still never rises.
/// Returns the push to take off layer k, as depth. `gap` is the step in lava depth and in mud depth.
fn sunk(k: u32, gap: vec2<f32>, m: vec2<f32>, deep: vec2<f32>) -> f32 {
    let extra = max(p.mats[LAVA].rho - p.mats[MUD].rho, 0.0);
    if k == MUD { return extra * gap.x / p.mats[MUD].rho; }
    // Where lava stands against a wall of mud only the part above the wall is pushed.
    return extra * gap.y / p.mats[LAVA].rho * min(m.x / max(deep.x, 1.0), m.y / max(deep.y, 1.0));
}
fn upwind(m: vec2<f32>, u: f32) -> f32 { return select(m.y, m.x, u > 0.0); }

fn carry(u: f32, near: vec4<f32>, q: vec4<f32>, depth: f32) -> f32 {
    let w = max(q * vec4(1.0, -1.0, 1.0, -1.0), vec4(0.0)) * p.dt / (p.dx * max(depth, f32(FILM)) * UNIT);
    return dot(w, near - u) / max(w.x + w.y + w.z + w.w, 1.0);
}

@compute @workgroup_size(16, 16)
fn drive(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let c = cell_of(g, l);
    if c.x < 0 { return; }
    let ex = vec2(1, 0); let ey = vec2(0, 1);
    let s = stock[at(c)]; let hs = held[at(c)];
    let vc = vel_at(c); let ve = vel_at(c + ex); let vw = vel_at(c - ex); let vs = vel_at(c + ey); let vn = vel_at(c - ey);
    let mc = moved_at(c); let me = moved_at(c + ex); let mw = moved_at(c - ex); let ms = moved_at(c + ey); let mn = moved_at(c - ey);
    let mne = moved_at(c - ey + ex); let msw = moved_at(c - ex + ey);
    let flow = 0.5 * UNIT * p.dx / p.dt; let fall = p.g * p.dt / p.dx * UNIT;
    var out = Faces();
    if inside(c + ex) {
        let t = near(c + ex, c);
        let soggy = 0.4 * p.mats[WATER].rho * both_full(s, hs, t, held[at(c + ex)]);
        var above = 0.0; var zs = top(s); var zt = top(t);
        let both = s.h[LAVA] + t.h[LAVA] > 0 && s.h[MUD] + t.h[MUD] > 0;
        for (var i = 0u; i < N; i++) {
            let k = N - 1u - i; let rho = p.mats[k].rho + select(0.0, soggy, k < MUD);
            zs -= s.h[k]; zt -= t.h[k];
            if s.h[k] + t.h[k] > 0 {
                let m = meet(zs, s.h[k], zt, t.h[k]);
                var push = m.y - m.x + above / rho;
                if both && (k == LAVA || k == MUD) { push -= sunk(k, vec2(f32(t.h[LAVA] - s.h[LAVA]), f32(t.h[MUD] - s.h[MUD])), m, vec2(f32(s.h[k]), f32(t.h[k]))); }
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
        let soggy = 0.4 * p.mats[WATER].rho * both_full(s, hs, t, held[at(c + ey)]);
        var above = 0.0; var zs = top(s); var zt = top(t);
        let both = s.h[LAVA] + t.h[LAVA] > 0 && s.h[MUD] + t.h[MUD] > 0;
        for (var i = 0u; i < N; i++) {
            let k = N - 1u - i; let rho = p.mats[k].rho + select(0.0, soggy, k < MUD);
            zs -= s.h[k]; zt -= t.h[k];
            if s.h[k] + t.h[k] > 0 {
                let m = meet(zs, s.h[k], zt, t.h[k]);
                var push = m.y - m.x + above / rho;
                if both && (k == LAVA || k == MUD) { push -= sunk(k, vec2(f32(t.h[LAVA] - s.h[LAVA]), f32(t.h[MUD] - s.h[MUD])), m, vec2(f32(s.h[k]), f32(t.h[k]))); }
                out.y[k] = vc.y[k] - fall * push
                    + carry(vc.y[k], vec4(vn.y[k], vs.y[k], vw.y[k], ve.y[k]),
                        flow * vec4(f32(mn.y[k] + mc.y[k]), f32(mc.y[k] + ms.y[k]), f32(mw.x[k] + msw.x[k]), f32(mc.x[k] + ms.x[k])),
                        0.5 * f32(s.h[k] + t.h[k]));
            }
            above += rho * f32(t.h[k] - s.h[k]);
        }
    }
    star[at(c)] = out;
}

fn lava_c(h: i32, hot: i32) -> f32 { return SOLID_C + f32(hot) * 100.0 / max(p.mats[LAVA].rho * CP_LAVA * f32(h) * UNIT, 1e-3); }

/// Two fifths of loose ground is gaps, less whatever cement has filled. A tenth of the water clings and never drains.
fn gaps(s: Cell, cement: i32) -> i32 { return max(2 * (s.h[RUBBLE] / 5 + s.h[SAND] / 5) - cement, 0); }
/// How full the draining gaps are, 0 to 1. They fill from the bottom.
fn full(s: Cell, soak: i32, cement: i32) -> f32 {
    let cap = gaps(s, cement); let held = cap / 10;
    if cap - held < 1 { return 0.0; }
    return clamp(f32(soak - held) / f32(cap - held), 0.0, 1.0);
}
fn blend(a: f32, ha: i32, b: f32, hb: i32) -> f32 { return (a * f32(ha) + b * f32(hb)) / max(f32(ha + hb), 1.0); }
fn both_full(s: Cell, a: array<i32, 9>, t: Cell, b: array<i32, 9>) -> f32 {
    return blend(full(s, a[SOAK], a[CEMENT]), s.h[RUBBLE] + s.h[SAND], full(t, b[SOAK], b[CEMENT]), t.h[RUBBLE] + t.h[SAND]);
}
/// Share of grain friction left when the gaps are this full: water adds weight and lifts the grains apart.
fn wet_grip(f: f32) -> f32 {
    let rho = p.mats[SAND].rho; let water = p.mats[WATER].rho;
    return (rho - 0.6 * water * f) / (rho + 0.4 * water * f);
}

/// Rock taller than this above its neighbour's ground breaks, in units.
fn stands(kind: u32) -> i32 { return i32(min(tall(0.84) * p.rock_pa[kind & 3u] / (p.mats[LAVA].rho * p.g), 2000.0) / UNIT); }
/// How tall a cut can stand is 4 tan(45 + angle/2) x strength / weight (Culmann).
fn tall(mu: f32) -> f32 { return 4.0 * (mu + sqrt(1.0 + mu * mu)); }

fn byte_of(k: u32) -> u32 { return select(k, 3u, k == SNOW) * 8u; }
fn bond(q: i32, k: u32) -> f32 { return f32((bitcast<u32>(q) >> byte_of(k)) & 255u) / 255.0; }
/// Heat below the melting point counts as frozen. One number gives both temperature and state.
fn frozen(water: i32, warm: i32) -> f32 { return clamp(-f32(warm) / max(ICE * f32(water), 1.0), 0.0, 1.0); }
/// Slush flows until its grains lock at two fifths frozen.
fn lock(f: f32) -> f32 { return max(f - 0.4, 0.0) / 0.6; }

/// Grains carry an uneven load instead of squeezing out from under it like a liquid. Rankine: the loaded side
/// leans with only Ka of its weight, and the free side pushes back with up to Kp of its own. `step` is the
/// difference in load across the face, kg/m2. Returns how much of that push is held.
fn prop(mu: f32, weight: f32, step: f32) -> f32 {
    let r = mu + sqrt(1.0 + mu * mu); let kp = r * r; let ka = 1.0 / kp;
    return min((1.0 - ka) * step + 0.5 * (kp - ka) * weight, step);
}
/// Weight pressing on the layers below, kg/m2. Water is left out: it fills the gaps and lifts as much as it presses.
fn burden(s: Cell) -> f32 {
    var w = 0.0;
    for (var k = 0u; k < N; k++) { if k != WATER { w += p.mats[k].rho * f32(s.h[k]) * UNIT; } }
    return w;
}
/// Everything that makes one layer of one column strong, beyond friction and ductile grip, in Pa.
/// The mechanics and the wake-up check both read it, so a new source of strength needs adding only here.
fn strength(k: u32, s: Cell, q: array<i32, 9>) -> f32 {
    if k == LAVA { return 0.0; }
    if k == WATER { return p.mats[k].bond_pa * lock(frozen(s.h[k], q[WARM])); }
    var pa = p.mats[k].bond_pa * bond(q[BOND], k);
    if k < MUD && (q[SOAK] | q[CEMENT]) != 0 {
        let loose = f32(max(s.h[RUBBLE] + s.h[SAND], 1)); let cap = f32(gaps(s, q[CEMENT]));
        pa += p.mats[k].cement_pa * min(f32(q[CEMENT]) / (0.4 * loose), 1.0) * bond(q[BOND], k);
        pa += p.wet.x * min(f32(q[SOAK]) / max(0.1 * cap, 1.0), 1.0) * (1.0 - full(s, q[SOAK], q[CEMENT]));
    }
    return pa;
}
/// Open water has no grip of its own, so it cannot be asked whether it would move: it always would, a little.
/// It leaves a note instead: the top of the ground, and its depth, or -1 while ice holds it.
fn stance_of(s: Cell, q: array<i32, 9>) -> vec2<i32> {
    return vec2(solid_top(s) + s.h[SNOW], select(s.h[WATER], -1, strength(WATER, s, q) > 0.0));
}
/// How much stiffer lava is than at 1150 C.
fn stiff(a: Cell, ha: i32, b: Cell, hb: i32, u: f32) -> f32 {
    let t = select(lava_c(b.h[LAVA], hb), lava_c(a.h[LAVA], ha), u > 0.0);
    return exp(clamp(p.mats[LAVA].a * (1150.0 - t), -3.0, 14.0));
}

// ---- contacts: how touching bodies slow and drag each other. See docs/current/05-contacts.md ----

/// A stack of touching bodies, bottom to top. Nothing here knows what they are made of. Each has a mass, the speed it
/// would have if nothing touched it, and one contact with the body below, or for the first, with fixed ground:
/// the most impulse that passes without slipping, and how much more passes for each m/s of slip.
struct Body { mass: f32, hold: f32, drag: f32, free: vec2<f32> }
var<private> body: array<Body, 6>;
var<private> speed: array<vec2<f32>, 6>;
var<private> passed: array<vec2<f32>, 6>;   // impulse through each contact
var<private> way: array<vec2<f32>, 6>;      // direction of slip; zero while it sticks
var<private> push: array<vec2<f32>, 6>;     // what bears on each contact, and its inertia
var<private> inertia: array<f32, 6>;

/// First guess: all contacts stick, except those with no hold. True if they can all bear their load: then nothing moves, exactly.
fn guess(n: u32) -> bool {
    var above = vec2(0.0); var still = true;
    for (var j = 0u; j < n; j++) {
        let i = n - 1u - j; let b = body[i];
        above += b.mass * b.free;
        still = still && dot(above, above) <= b.hold * b.hold;
        way[i] = select(vec2(0.0), vec2(1.0, 0.0), b.hold == 0.0);
        speed[i] = vec2(0.0);
    }
    return still;
}
/// From the top down: what each body and all it carries makes the one below feel.
fn fold(n: u32) {
    var feel = vec2(0.0); var k = 0.0;
    for (var j = 0u; j < n; j++) {
        let i = n - 1u - j; let b = body[i];
        k += b.mass; let w = feel + b.mass * b.free;
        inertia[i] = k; push[i] = w;
        feel = w;
        if any(way[i] != vec2(0.0)) { feel = (way[i] * b.hold * k + b.drag * w) / (k + b.drag); k = b.drag * k / (k + b.drag); }
    }
}
/// From the ground up: the speeds, and which contacts stick. True if none changed its mind.
fn unfold(n: u32) -> bool {
    var under = vec2(0.0); var settled = true;
    for (var i = 0u; i < n; i++) {
        let b = body[i]; let w = push[i] - inertia[i] * under; let size = length(w);
        var now = vec2(0.0); passed[i] = w;
        if size > b.hold {
            now = w / size; let slip = (size - b.hold) / (inertia[i] + b.drag);
            passed[i] = now * (b.hold + b.drag * slip); under += now * slip;
        }
        speed[i] = under;
        // With no hold, the direction of slip changes nothing.
        let turn = now - way[i];
        settled = settled && (dot(turn, turn) < 1e-6 || (b.hold == 0.0 && any(way[i] != vec2(0.0))));
        way[i] = now;
    }
    return settled;
}

/// Solves the whole stack at once. What one body gives, its neighbour gets, so contacts never make or lose momentum.
/// One to three rounds nearly always settle it. If not, contacts are put right one by one before the next round, and an
/// unsettled end has its impulses weakened if they would leave more motion than there was.
fn slide(n: u32) {
    if guess(n) { return; }
    for (var round = 0u; round < 4u; round++) {
        fold(n);
        let settled = unfold(n);
        // Speeds straight from the impulses, so momentum is exact. What sticks to the ground is left exactly still.
        var loose = !settled;
        for (var i = 0u; i < n; i++) {
            loose = loose || any(way[i] != vec2(0.0));
            var up = vec2(0.0); if i + 1u < n { up = passed[i + 1u]; }
            if loose { speed[i] = body[i].free - (passed[i] - up) / body[i].mass; }
        }
        if settled { return; }
        for (var i = 0u; i < n; i++) {
            let b = body[i]; var ease = 1.0 / b.mass; var below = vec2(0.0);
            if i > 0u { ease += 1.0 / body[i - 1u].mass; below = speed[i - 1u]; }
            let r = speed[i] - below + ease * passed[i]; let size = length(r);
            var now = r / ease; way[i] = vec2(0.0);
            if size > ease * b.hold { way[i] = r / size; now = (r - way[i] * (size - ease * b.hold) / (1.0 + ease * b.drag)) / ease; }
            let d = now - passed[i]; passed[i] = now;
            speed[i] -= d / b.mass;
            if i > 0u { speed[i - 1u] += d / body[i - 1u].mass; }
        }
    }
    // Weakening every impulse by the same share keeps them equal and opposite. This is the share at which motion energy
    // is back where it started; below it, energy is lost.
    var along = 0.0; var square = 0.0;
    for (var i = 0u; i < n; i++) { let d = speed[i] - body[i].free; along -= body[i].mass * dot(body[i].free, d); square += body[i].mass * dot(d, d); }
    let share = clamp(2.0 * along / max(square, 1e-20), 0.0, 1.0);
    for (var i = 0u; i < n; i++) { speed[i] = mix(body[i].free, speed[i], share); }
}

/// Six layer speeds: along the face and across it.
struct Speeds { v: array<vec2<f32>, 6> }

/// Where a walk up the layers at one face has got to. `cap`, `give` and `under` are what the body below offers: the grip
/// of its top, how easily it shears, and its speed. `rests` is the share of the snow's weight that water does not lift.
struct Walk { rests: f32, zs: i32, zt: i32, load: f32, step: f32, sat: f32, cap: f32, give: f32, under: vec2<f32> }
fn walk(s: Cell, hs: array<i32, 9>, t: Cell, ht: array<i32, 9>) -> Walk {
    let a = burden(s); let b = burden(t);
    let snow = p.mats[SNOW].rho * f32(s.h[SNOW] + t.h[SNOW]); let water = p.mats[WATER].rho * f32(s.h[WATER] + t.h[WATER]);
    return Walk(max(1.0 - water / max(snow, 1.0), 0.0), s.rock, t.rock, 0.5 * (a + b), a - b, both_full(s, hs, t, ht), 1e30, 0.0, vec2(0.0));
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
    if k != WATER { (*w).load = max((*w).load - 0.5 * q.rho * f32(s.h[k] + t.h[k]) * UNIT, 0.0); (*w).step -= q.rho * f32(s.h[k] - t.h[k]) * UNIT; }
    let load = (*w).load; var zs = (*w).zs; var zt = (*w).zt;
    // Taken out of turn, each of the two still lies where it lies.
    if (*w).rests > 0.0 { if k == SNOW { zs += s.h[WATER]; zt += t.h[WATER]; } else if k == WATER { zs -= s.h[SNOW]; zt -= t.h[SNOW]; } }
    let m = meet(zs, s.h[k], zt, t.h[k]); let units = upwind(m, v.x);
    (*w).zs += s.h[k]; (*w).zt += t.h[k];
    if units < f32(FILM) { return nothing; }
    let h = units * UNIT;
    var soften = 1.0; if k == LAVA { soften = stiff(s, hs[HOT], t, ht[HOT], v.x); }
    var wet = 1.0; var mass = q.rho * h;
    if k < MUD { wet = wet_grip((*w).sat); mass += 0.4 * p.mats[WATER].rho * (*w).sat * h; }
    let firm = q.yield_pa * sqrt(soften) + blend(strength(k, s, hs), s.h[k], strength(k, t, ht), t.h[k]);
    // The slip surface under a tall cut is as long as the cut is high, however fine the grid.
    let cut = min(abs(m.y - m.x) * UNIT, h);
    var inside_it = firm * max(tall(q.mu) * cut * cut / (h * p.dx) - 1.0, 0.0);
    if k < MUD && (*w).step != 0.0 { inside_it += p.g * prop(q.mu * wet, q.rho * h, abs((*w).step)) * h / p.dx; }
    let foot = q.mu * p.g * (wet * mass + load) + firm;
    // Liquids shear, or tumble over what is below; solids do neither. Two in contact shear one after the other.
    let rub = q.rho * p.g * q.manning * q.manning * length(v - (*w).under) / pow(h, 1.0 / 3.0);
    var mine = 0.0; if q.mu == 0.0 { mine = 1.0 / max(3.0 * q.eta * soften / h + rub, 1e-9); }
    var drag = 0.0; if mine + (*w).give > 0.0 { drag = 1.0 / (mine + (*w).give); }
    let hold = min(foot, (*w).cap) * select(1.0, (*w).rests, k == SNOW && (*w).rests > 0.0) + inside_it;
    (*w).cap = q.mu * wet * p.g * load + firm; (*w).give = mine; (*w).under = v;
    return Body(mass, hold * dt, drag * dt, v);
}

/// Speeds after a step of all the layers that meet at one face.
fn touch(s: Cell, hs: array<i32, 9>, t: Cell, ht: array<i32, 9>, free: Speeds) -> Speeds {
    var w = walk(s, hs, t, ht); var n = 0u; var layer: array<u32, 6>; var out = Speeds();
    for (var i = 0u; i < N; i++) {
        let k = next_up(i, w); let b = contact(&w, k, s, hs, t, ht, free.v[k], p.dt);
        if b.mass > 0.0 { body[n] = b; layer[n] = k; n++; }
    }
    if n == 0u { return out; }
    slide(n);
    for (var i = 0u; i < n; i++) { out.v[layer[i]] = speed[i]; }
    return out;
}

@compute @workgroup_size(16, 16)
fn friction(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let c = cell_of(g, l);
    if c.x < 0 { return; }
    let ex = vec2(1, 0); let ey = vec2(0, 1);
    let s = stock[at(c)]; let u = star[at(c)]; let hs = held[at(c)];
    let e = star_at(c + ex); let n = star_at(c - ey); let ne = star_at(c - ey + ex);
    let so = star_at(c + ey); let w = star_at(c - ex); let sw = star_at(c - ex + ey);
    let most = COURANT * p.dx / p.dt;
    var out = Faces(); var free = Speeds();
    if inside(c + ex) {
        for (var k = 0u; k < N; k++) { free.v[k] = vec2(u.x[k], 0.25 * (u.y[k] + e.y[k] + n.y[k] + ne.y[k])); }
        let r = touch(s, hs, near(c + ex, c), held[at(c + ex)], free);
        for (var k = 0u; k < N; k++) { out.x[k] = clamp(r.v[k].x, -most, most); }
    }
    if inside(c + ey) {
        for (var k = 0u; k < N; k++) { free.v[k] = vec2(u.y[k], 0.25 * (u.x[k] + so.x[k] + w.x[k] + sw.x[k])); }
        let r = touch(s, hs, near(c + ey, c), held[at(c + ey)], free);
        for (var k = 0u; k < N; k++) { out.y[k] = clamp(r.v[k].x, -most, most); }
    }
    vel[at(c)] = out;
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
    let s = stock[at(c)]; let u = vel[at(c)];
    var out: array<f32, 6>; var drop = 0;
    for (var d = 0u; d < 4u; d++) {
        let o = c + STEPS[d];
        if !inside(o) { continue; }
        let t = near(o, c);
        drop = max(drop, s.rock - solid_top(t));
        var v = u.x;
        if d == 1u { v = u.y; } else if d == 2u { v = vel[at(o)].x; } else if d == 3u { v = vel[at(o)].y; }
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
    // Brittle failure: a face taller than its rock can hold sheds its excess, 2 rock to 3 rubble.
    let over = drop - stands(s.kind);
    r.crack = select(0, min(over, i32(2.0 * p.dt / UNIT)) / 2, over > 1);
    share[at(c)] = r;
}

@compute @workgroup_size(16, 16)
fn settle(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let c = cell_of(g, l);
    if c.x < 0 { return; }
    let s = stock[at(c)]; let u = vel[at(c)]; let mine = share[at(c)]; let hs = held[at(c)];
    var out = Moves(); var load = Freight(); var any = false;
    for (var d = 0u; d < 2u; d++) {
        let o = c + select(vec2(0, 1), vec2(1, 0), d == 0u);
        // Both sides must be running, or one would give what the other never books.
        if !inside(o) || tiles[tile_of(o)].stamp != awake.clock { continue; }
        let t = near(o, c); let theirs = share[at(o)]; let ht = held[at(o)];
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
        for (var k = 0u; k < MUD; k++) {
            if m[k] == 0 { continue; }
            let ours = m[k] > 0;
            let seed = at(c) * 2u + d + k * 15485863u; let spare = (select(theirs.spare, mine.spare, ours) & 3u) == 3u;
            let part = f32(m[k]) / f32(select(t.h[RUBBLE] + t.h[SAND], s.h[RUBBLE] + s.h[SAND], ours));
            q[SOAK] += cargo(select(ht[SOAK], hs[SOAK], ours), part, spare, seed);
            q[BRINE] += cargo(select(ht[BRINE], hs[BRINE], ours), part, spare, seed + 7u);
            q[CEMENT] += cargo(select(ht[CEMENT], hs[CEMENT], ours), part, spare, seed + 13u);
        }
        if d == 0u { out.x = m; load.x = q; } else { out.y = m; load.y = q; }
    }
    moved[at(c)] = out;
    if any { freight[at(c)] = load; }
}

@compute @workgroup_size(16, 16)
fn commit(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let c = cell_of(g, l);
    if c.x < 0 { return; }
    let i = at(c); let m = moved[i]; let w = moved_at(c - vec2(1, 0)); let n = moved_at(c - vec2(0, 1));
    let v = vel[i];
    var s = stock[i]; var q = held[i]; var busy = false;
    for (var k = 0u; k < N; k++) {
        s.h[k] += w.x[k] - m.x[k] + n.y[k] - m.y[k];
        busy = busy || max(abs(v.x[k]), abs(v.y[k])) > UNIT * f32(select(p.rest.z, p.rest.y, k == WATER));
    }
    // Cargo follows its carriers, so columns where nothing moved have none to look up.
    if (m.x[0] | m.x[1] | m.x[2] | m.x[3] | m.x[4] | m.x[5] | m.y[0] | m.y[1] | m.y[2] | m.y[3] | m.y[4] | m.y[5]) != 0 {
        let f = freight[i];
        for (var j = 0u; j < 7u; j++) { q[j] -= f.x[j] + f.y[j]; }
    }
    if (w.x[0] | w.x[1] | w.x[2] | w.x[3] | w.x[4] | w.x[5]) != 0 { let f = freight[at(c - vec2(1, 0))]; for (var j = 0u; j < 7u; j++) { q[j] += f.x[j]; } }
    if (n.y[0] | n.y[1] | n.y[2] | n.y[3] | n.y[4] | n.y[5]) != 0 { let f = freight[at(c - vec2(0, 1))]; for (var j = 0u; j < 7u; j++) { q[j] += f.y[j]; } }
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
    let crack = min(share[i].crack, s.rock / 2);
    if crack > 0 { s.rock -= 2 * crack; s.h[RUBBLE] += 3 * crack; book(CRACKED, u32(crack)); busy = true; }
    // Moving water picks up sand; slow water drops it.
    if s.h[WATER] > FILM {
        let vw = vel_at(c - vec2(1, 0)); let vn = vel_at(c - vec2(0, 1));
        let h = f32(s.h[WATER]) * UNIT;
        let speed = length(0.5 * vec2(v.x[WATER] + vw.x[WATER], v.y[WATER] + vn.y[WATER]));
        let r = p.mats[WATER].manning;
        let shear = p.mats[WATER].rho * p.g * r * r * speed * speed / pow(h, 1.0 / 3.0);
        let lift = p.erode * max(shear - p.mats[SAND].a, 0.0) * p.dt / UNIT;
        let sink = min(p.mats[SAND].b * p.dt / h, 1.0) * f32(q[SILT]);
        let room = max(3 * (s.h[WATER] / 10) - q[SILT], 0);
        let d = clamp(whole(lift - sink, i), -q[SILT], min(s.h[SAND], room));
        s.h[SAND] -= d; q[SILT] += d;
    } else { s.h[SAND] += q[SILT]; q[SILT] = 0; }
    if s.h[RUBBLE] + s.h[SAND] == 0 { s.rock += q[CEMENT]; q[CEMENT] = 0; }
    // Ground that thinned or washed away lets go of the water it can no longer hold.
    let spill = max(q[SOAK] - gaps(s, q[CEMENT]), 0);
    if spill > 0 {
        let salt = cargo(q[BRINE], f32(spill) / f32(q[SOAK]), true, i + 47u); let all = min(select(salt, q[BRINE], spill == q[SOAK]), q[BRINE]);
        q[BRINE] -= all; q[SALT] += all; q[SOAK] -= spill; s.h[WATER] += spill;
    }
    if top(s) > TOO_HIGH || max(q[HOT], max(abs(q[WARM]), q[THAW])) > TOO_HOT { book(STRAINED, 1u); }
    stock[i] = s; held[i] = q;
    // Only ground about to fall asleep needs to leave a note of what its answer rested on.
    if atomicLoad(&tiles[tile_of(c)].calm) + 2u >= p.rest.x { stance[i] = stance_of(s, q); }
    if busy { wake(c); }
}

// ---- slow changes: heat, drying, minerals, healing. One tile in SLOW per step ----

const CP_LAVA = 1200.0; const CP_WATER = 4186.0; const SOLID_C = 1000.0;

@compute @workgroup_size(16, 16)
fn warm(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let t = (g.y * 256u + g.x) * SLOW + awake.clock % SLOW;
    if t >= across() * (p.size.y / SIDE) { return; }
    let c = vec2<i32>(vec2(t % across(), t / across()) * SIDE + l.xy);
    let i = at(c); let dt = p.dt * f32(SLOW);
    var s = stock[i]; var q = held[i];
    // Lava loses heat to snow, water or sky, then freezes from what it can no longer hold.
    if s.h[LAVA] > 0 {
        let temp = lava_c(s.h[LAVA], q[HOT]); let k = temp + 273.0; let a = p.air_c + 273.0;
        let covered = s.h[WATER] > FILM || s.h[SNOW] > FILM;
        let watts = select(p.mats[LAVA].b * 5.67e-8 * (k * k * k * k - a * a * a * a), 1000.0 * temp, covered);
        let melt = SOLID_C * p.mats[LAVA].rho * CP_LAVA * f32(s.h[LAVA]) * UNIT / 100.0;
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
    let loose = s.h[RUBBLE] + s.h[SAND]; let bare = s.h[SNOW] <= FILM && s.h[LAVA] <= FILM;
    if bare && p.sun_w > 0.0 {
        let n = max(whole(p.wet.z * p.sun_w * dt / 225700.0, i + 6u), 0);
        if s.h[WATER] >= 100 { let d = min(n, s.h[WATER] / 100); s.h[WATER] -= 100 * d; book(STEAM, u32(d)); book(HEAT_IN, u32(2257 * d)); }
        else if s.h[MUD] <= FILM { let d = min(n, q[SOAK] / 100); q[SOAK] -= 100 * d; book(STEAM, u32(d)); book(HEAT_IN, u32(2257 * d)); }
    }
    // One mineral cycle, the same above and below ground. Water holds dissolved rock up to a limit.
    // Past it the rest crystallises: on bare rock as rock, between grains as cement that binds them.
    let holds = p.wet.y * p.mats[WATER].rho / p.mats[LAVA].rho;
    var grown = 0;
    let most = select(0, i32(holds * f32(s.h[WATER])), s.h[WATER] > FILM);
    if q[SALT] > most { if loose > 0 { grown = q[SALT] - most; } else { s.rock += q[SALT] - most; } q[SALT] = most; }
    else if loose + s.h[MUD] + s.h[LAVA] <= FILM && s.h[WATER] > FILM {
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
        for (var k = 0u; k < MUD; k++) {
            let b = (bond(q[BOND], k) * f32(q[CEMENT]) + f32(grown)) / f32(q[CEMENT] + grown) * 255.0;
            q[BOND] = bitcast<i32>((bitcast<u32>(q[BOND]) & ~(255u << byte_of(k))) | (u32(clamp(whole(b, i + 17u * k), 0, 255)) << byte_of(k)));
        }
        q[CEMENT] += grown;
    }
    // Grains whose gaps are nine tenths cement are rock again: 27 sand or 24 rubble weigh the same as 16 rock.
    if loose > 0 && f32(q[CEMENT]) > 0.36 * f32(loose) {
        let a = s.h[RUBBLE] / 24; let b = s.h[SAND] / 27;
        s.h[RUBBLE] -= 24 * a; s.h[SAND] -= 27 * b; s.rock += 16 * (a + b) + q[CEMENT]; q[CEMENT] = 0;
        s.h[WATER] += q[SOAK]; q[SALT] += q[BRINE]; q[SOAK] = 0; q[BRINE] = 0;
    }
    // Rest rebuilds bonds, each at its own rate.
    var bonds = bitcast<u32>(q[BOND]);
    for (var k = 0u; k < N; k++) {
        if k == LAVA || k == WATER || s.h[k] < FILM || p.mats[k].heal == 0.0 { continue; }
        if max(abs(vel[i].x[k]), abs(vel[i].y[k])) > UNIT * f32(p.rest.z) { continue; }
        let b = bond(q[BOND], k) * 255.0;
        let up = u32(clamp(whole(b + (255.0 - b) * (1.0 - exp(-p.mats[k].heal * dt)), i + 13u * k), 0, 255));
        bonds = (bonds & ~(255u << byte_of(k))) | (up << byte_of(k));
    }
    q[BOND] = bitcast<i32>(bonds);
    stock[i] = s; held[i] = q;
}

// ---- water under the ground: slow too ----

struct Wet { rock: i32, rubble: i32, sand: i32, pool: i32, salt: i32, free: i32, head: i32, open: i32, ease: f32 }
var<workgroup> wet: array<Wet, 289>;
var<workgroup> creep: array<vec4<i32>, 256>;

fn wet_at(c: vec2<i32>, up: i32) -> Wet {
    if !inside(c) { return Wet(0, 0, 0, 0, 0, 0, 0, -1, 0.0); }
    var s = stock[at(c)]; s.rock += up; let q = held[at(c)]; let f = full(s, q[SOAK], q[CEMENT]); let loose = s.h[RUBBLE] + s.h[SAND];
    // Mud and lava seal the ground. Open water presses on ground that is already full.
    let open = select(0, 1, s.h[WATER] > FILM && s.h[MUD] + s.h[LAVA] <= FILM && (loose == 0 || f > 0.98));
    // Cement narrows the gaps (Kozeny and Carman): flow goes as gaps cubed over solid squared.
    let gap = 0.4 - min(f32(q[CEMENT]) / f32(max(loose, 1)), 0.4);
    let ease = pow(gap / 0.4, 3.0) * pow(0.6 / (1.0 - gap), 2.0);
    if open == 1 { return Wet(s.rock, s.h[RUBBLE], s.h[SAND], s.h[WATER], q[SALT], s.h[WATER], s.rock + loose + s.h[WATER], 1, ease); }
    return Wet(s.rock, s.h[RUBBLE], s.h[SAND], q[SOAK], q[BRINE], max(q[SOAK] - gaps(s, q[CEMENT]) / 10, 0), s.rock + i32(f32(loose) * f), 0, ease);
}
/// How easily water crosses a column below height z, m2/s.
fn pass_under(w: Wet, z: i32) -> f32 {
    let up = z - w.rock;
    return w.ease * UNIT * (p.mats[RUBBLE].seep * f32(clamp(up, 0, w.rubble)) + p.mats[SAND].seep * f32(clamp(up - w.rubble, 0, w.sand)));
}
/// Darcy's law across one face: units of water and of the rock dissolved in it. Never enough to overshoot level.
fn darcy(a: Wet, b: Wet, seed: u32) -> vec2<i32> {
    if a.open < 0 || b.open < 0 || a.rubble + a.sand + b.rubble + b.sand == 0 || a.head == b.head { return vec2(0); }
    let fall = a.head - b.head;
    var giver = a; if fall < 0 { giver = b; }
    let rate = max(pass_under(a, giver.head), pass_under(b, giver.head)) * p.dt * f32(SLOW) / (p.dx * p.dx);
    let q = min(whole(min(rate, 0.072) * f32(abs(fall)), seed), giver.free / 5);
    if q <= 0 { return vec2(0); }
    return select(-1, 1, fall > 0) * vec2(q, cargo(giver.salt, f32(q) / f32(giver.pool), true, seed + 31u));
}

/// One tile in every 8 x 8 block at a time, so no two neighbours ever run together
/// and each tile can settle its own right and lower edges with the next one.
@compute @workgroup_size(16, 16)
fn seep(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>) {
    let slot = awake.clock % SLOW;
    let t = g.xy * 8u + vec2(slot % 8u, slot / 8u);
    let live = all(t < p.size / SIDE);
    let c = vec2<i32>(t * SIDE + l.xy); let j = l.y * 17u + l.x;
    if live {
        wet[j] = wet_at(c, 0);
        if l.x == 15u { wet[j + 1u] = wet_at(c + vec2(1, 0), lift(c + vec2(1, 0), c)); }
        if l.y == 15u { wet[j + 17u] = wet_at(c + vec2(0, 1), lift(c + vec2(0, 1), c)); }
    }
    workgroupBarrier();
    if live { creep[l.y * 16u + l.x] = vec4(darcy(wet[j], wet[j + 1u], at(c)), darcy(wet[j], wet[j + 17u], at(c) + 7919u)); }
    workgroupBarrier();
    if !live { return; }
    let mine = creep[l.y * 16u + l.x];
    var west = vec2(0); var north = vec2(0); let none = vec2(0);
    if l.x > 0u { west = creep[l.y * 16u + l.x - 1u].xy; }
    if l.y > 0u { north = creep[(l.y - 1u) * 16u + l.x].zw; }
    seat(c, max(west, none) + max(north, none) + max(-mine.xy, none) + max(-mine.zw, none), max(-west, none) + max(-north, none) + max(mine.xy, none) + max(mine.zw, none), wet[j].open == 1, true);
    if l.x == 15u && mine.x != 0 { seat(c + vec2(1, 0), max(mine.xy, none), max(-mine.xy, none), wet[j + 1u].open == 1, false); }
    if l.y == 15u && mine.z != 0 { seat(c + vec2(0, 1), max(mine.zw, none), max(-mine.zw, none), wet[j + 17u].open == 1, false); }
}
/// Settle one column's gains and losses of water (x) and dissolved rock (y).
fn seat(c: vec2<i32>, gain: vec2<i32>, loss: vec2<i32>, open: bool, drink: bool) {
    let i = at(c); var s = stock[i]; var q = held[i];
    if open { s.h[WATER] -= loss.x; q[SALT] -= loss.y; } else { q[SOAK] -= loss.x; q[BRINE] -= loss.y; }
    q[SOAK] += gain.x; q[BRINE] += gain.y;
    let cap = gaps(s, q[CEMENT]);
    if drink && lock(frozen(s.h[WATER], q[WARM])) == 0.0 && s.h[MUD] + s.h[LAVA] <= FILM && cap > q[SOAK] && s.h[WATER] > 0 {
        let top = select(RUBBLE, SAND, s.h[SAND] > 0);
        let d = min(min(whole(p.mats[top].seep * p.dt * f32(SLOW) / UNIT, i + 3u), cap - q[SOAK]), s.h[WATER]);
        let salt = select(min(cargo(q[SALT], f32(d) / f32(s.h[WATER]), true, i + 41u), q[SALT]), q[SALT], d == s.h[WATER]);
        q[SOAK] += d; s.h[WATER] -= d; q[BRINE] += salt; q[SALT] -= salt;
    }
    let spill = max(q[SOAK] - cap, 0);
    if spill > 0 {
        let salt = select(min(cargo(q[BRINE], f32(spill) / f32(q[SOAK]), true, i + 43u), q[BRINE]), q[BRINE], spill == q[SOAK]);
        q[SOAK] -= spill; s.h[WATER] += spill; q[BRINE] -= salt; q[SALT] += salt;
    }
    stock[i] = s; held[i] = q;
}

// ---- may sleeping ground go on sleeping? ----

/// Would anything between two columns at rest be on the move by the next look? The same push and the same contacts as
/// moving ground, over one long step from rest, so whatever moves ground wakes it. Quiet speeds count as still.
/// Open water is left to its note, but it still leans on what lies below it.
fn stirs(s: Cell, hs: array<i32, 9>, t: Cell, ht: array<i32, 9>) -> bool {
    if s.rock - solid_top(t) > stands(s.kind) + 1 || t.rock - solid_top(s) > stands(t.kind) + 1 { return true; }
    let soggy = 0.4 * p.mats[WATER].rho * both_full(s, hs, t, ht); let dt = p.dt * f32(SLOW); let fall = p.g * dt / p.dx * UNIT;
    let both = s.h[LAVA] + t.h[LAVA] > 0 && s.h[MUD] + t.h[MUD] > 0;
    var above = 0.0; var zs = top(s); var zt = top(t); var free = Speeds();
    for (var i = 0u; i < N; i++) {
        let k = N - 1u - i; let rho = p.mats[k].rho + select(0.0, soggy, k < MUD);
        zs -= s.h[k]; zt -= t.h[k];
        if s.h[k] + t.h[k] > 0 {
            let m = meet(zs, s.h[k], zt, t.h[k]);
            var push = m.y - m.x + above / rho;
            if both && (k == LAVA || k == MUD) { push -= sunk(k, vec2(f32(t.h[LAVA] - s.h[LAVA]), f32(t.h[MUD] - s.h[MUD])), m, vec2(f32(s.h[k]), f32(t.h[k]))); }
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
    if any(t >= p.size / SIDE) { return; }
    let c = vec2<i32>(t * SIDE + l.xy);
    if tiles[tile_of(c)].stamp == awake.clock { return; }
    let s = stock[at(c)]; let q = held[at(c)];
    let was = stance[at(c)]; let now = stance_of(s, q);
    if abs(now.y - was.y) > 50 || (now.y < 0) != (was.y < 0) || abs(now.x - was.x) > 1000 { wake(c); return; }
    let e = c + vec2(1, 0); let b = c + vec2(0, 1);
    if inside(e) && stirs(s, q, near(e, c), held[at(e)]) { wake(c); return; }
    if inside(b) && stirs(s, q, near(b, c), held[at(b)]) { wake(c); }
}

@compute @workgroup_size(64)
fn edit(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= arrayLength(&edits) { return; }
    let e = edits[id.x];
    var s = stock[e.cell]; var q = held[e.cell];
    var hot = i32((e.hot_c - SOLID_C) * p.mats[LAVA].rho * CP_LAVA * f32(e.h[LAVA]) * UNIT / 100.0);
    if e.h[LAVA] < 0 {
        hot = -q[HOT];
        if -e.h[LAVA] < s.h[LAVA] { hot = clamp(i32(f32(q[HOT]) * (f32(e.h[LAVA]) / f32(s.h[LAVA]))), -abs(q[HOT]), abs(q[HOT])); }
    }
    q[HOT] += hot; leave(-hot);
    // Dug ground takes what lies between its grains with it.
    let dug = f32(-min(max(e.h[0], -s.h[0]), 0) - min(max(e.h[1], -s.h[1]), 0)) / f32(max(s.h[RUBBLE] + s.h[SAND], 1));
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
    if e.kind >= 0 { s.kind = u32(e.kind); }
    stock[e.cell] = s; held[e.cell] = q;
    wake(vec2<i32>(vec2(e.cell % p.size.x, e.cell / p.size.x)));
}
