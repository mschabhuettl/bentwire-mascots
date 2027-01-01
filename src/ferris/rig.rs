//! Ferris's vector rig: a small crab seen from the front. A wide, flat oval body with a
//! bumpy top edge (dark along its lower rim, lit on top), two round eyes on short stalks on
//! top of it (stalks as long as the pose's coil, bent by its curl), a wide mouth on the
//! front, two raised claws (the arms: a crab holds them up, so the table's relaxed arm is
//! raised here; a claw opens as its forearm bends up) and three pointed legs a side, which
//! step sideways by the pose's `hands` (phase, degrees) as far as its `droop` (0 to 1) says.
//! The whole figure can rock about the ground point. Every measure is in canvas units of the
//! 128 x 128 canvas, y down, before [`ZOOM`].

use bentwire_convert::own::parts::{self, Body, EDGE};
use bentwire_convert::own::pose::{Brows, Eyes, Mouth, Pose, REST, bezier, dir};
use bentwire_convert::own::raster::{P, Role, Shape};

const CX: f64 = 64.0;
const GROUND: f64 = 118.0;
/// Bottom of the body, its half width and half height.
const BOTTOM: f64 = 110.0;
const BODY_RX: f64 = 28.0;
const BODY_RY: f64 = 14.0;
/// Eye centres above the body's top: fixed part and stalk (times the pose's coil).
const EYE_UP: f64 = 1.0;
const STALK: f64 = 6.0;
/// The eyes sit this much farther apart than the shared head frame's.
const SPREAD: f64 = 1.25;
/// Shoulders: out from the body's centre, up from it.
const SHOULDER: (f64, f64) = (23.0, 3.0);
/// Claw arm widths and lengths.
const UPPER_W: f64 = 4.6;
const FORE_W: f64 = 4.2;
const UPPER: f64 = 8.0;
const FORE: f64 = 6.5;
/// Width of the magnifier's handle.
const HANDLE: f64 = 2.4;
/// Mouth centre below the body's centre.
const MOUTH_DY: f64 = 3.0;
/// Mouth picture cell (mouth sheet).
pub const MOUTH: [u32; 2] = [26, 14];
/// The whole figure is drawn this much larger than the measures above.
const ZOOM: f64 = 1.1;

const DARK: Role = Role::Rgb([0xa8, 0x30, 0x04]);
const MAIN: Role = Role::Rgb([0xf7, 0x4c, 0x00]);
const LIGHT: Role = Role::Rgb([0xff, 0x9a, 0x5a]);

/// Ferris's colours; the retro palette is this list in order, after the transparent index 0.
pub const ROLES: [Role; 10] = [
    Role::Ink,
    DARK,
    MAIN,
    LIGHT,
    Role::White,
    Role::MouthDark,
    Role::Tongue,
    Role::Yellow,
    Role::Blue,
    Role::Grey,
];

/// Placement of a pose: figure transform, body and head frame.
struct Rig {
    p: Pose,
    ws: f64,
    /// Body centre and half height.
    body: P,
    ry: f64,
    /// Eye frame: centre between the eyes and rotation.
    head: P,
    rot: (f64, f64),
    rock: (f64, f64),
}

impl Body for Rig {
    fn pose(&self) -> &Pose {
        &self.p
    }

    fn ws(&self) -> f64 {
        self.ws
    }

    fn t(&self, q: P) -> P {
        let (x, y) = (
            (q.0 - CX) * self.p.sx * ZOOM,
            (q.1 - GROUND) * self.p.sy * ZOOM,
        );
        let (c, s) = self.rock;
        (
            CX + x * c - y * s + self.p.dx,
            GROUND + x * s + y * c + self.p.dy,
        )
    }

    fn h(&self, u: f64, v: f64) -> P {
        self.t(self.hf(u, v))
    }

    fn head(&self) -> P {
        self.t(self.head)
    }

    fn left_hand(&self) -> P {
        self.arm(0).2
    }
}

impl Rig {
    fn new(p: &Pose) -> Rig {
        // A little squash and stretch with the coil.
        let ry = BODY_RY * (1.0 + 0.3 * (p.coil - 1.0));
        let body = (CX + 0.3 * p.lean, BOTTOM - ry);
        let top = body.1 - ry;
        Rig {
            p: *p,
            ws: (p.sx + p.sy) / 2.0 * ZOOM,
            body,
            ry,
            head: (
                CX + p.lean,
                top - EYE_UP - STALK * p.coil + 3.0 + 0.7 * p.nod,
            ),
            rot: dir(p.tilt),
            rock: dir(p.rock),
        }
    }

    /// Eye frame (origin between the eyes, tilted, spread) to figure coordinates.
    fn hf(&self, u: f64, v: f64) -> P {
        let (c, s) = self.rot;
        let u = u * SPREAD;
        (self.head.0 + u * c - v * s, self.head.1 + u * s + v * c)
    }

    /// The body's outline (figure coordinates) around `c`: an ellipse whose top edge bulges
    /// in five round bumps.
    fn shell(&self, c: P, rx: f64, ry: f64) -> Vec<P> {
        let n = 90;
        (0..n)
            .map(|i| {
                let a = 360.0 * i as f64 / n as f64;
                let (co, si) = dir(a);
                // |sin| of five half waves over the top half, strongest on top.
                let bump = if si < 0.0 {
                    dir(5.0 * (a - 180.0)).1.abs() * (-si).min(0.8) / 0.8
                } else {
                    0.0
                };
                let k = 1.0 + 0.2 * bump;
                (c.0 + rx * co * (1.0 + 0.03 * bump), c.1 + ry * si * k)
            })
            .collect()
    }

    /// Shoulder, elbow, hand, hand direction (degrees) and how far the claw opens
    /// (degrees) of a claw arm, figure coordinates. The table's relaxed arm (its elbow bent
    /// down, as at rest) is raised here: claws are held up.
    fn arm(&self, side: usize) -> (P, P, P, f64, f64) {
        let s = if side == 0 { -1.0 } else { 1.0 };
        let b0 = self.p.arms[side].1;
        let (a, b) = claw(self.p.arms[side]);
        let sh = (self.body.0 + s * SHOULDER.0, self.body.1 - SHOULDER.1);
        let (ca, sa) = dir(a);
        let e = (sh.0 + s * UPPER * sa, sh.1 + UPPER * ca);
        let (cb, sb) = dir(a + b);
        let hand = (e.0 + s * FORE * sb, e.1 + FORE * cb);
        // Open from a bend of 40 to 80, shut again from 110 to 150 (curled in).
        let gape = 16.0 + 42.0 * ((b0 - 40.0) / 40.0).clamp(0.0, 1.0)
            - 42.0 * ((b0 - 110.0) / 40.0).clamp(0.0, 1.0);
        (sh, e, hand, if side == 0 { -(a + b) } else { a + b }, gape)
    }
}

/// The arm angles (upper arm, elbow bend) the rig draws for the table's: its relaxed arm
/// (the elbow bent down, as at rest) is raised, claws held up and out.
pub fn claw((a, b): (f64, f64)) -> (f64, f64) {
    let w = ((-b - 20.0) / 60.0).clamp(0.0, 1.0);
    (a + 45.0 * w, b + 145.0 * w)
}

/// A point `l` from `q` in direction `deg` (0 down, 90 screen right).
fn step(q: P, deg: f64, l: f64) -> P {
    let (c, s) = dir(deg);
    (q.0 + l * s, q.1 + l * c)
}

/// The outline of a stroke along `pts` whose width goes through `w` (one per point).
fn taper(pts: &[P], w: &[f64]) -> Vec<P> {
    let n = pts.len();
    let side = |k: f64| -> Vec<P> {
        (0..n)
            .map(|i| {
                let (a, b) = (pts[i.saturating_sub(1)], pts[(i + 1).min(n - 1)]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let l = (dx * dx + dy * dy).sqrt().max(1e-9);
                let h = k * w[i] / 2.0;
                (pts[i].0 - dy / l * h, pts[i].1 + dx / l * h)
            })
            .collect()
    };
    let mut o = side(1.0);
    o.extend(side(-1.0).into_iter().rev());
    o
}

fn closed(pts: &[P]) -> Vec<P> {
    let mut c = pts.to_vec();
    c.push(pts[0]);
    c
}

/// The shapes of `p`, back to front. `retro` adapts line widths to hard pixels and leaves out
/// the translucent shadow.
pub fn shapes(p: &Pose, retro: bool) -> Vec<Shape> {
    let r = Rig::new(p);
    let ws = r.ws;
    let ink = |w: f64| if retro { w.max(1.2) } else { w } * ws;
    let tp = |pts: &[P]| -> Vec<P> { pts.iter().map(|&q| r.t(q)).collect() };
    let mut out = Vec::new();
    // The shadow stays on the ground, smaller as the crab hops.
    out.push(Shape::Shadow(
        (CX + p.dx, GROUND - 0.5),
        33.0 * p.sx * ZOOM * (1.0 + p.dy / 50.0).max(0.5),
        3.2 * ZOOM,
        0.22,
    ));
    // Legs behind the body: three a side, up to a knee and down to a point on the ground;
    // stepping, every other one lifts and swings sideways.
    let (bx, by) = r.body;
    for (si, s) in [-1.0f64, 1.0].into_iter().enumerate() {
        for (i, (base, knee, tip)) in [
            ((8.0, 9.0), (18.0, 12.0), (23.0, GROUND)),
            ((14.0, 7.0), (26.0, 7.0), (33.0, GROUND)),
            ((19.0, 3.0), (32.0, 0.0), (39.0, GROUND)),
        ]
        .into_iter()
        .enumerate()
        {
            let (co, sn) = dir(p.hands + if (i + si) % 2 == 0 { 0.0 } else { 180.0 });
            let swing = 2.6 * p.droop * sn;
            let lift = 3.0 * p.droop * co.max(0.0);
            let pts = [
                (bx + s * base.0, by + base.1),
                (bx + s * knee.0 + 0.5 * swing, by + knee.1 - lift),
                (CX + s * tip.0 + swing, tip.1 - lift),
            ];
            let leg = tp(&taper(&pts, &[4.4, 3.4, 0.5]));
            out.push(Shape::Stroke(closed(&leg), 2.0 * EDGE * ws, Role::Ink));
            out.push(Shape::Polygon(leg, if i == 1 { DARK } else { MAIN }));
        }
    }
    // Eye stalks from inside the body up to the eyes, bent by the curl.
    let top = by - r.ry;
    let bend = p.curl / 6.0;
    for side in [-1.0, 1.0] {
        let base = (bx + side * 7.0, top + 5.0);
        let eye = r.hf(side * 7.0, -3.0);
        let mid = (
            (base.0 + eye.0) / 2.0 + bend,
            (base.1 + eye.1) / 2.0 + bend.abs() * 0.3,
        );
        parts::stick(&r, &mut out, &bezier(base, mid, mid, eye, 8), 3.4, MAIN);
    }
    // Body: the dark rim below, the lit part, highlights on top, the edge.
    let outline = tp(&r.shell(r.body, BODY_RX, r.ry));
    out.push(Shape::Polygon(outline.clone(), DARK));
    out.push(Shape::Polygon(
        tp(&r.shell((bx, by - 1.8), BODY_RX - 1.4, r.ry - 2.0)),
        MAIN,
    ));
    out.push(Shape::Polygon(
        tp(&oval_pts((bx - 9.0, by - r.ry * 0.5), 9.0, 2.6, 24)),
        LIGHT,
    ));
    out.push(Shape::Polygon(
        tp(&oval_pts((bx + 12.0, by - r.ry * 0.55), 3.2, 1.6, 12)),
        LIGHT,
    ));
    out.push(Shape::Stroke(closed(&outline), 2.0 * EDGE * ws, Role::Ink));
    // Eyes, with a glint; shut ones are lidded balls.
    if matches!(p.eyes, Eyes::Closed | Eyes::Happy) {
        for side in [-1.0, 1.0] {
            let e = r.h(side * 7.0, -3.0);
            out.push(Shape::Disc(e, (5.0 + EDGE) * ws, Role::Ink));
            out.push(Shape::Disc(e, 5.0 * ws, MAIN));
        }
    }
    // No eyebrows are described for Ferris: the brow of parts::eyes (the last shape of each eye) is
    // drawn only when the pose moves it.
    let mut eyes = Vec::new();
    parts::eyes(&r, &mut eyes, retro, MAIN);
    if p.brows == Brows::Neutral {
        eyes.remove(eyes.len() - 1);
        eyes.remove(eyes.len() / 2);
    }
    out.append(&mut eyes);
    if matches!(p.eyes, Eyes::Open | Eyes::Wide) {
        let (rad, pr) = if p.eyes == Eyes::Wide {
            (5.8, 1.9)
        } else {
            (5.0, 2.3)
        };
        let reach = rad - pr - 0.6;
        for side in [-1.0, 1.0] {
            let pc = r.h(side * 7.0 + p.look.0 * reach, -3.0 + p.look.1 * reach);
            out.push(Shape::Disc(
                (pc.0 - 0.8 * ws, pc.1 - 0.9 * ws),
                if retro { 0.9 } else { 0.75 } * ws,
                Role::White,
            ));
        }
    }
    // Mouth.
    let mc = (bx, by + MOUTH_DY);
    let m = |u: f64, v: f64| r.t((mc.0 + 1.5 * u, mc.1 + v));
    match p.mouth {
        Mouth::Smile if p.upright() => {}
        Mouth::Smile => out.push(Shape::Stroke(
            smile().into_iter().map(|(u, v)| m(u / 1.5, v)).collect(),
            ink(1.4),
            Role::Ink,
        )),
        mo => parts::mouth(&mut out, &m, mo, ws, retro),
    }
    parts::paper(&r, &mut out, CX + 30.0, 97.0);
    // Claws: edges first, so that arm, palm and fingers join without lines between them.
    for side in 0..2 {
        let (sh, e, hand, hd, gape) = r.arm(side);
        let pc = step(hand, hd, 3.5);
        let palm = oval_dir(pc, hd, 6.6, 5.2, 24);
        let fingers: Vec<Vec<P>> = [-1.0, 1.0]
            .into_iter()
            .map(|f| {
                let (ac, as_) = dir(hd + 90.0);
                let b = step((pc.0 + f * 2.2 * as_, pc.1 + f * 2.2 * ac), hd, 3.8);
                let mid = step(b, hd + f * (gape / 2.0 + 6.0), 5.2);
                let tip = step(mid, hd + f * (gape / 2.0 - 32.0), 5.0);
                tp(&taper(&[b, mid, tip], &[4.6, 3.6, 0.7]))
            })
            .collect();
        for (fill, extra) in [(Role::Ink, 2.0 * EDGE), (MAIN, 0.0)] {
            let w = |x: f64| (x + extra) * ws;
            out.push(Shape::Stroke(tp(&[sh, e]), w(UPPER_W), fill));
            out.push(Shape::Stroke(tp(&[e, hand]), w(FORE_W), fill));
            for part in fingers.iter().chain([&tp(&palm)]) {
                if fill == Role::Ink {
                    out.push(Shape::Stroke(closed(part), extra * ws, fill));
                } else {
                    out.push(Shape::Polygon(part.clone(), fill));
                }
            }
        }
        out.push(Shape::Polygon(
            tp(&oval_dir(
                step(pc, hd + 90.0 * if side == 0 { 1.0 } else { -1.0 }, 1.6),
                hd,
                2.6,
                1.2,
                12,
            )),
            LIGHT,
        ));
        if side == 1 {
            parts::hand_prop(&r, &mut out, step(pc, hd, 7.5), hd, HANDLE, retro);
        }
    }
    parts::head_prop(&r, &mut out);
    out
}

/// Points of an axis-aligned ellipse.
fn oval_pts(c: P, rx: f64, ry: f64, n: usize) -> Vec<P> {
    (0..n)
        .map(|i| {
            let (co, si) = dir(360.0 * i as f64 / n as f64);
            (c.0 + rx * co, c.1 + ry * si)
        })
        .collect()
}

/// Points of an ellipse around `c`, `along` long in direction `deg` (as [`step`]) and
/// `across` wide.
fn oval_dir(c: P, deg: f64, along: f64, across: f64, n: usize) -> Vec<P> {
    let (dc, ds) = dir(deg);
    (0..n)
        .map(|i| {
            let (co, si) = dir(360.0 * i as f64 / n as f64);
            let (a, b) = (along * co, across * si);
            (c.0 + a * ds + b * dc, c.1 + a * dc - b * ds)
        })
        .collect()
}

/// The wide closed smile around (0, 0).
fn smile() -> Vec<P> {
    (0..=12)
        .map(|i| {
            let t = -1.0 + i as f64 / 6.0;
            let t3 = t * t * t;
            (8.0 * t, -1.6 + 3.4 * (1.0 - t * t) - 0.5 * t3 * t3)
        })
        .collect()
}

/// Top-left of the mouth picture on an upright pose (canvas units, whole pixels).
pub fn mouth_at(p: &Pose) -> (i32, i32) {
    let r = Rig::new(p);
    let c = r.t((r.body.0, r.body.1 + MOUTH_DY));
    (
        (c.0 - MOUTH[0] as f64 / 2.0).round() as i32,
        (c.1 - MOUTH[1] as f64 / 2.0).round() as i32,
    )
}

/// The mouth pictures in the cell (Agent mouth types 0..6, then 7, the wide smile), as
/// [`parts::mouth_picture`] but wider, each on a patch of the body's orange.
pub fn mouth_shapes(t: u8, retro: bool) -> Vec<Shape> {
    let centre = (MOUTH[0] as f64 / 2.0, MOUTH[1] as f64 / 2.0);
    let c = (0.0, 0.0);
    let mut out = vec![Shape::Ellipse(c, 10.6, 4.8, MAIN)];
    let ink = if retro { 1.3 } else { 1.2 };
    match t {
        7 => out.push(Shape::Stroke(smile(), 1.4, Role::Ink)),
        0 => {
            out.push(Shape::Stroke(vec![(-6.0, 0.4), (6.0, 0.4)], 2.2, Role::Ink));
            out.push(Shape::Stroke(
                vec![(-4.6, 0.4), (4.6, 0.4)],
                0.9,
                Role::MouthDark,
            ));
        }
        _ => {
            let (rx, ry) = [
                (0.0, 0.0),
                (5.6, 1.3),
                (6.2, 2.2),
                (6.6, 2.8),
                (7.0, 3.4),
                (4.8, 2.7),
                (3.2, 2.7),
            ][t as usize];
            out.push(Shape::Ellipse(c, rx + ink, ry + ink, Role::Ink));
            out.push(Shape::Ellipse(c, rx, ry, Role::MouthDark));
            if matches!(t, 2 | 5) {
                out.push(Shape::Ellipse(
                    (0.0, -ry * 0.6),
                    rx * 0.7,
                    ry * 0.4,
                    Role::White,
                ));
            }
            if matches!(t, 3 | 4) {
                out.push(Shape::Ellipse(
                    (0.0, ry * 0.5),
                    rx * 0.5,
                    ry * 0.4,
                    Role::Tongue,
                ));
            }
        }
    }
    out.iter().map(|s| s.scaled(c, ZOOM, centre)).collect()
}

/// The tray icon: the eyes and the top of the body, from `origin` at `k` pixels per unit.
pub fn icon_view(retro: bool) -> (P, f64) {
    let r = Rig::new(&REST);
    let c = r.t((CX, 83.0));
    let side = if retro { 64.0 } else { 70.0 } * ZOOM;
    ((c.0 - side / 2.0, c.1 - side / 2.0), 32.0 / side)
}
