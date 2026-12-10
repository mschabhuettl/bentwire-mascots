//! Tux's vector rig: a plump penguin standing upright, seen from the front. A pear-shaped
//! dark body (an egg, wider below, and a round head on top, joined at the sides), a large
//! cream belly, a cream face mask of two lobes around the eyes and one round the beak, a
//! broad yellow-orange beak (the mouth: upper and lower half), two wide feet flat on the
//! ground and two tapered flippers (the arms). The whole figure can rock about the ground
//! point (the pose's rock: the waddle and the belly slide). Every measure is in canvas units
//! of the 128 x 128 canvas, y down, before [`ZOOM`].

use bentwire_convert::own::parts::{self, Body, EDGE};
use bentwire_convert::own::pose::{Mouth, Pose, REST, dir};
use bentwire_convert::own::raster::{P, Role, Shape};

const CX: f64 = 64.0;
const GROUND: f64 = 118.0;
/// Bottom of the body, its half width and half height (times the pose's coil), and how much
/// wider the egg is below than above.
const BOTTOM: f64 = 116.5;
const BODY_RX: f64 = 25.5;
const BODY_RY: f64 = 23.0;
const PEAR: f64 = 0.2;
/// Head radius and its centre above the top of the body.
const HEAD_R: f64 = 18.0;
const HEAD_UP: f64 = 8.0;
/// Flipper lengths (shoulder to elbow, elbow to tip) and half widths (root, tip).
const UPPER: f64 = 11.0;
const FORE: f64 = 11.0;
const ROOT_W: f64 = 4.8;
const TIP_W: f64 = 1.5;
/// Width of the magnifier's handle.
const HANDLE: f64 = 2.4;
/// Beak centre below the head centre (head-local).
const BEAK_Y: f64 = 7.5;
/// Mouth picture cell (mouth sheet) and the beak centre in it.
pub const MOUTH: [u32; 2] = [30, 20];
const MOUTH_C: P = (15.0, 7.0);
/// The whole figure is drawn this much larger than the measures above.
const ZOOM: f64 = 1.2;

/// Very dark blue-grey back, head and flippers, and its lighter rim.
const DARK: Role = Role::Rgb([0x2a, 0x2e, 0x3a]);
const RIM: Role = Role::Rgb([0x62, 0x6c, 0x84]);
/// The slightly cream white of belly and face, and its shade.
pub const CREAM: Role = Role::Rgb([0xfb, 0xf6, 0xe6]);
const CREAM_SHADE: Role = Role::Rgb([0xdc, 0xd5, 0xc6]);
/// Beak and feet.
const BEAK: Role = Role::Rgb([0xf8, 0xb4, 0x28]);
const BEAK_DARK: Role = Role::Rgb([0xd2, 0x74, 0x10]);
const BEAK_LIGHT: Role = Role::Rgb([0xff, 0xdc, 0x70]);

/// Tux's colours; the retro palette is this list in order, after the transparent index 0.
pub const ROLES: [Role; 14] = [
    Role::Ink,
    DARK,
    RIM,
    Role::White,
    CREAM,
    CREAM_SHADE,
    BEAK,
    BEAK_DARK,
    BEAK_LIGHT,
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
        let (c, s) = self.rot;
        self.t((self.head.0 + u * c - v * s, self.head.1 + u * s + v * c))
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
        let ry = BODY_RY * p.coil;
        let body = (CX, BOTTOM - ry);
        Rig {
            p: *p,
            ws: (p.sx + p.sy) / 2.0 * ZOOM,
            body,
            ry,
            head: (CX + p.lean, body.1 - ry - HEAD_UP + p.nod),
            rot: dir(p.tilt),
            rock: dir(p.rock),
        }
    }

    /// A point of the body's egg at angle `a` (degrees, 0 = right, 90 = down), `inset` inside.
    fn egg(&self, a: f64, inset: f64) -> P {
        let (c, s) = dir(a);
        (
            self.body.0 + (BODY_RX - inset) * c * (1.0 + PEAR * s),
            self.body.1 + (self.ry - inset) * s,
        )
    }

    /// Shoulder, elbow, tip and tip direction (degrees) of a flipper, figure coordinates.
    fn arm(&self, side: usize) -> (P, P, P, f64) {
        let s = if side == 0 { -1.0 } else { 1.0 };
        let (a, b) = self.p.arms[side];
        // A flipper has no real elbow: bent in, it curls only a little, and bent out at most
        // 100 degrees, so that its blade never folds over itself.
        let b = if b < 0.0 { b * 0.55 } else { b.min(100.0) };
        let sh = (CX + s * (BODY_RX - 7.5), self.body.1 - self.ry * 0.5);
        let (ca, sa) = dir(a);
        let e = (sh.0 + s * UPPER * sa, sh.1 + UPPER * ca);
        let (cb, sb) = dir(a + b);
        let hand = (e.0 + s * FORE * sb, e.1 + FORE * cb);
        (sh, e, hand, if side == 0 { -(a + b) } else { a + b })
    }

    /// Head-local ellipse points, canvas.
    fn head_oval(&self, c: P, rx: f64, ry: f64, n: usize) -> Vec<P> {
        (0..n)
            .map(|i| {
                let (co, si) = dir(360.0 * i as f64 / n as f64);
                self.h(c.0 + rx * co, c.1 + ry * si)
            })
            .collect()
    }

    /// Figure-coordinate ellipse points, canvas.
    fn oval(&self, c: P, rx: f64, ry: f64, n: usize) -> Vec<P> {
        (0..n)
            .map(|i| {
                let (co, si) = dir(360.0 * i as f64 / n as f64);
                self.t((c.0 + rx * co, c.1 + ry * si))
            })
            .collect()
    }
}

/// A closed ink edge around canvas points.
fn edge(out: &mut Vec<Shape>, pts: &[P], w: f64) {
    let mut closed = pts.to_vec();
    closed.push(pts[0]);
    out.push(Shape::Stroke(closed, w, Role::Ink));
}

/// The shapes of `p`, back to front. `retro` adapts line widths to hard pixels and leaves out
/// the translucent shadow.
pub fn shapes(p: &Pose, retro: bool) -> Vec<Shape> {
    let r = Rig::new(p);
    let ws = r.ws;
    let ink = |w: f64| if retro { w.max(1.2) } else { w } * ws;
    let mut out = Vec::new();
    // The shadow stays level when the penguin rocks, under his body; longer when he lies.
    let (rc, rs) = r.rock;
    out.push(Shape::Shadow(
        (r.t(r.body).0, GROUND - 1.0 + p.dy * rc),
        (27.0 + 14.0 * rs.abs()) * ZOOM * p.sx,
        3.4 * ZOOM * p.sx,
        0.24,
    ));
    // Body: the egg and the neck that joins it to the head; edges first, so that the parts
    // join without lines between them.
    let egg: Vec<P> = (0..48).map(|i| r.t(r.egg(i as f64 * 7.5, 0.0))).collect();
    let hx = r.head.0;
    let neck_y = r.body.1 - r.ry * 0.4;
    let neck_w = r.egg(-23.6, 0.0).0 - CX;
    let neck: Vec<P> = [
        (hx - HEAD_R * 0.96, r.head.1 + 4.0),
        (CX - neck_w, neck_y),
        (CX + neck_w, neck_y),
        (hx + HEAD_R * 0.96, r.head.1 + 4.0),
    ]
    .into_iter()
    .map(|q| r.t(q))
    .collect();
    for part in [&egg, &neck] {
        edge(&mut out, part, 2.0 * EDGE * ws);
        out.push(Shape::Polygon(part.to_vec(), Role::Ink));
    }
    out.push(Shape::Polygon(egg, DARK));
    out.push(Shape::Polygon(neck, DARK));
    // The lighter rim on the lit (upper left) side of the body.
    let rim: Vec<P> = (0..=12)
        .map(|i| r.t(r.egg(150.0 + 7.0 * i as f64, 1.8)))
        .collect();
    out.push(Shape::Stroke(rim, ink(1.5), RIM));
    // Belly: shade below and right, the cream part up and left.
    let (bx, by) = r.body;
    let belly = |dx: f64, dy: f64, shrink: f64| -> Vec<P> {
        (0..40)
            .map(|i| {
                let (c, s) = dir(i as f64 * 9.0);
                r.t((
                    bx + dx + (19.0 - shrink) * c * (1.0 + PEAR * s),
                    by + 3.5 + dy + (r.ry - 4.0 - shrink) * s,
                ))
            })
            .collect()
    };
    out.push(Shape::Polygon(belly(0.0, 0.0, 0.0), CREAM_SHADE));
    out.push(Shape::Polygon(belly(-1.2, -1.6, 1.6), CREAM));
    // Head: edge, the dark disc, the rim, then the face mask.
    let hc = r.h(0.0, 0.0);
    out.push(Shape::Disc(hc, (HEAD_R + EDGE) * ws, Role::Ink));
    out.push(Shape::Disc(hc, HEAD_R * ws, DARK));
    let head_rim: Vec<P> = (0..=12)
        .map(|i| {
            let (c, s) = dir(165.0 + 9.0 * i as f64);
            let q = (r.head.0 + (HEAD_R - 1.8) * c, r.head.1 + (HEAD_R - 1.8) * s);
            r.t(q)
        })
        .collect();
    out.push(Shape::Stroke(head_rim, ink(1.5), RIM));
    for side in [-1.0, 1.0] {
        out.push(Shape::Polygon(
            r.head_oval((side * 7.0, -4.6), 7.6, 10.4, 28),
            CREAM,
        ));
    }
    out.push(Shape::Polygon(
        r.head_oval((0.0, 8.0), 12.5, 7.4, 28),
        CREAM,
    ));
    parts::eyes(&r, &mut out, retro, CREAM);
    match p.mouth {
        Mouth::Smile if p.upright() => {}
        m => beak(
            &mut out,
            &|u, v| r.h(u, BEAK_Y + v),
            ws,
            retro,
            expression(m),
        ),
    }
    // Feet, flat on the ground in front of the body.
    for s in [-1.0, 1.0] {
        let fc = (CX + s * 11.5, GROUND - 2.4);
        let foot = r.oval(fc, 10.2, 3.5, 28);
        out.push(Shape::Polygon(foot.clone(), BEAK));
        out.push(Shape::Polygon(
            r.oval((fc.0 - 0.8, fc.1 - 0.9), 6.4, 1.5, 16),
            BEAK_LIGHT,
        ));
        edge(&mut out, &foot, ink(1.8));
        for k in [-1.0, 1.0] {
            let x = fc.0 + s * 1.0 + k * 3.2;
            out.push(Shape::Stroke(
                vec![r.t((x, fc.1 + 0.6)), r.t((x + k * 0.6, fc.1 + 3.0))],
                ink(1.1),
                BEAK_DARK,
            ));
        }
    }
    parts::paper(&r, &mut out, CX + 21.0, 86.0);
    // Flippers: a tapered blade from the shoulder round the elbow to the tip.
    for side in 0..2 {
        let (s, e, hand, hd) = r.arm(side);
        let n = 12;
        let curve: Vec<(P, P)> = (0..=n)
            .map(|i| {
                let t = i as f64 / n as f64;
                let u = 1.0 - t;
                let q = (
                    u * u * s.0 + 2.0 * u * t * e.0 + t * t * hand.0,
                    u * u * s.1 + 2.0 * u * t * e.1 + t * t * hand.1,
                );
                let d = (
                    2.0 * u * (e.0 - s.0) + 2.0 * t * (hand.0 - e.0),
                    2.0 * u * (e.1 - s.1) + 2.0 * t * (hand.1 - e.1),
                );
                let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
                (q, (-d.1 / l, d.0 / l))
            })
            .collect();
        let width = |i: usize| {
            let t = i as f64 / n as f64;
            ROOT_W + (TIP_W - ROOT_W) * t * t.sqrt()
        };
        let one: Vec<P> = (0..=n)
            .map(|i| {
                let (q, nv) = curve[i];
                (q.0 + nv.0 * width(i), q.1 + nv.1 * width(i))
            })
            .collect();
        let other: Vec<P> = (0..=n)
            .map(|i| {
                let (q, nv) = curve[i];
                (q.0 - nv.0 * width(i), q.1 - nv.1 * width(i))
            })
            .collect();
        // Round tip from one edge to the other.
        let (tq, tn) = curve[n];
        let tip: Vec<P> = (1..6)
            .map(|k| {
                let a = 180.0 * k as f64 / 6.0;
                let (c, sn) = dir(a);
                let along = (tn.1, -tn.0);
                let w = width(n);
                (
                    tq.0 + w * (tn.0 * c + along.0 * sn),
                    tq.1 + w * (tn.1 * c + along.1 * sn),
                )
            })
            .collect();
        let outline: Vec<P> = one
            .iter()
            .copied()
            .chain(tip)
            .chain(other.iter().rev().copied())
            .map(|q| r.t(q))
            .collect();
        out.push(Shape::Polygon(outline.clone(), DARK));
        out.push(Shape::Stroke(outline, 2.0 * EDGE * ws, Role::Ink));
        // The rim on the edge that faces up and left.
        let mid = curve[n / 2].1;
        let lit = if mid.0 + mid.1 < 0.0 { 1.0 } else { -1.0 };
        let rim: Vec<P> = (2..n)
            .map(|i| {
                let (q, nv) = curve[i];
                let w = (width(i) - 1.6).max(0.4) * lit;
                r.t((q.0 + nv.0 * w, q.1 + nv.1 * w))
            })
            .collect();
        out.push(Shape::Stroke(rim, ink(1.2), RIM));
        if side == 1 {
            let (hc, hs) = dir(hd);
            let c = (hand.0 + 2.0 * hs, hand.1 + 2.0 * hc);
            parts::hand_prop(&r, &mut out, c, hd, HANDLE, retro);
        }
    }
    parts::head_prop(&r, &mut out);
    out
}

/// How a beak is opened and shaped.
#[derive(Clone, Copy)]
struct Beak {
    /// Lower half this far down.
    open: f64,
    /// Width factor.
    wide: f64,
    /// The split line's sag in the middle: positive smiles, negative frowns.
    smile: f64,
    wavy: bool,
    tongue: bool,
}

const CLOSED: Beak = Beak {
    open: 0.0,
    wide: 1.0,
    smile: 1.4,
    wavy: false,
    tongue: false,
};

fn expression(m: Mouth) -> Beak {
    match m {
        Mouth::Smile => CLOSED,
        Mouth::Grin => Beak {
            open: 3.2,
            wide: 1.06,
            smile: 2.0,
            tongue: true,
            ..CLOSED
        },
        Mouth::Frown => Beak {
            smile: -1.4,
            ..CLOSED
        },
        Mouth::O => Beak {
            open: 3.6,
            wide: 0.8,
            smile: 0.3,
            ..CLOSED
        },
        Mouth::Flat => Beak {
            smile: 0.0,
            ..CLOSED
        },
        Mouth::Wavy => Beak {
            smile: 0.0,
            wavy: true,
            ..CLOSED
        },
        Mouth::Yawn => Beak {
            open: 6.0,
            wide: 0.9,
            smile: 0.4,
            tongue: true,
            ..CLOSED
        },
    }
}

/// A broad beak around beak-local (0, 0), mapped by `m`; widths times `ws`.
fn beak(out: &mut Vec<Shape>, m: &dyn Fn(f64, f64) -> P, ws: f64, retro: bool, b: Beak) {
    let ink = if retro { 1.3 } else { 1.1 } * ws;
    let ell = |c: P, rx: f64, ry: f64, a0: f64, a1: f64, n: usize| -> Vec<P> {
        (0..=n)
            .map(|i| {
                let (co, si) = dir(a0 + (a1 - a0) * i as f64 / n as f64);
                m(c.0 + rx * co, c.1 + ry * si)
            })
            .collect()
    };
    let rx = 10.0 * b.wide;
    // The split line from the left corner to the right one.
    let split: Vec<P> = (0..=12)
        .map(|i| {
            let t = -1.0 + i as f64 / 6.0;
            let wave = if b.wavy { 0.7 * dir(t * 540.0).1 } else { 0.0 };
            (rx * t, b.smile * (1.0 - t * t) + wave)
        })
        .collect();
    let jaw = 1.2 + b.open;
    let jaw_rx = 8.0 * b.wide;
    if b.open > 0.0 {
        // The opening, down to the top of the lower half.
        let mut inside: Vec<P> = split.iter().map(|&(u, v)| m(u * 0.9, v)).collect();
        inside.extend(ell((0.0, jaw), jaw_rx, 2.6, 0.0, -180.0, 12));
        out.push(Shape::Polygon(inside, Role::MouthDark));
        if b.tongue && !retro {
            out.push(Shape::Polygon(
                ell((0.0, jaw - 1.2), 3.4 * b.wide, 1.3, 0.0, 360.0, 12),
                Role::Tongue,
            ));
        }
    }
    // Lower half, then the upper half over it, with a highlight; the split line in dark
    // orange.
    let lower = ell((0.0, jaw), jaw_rx, 2.6, 0.0, 360.0, 20);
    out.push(Shape::Polygon(lower.clone(), BEAK_DARK));
    out.push(Shape::Polygon(
        ell((0.0, jaw - 0.5), jaw_rx - 1.2, 1.6, 0.0, 360.0, 16),
        BEAK,
    ));
    out.push(Shape::Stroke(
        {
            let mut c = lower.clone();
            c.push(lower[0]);
            c
        },
        ink,
        Role::Ink,
    ));
    let mut upper = ell((0.0, 0.0), rx, 4.2, 180.0, 360.0, 14);
    upper.extend(split.iter().rev().map(|&(u, v)| m(u, v)));
    out.push(Shape::Polygon(upper.clone(), BEAK));
    out.push(Shape::Polygon(
        ell((-2.6 * b.wide, -1.4), 3.0 * b.wide, 1.1, 0.0, 360.0, 12),
        BEAK_LIGHT,
    ));
    out.push(Shape::Stroke(
        split.iter().map(|&(u, v)| m(u, v)).collect(),
        if retro { 1.3 } else { 1.4 } * ws,
        BEAK_DARK,
    ));
    let mut closed = upper.clone();
    closed.push(upper[0]);
    out.push(Shape::Stroke(closed, ink, Role::Ink));
}

/// Top-left of the mouth picture on an upright pose (canvas units, whole pixels).
pub fn mouth_at(p: &Pose) -> (i32, i32) {
    let c = Rig::new(p).h(0.0, BEAK_Y);
    (
        (c.0 - MOUTH_C.0).round() as i32,
        (c.1 - MOUTH_C.1).round() as i32,
    )
}

/// The mouth pictures in the cell: Agent mouth types 0..6 (acs-format 5.4: closed, f/n,
/// t/d/s, e, a, sh, o/w), then 7 = the closed beak. Each sits on a cream patch (the face
/// mask) that covers the closed beak below it, hugging it so that it keeps off the eyes.
pub fn mouth_shapes(t: u8, retro: bool) -> Vec<Shape> {
    let patch: Vec<P> = (0..=24)
        .map(|i| {
            let (c, s) = dir(180.0 + 7.5 * i as f64);
            (11.2 * c, 5.4 * s)
        })
        .chain((0..=24).map(|i| {
            let (c, s) = dir(7.5 * i as f64);
            (9.4 * c, 1.2 + 4.0 * s)
        }))
        .collect();
    let mut out = vec![Shape::Polygon(patch, CREAM)];
    let (open, wide, smile) = [
        (0.0, 1.0, 0.3),
        (1.0, 1.0, 0.6),
        (2.0, 1.0, 0.8),
        (3.0, 1.0, 1.0),
        (4.4, 0.98, 1.0),
        (2.6, 0.84, 0.5),
        (3.4, 0.72, 0.3),
        (0.0, 1.0, 1.4),
    ][t as usize];
    let b = Beak {
        open,
        wide,
        smile,
        tongue: matches!(t, 3 | 4),
        ..CLOSED
    };
    beak(&mut out, &|u, v| (u, v), 1.0, retro, b);
    out.iter()
        .map(|s| s.scaled((0.0, 0.0), ZOOM, MOUTH_C))
        .collect()
}

/// The tray icon: the head, from `origin` at `k` pixels per unit.
pub fn icon_view(_retro: bool) -> (P, f64) {
    let r = Rig::new(&REST);
    let head = r.t(r.head);
    let side = 2.0 * (HEAD_R + 5.5) * ZOOM;
    (
        (head.0 - side / 2.0, head.1 - side / 2.0 + 2.5),
        32.0 / side,
    )
}
