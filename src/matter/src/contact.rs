//! How touching bodies slow and drag each other, in double precision. The GPU's `slide()` solves the same equations by a
//! faster method; this is the reference it is tested against. Nothing here knows about layers or materials: a body has
//! mass and speed, a contact has a hold and a drag. See `docs/current/05-contacts.md`.

pub type V = [f64; 2];
fn add(a: V, b: V, k: f64) -> V { [a[0] + k * b[0], a[1] + k * b[1]] }
fn times(a: V, k: f64) -> V { [a[0] * k, a[1] * k] }
pub fn size(a: V) -> f64 { a[0].hypot(a[1]) }

/// One body and its contact with whatever is under it. For the first body that is fixed ground.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// kg/m2, and the speed it would have if nothing touched it, m/s.
    pub mass: f64, pub free: V,
    /// Most impulse the contact passes on without slipping, Pa s.
    pub hold: f64,
    /// Further impulse for each m/s of slip, Pa s2/m.
    pub drag: f64,
}

/// Speeds of a stack after one step, the impulse through each contact, and whether it settled within `rounds`.
/// Each round folds the stack from the top down into what the body below feels, unfolds it from the ground up while
/// deciding which contacts stick, and if any changed its mind, puts them right one by one. A few stacks go round in
/// circles; after 30 rounds only the one-by-one part goes on, which is slow but always gets nearer.
pub fn stack(b: &[Body], rounds: usize) -> (Vec<V>, Vec<V>, bool) {
    let n = b.len();
    let (mut way, mut u, mut s) = (vec![None::<V>; n], vec![[0.0; 2]; n], vec![[0.0; 2]; n]);
    let (mut k, mut p) = (vec![0.0; n], vec![[0.0; 2]; n]);
    for round in 0..rounds {
        if round < 30 {
            let (mut feel, mut inertia) = ([0.0; 2], 0.0);
            for i in (0..n).rev() {
                k[i] = b[i].mass + inertia;
                p[i] = add(feel, b[i].free, b[i].mass);
                (feel, inertia) = match way[i] {
                    None => (p[i], k[i]),
                    Some(d) => (times(add(times(d, b[i].hold * k[i]), p[i], b[i].drag), 1.0 / (k[i] + b[i].drag)), b[i].drag * k[i] / (k[i] + b[i].drag)),
                };
            }
            let (mut under, mut same) = ([0.0; 2], true);
            for i in 0..n {
                let w = add(p[i], under, -k[i]);
                let bears = size(w);
                let now = if bears <= b[i].hold { s[i] = w; None } else {
                    let d = times(w, 1.0 / bears); let slip = (bears - b[i].hold) / (k[i] + b[i].drag);
                    s[i] = times(d, b[i].hold + b[i].drag * slip);
                    under = add(under, d, slip);
                    Some(d)
                };
                same &= match (way[i], now) { (None, None) => true, (Some(a), Some(c)) => size(add(a, c, -1.0)) < 1e-10, _ => false };
                way[i] = now;
                u[i] = under;
            }
            if same { return (u, s, true); }
        }
        let mut moved = 0.0f64;
        for i in 0..n { u[i] = add(b[i].free, add(s[i], if i + 1 < n { s[i + 1] } else { [0.0; 2] }, -1.0), -1.0 / b[i].mass); }
        for i in 0..n {
            let (below, ease) = if i > 0 { (u[i - 1], 1.0 / b[i].mass + 1.0 / b[i - 1].mass) } else { ([0.0; 2], 1.0 / b[i].mass) };
            let r = add(add(u[i], below, -1.0), s[i], ease); let v = size(r);
            let mut now = times(r, 1.0 / ease);
            way[i] = None;
            if v > ease * b[i].hold { let d = times(r, 1.0 / v); way[i] = Some(d); now = times(add(r, d, -(v - ease * b[i].hold) / (1.0 + ease * b[i].drag)), 1.0 / ease); }
            let d = add(now, s[i], -1.0);
            moved = moved.max(size(d) * ease);
            s[i] = now;
            u[i] = add(u[i], d, -1.0 / b[i].mass);
            if i > 0 { u[i - 1] = add(u[i - 1], d, 1.0 / b[i - 1].mass); }
        }
        if moved < 1e-13 { return (u, s, true); }
    }
    (u, s, false)
}

/// How far an answer is from obeying the contact law and Newton's second law, as a speed. There is one right answer,
/// and only it gives zero.
pub fn wrong(b: &[Body], u: &[V], s: &[V]) -> f64 {
    let mut worst = 0.0f64;
    for i in 0..b.len() {
        let up = if i + 1 < b.len() { s[i + 1] } else { [0.0; 2] };
        let newton = size(add(add(times(add(u[i], b[i].free, -1.0), b[i].mass), s[i], 1.0), up, -1.0));
        let r = if i > 0 { add(u[i], u[i - 1], -1.0) } else { u[i] };
        let slip = size(r);
        let law = if slip < 1e-12 { (size(s[i]) - b[i].hold).max(0.0) } else { size(add(s[i], r, -(b[i].hold / slip + b[i].drag))) };
        worst = worst.max(newton.max(law) / b[i].mass);
    }
    worst
}

/// Energy of motion, J/m2.
pub fn motion(b: &[Body], u: &[V]) -> f64 { b.iter().zip(u).map(|(b, u)| 0.5 * b.mass * size(*u).powi(2)).sum() }
