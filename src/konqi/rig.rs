//! Konqi's vector rig: the KDE dragon (current design by Tyson Tan, CC BY-SA), drawn anew
//! from KDE's written description: "A green squishy dragon kid. 2 yellow antlers on his
//! head, shaped like letter K with the branches pointing outward. Wearing a red scarf with
//! a big white letter K on it. A few yellow spikes on his tail." Here: a plump green dragon
//! standing upright, seen from the front, a pear-shaped body with a pale belly, a wide round
//! head with a pale muzzle and two nostrils, the two antlers on top, the scarf round the
//! neck with one end hanging down the chest (the K on it), short arms, two feet and a tail
//! that comes out behind the body to the screen right and wags with the pose's curl. Every
//! measure is in canvas units of the 128 x 128 canvas, y down, before [`ZOOM`].
//!
//! This file is licensed CC BY-SA 4.0 like the drawing it describes (LICENSES/konqi.txt).

use bentwire_convert::own::parts::{self, Body, EDGE};
use bentwire_convert::own::pose::{Mouth, Pose, REST, dir};
use bentwire_convert::own::raster::{P, Role, Shape};

const CX: f64 = 64.0;
const GROUND: f64 = 118.0;
/// Bottom of the body, its half width and half height (times the pose's coil), and how much
/// wider it is below than above.
const BOTTOM: f64 = 116.5;
const BODY_RX: f64 = 18.5;
const BODY_RY: f64 = 17.5;
const PEAR: f64 = 0.18;
/// Head half width and half height; its centre this far above the body's top.
const HEAD_RX: f64 = 21.0;
const HEAD_RY: f64 = 16.5;
const HEAD_UP: f64 = 8.5;
/// The eyes are parts::eyes, this much larger and higher (head-local).
const EYE_K: f64 = 1.25;
const EYE_UP: f64 = 1.5;
/// Arm widths and lengths.
const ARM_W: f64 = 5.2;
const UPPER: f64 = 8.0;
const FORE: f64 = 7.5;
/// Width of the magnifier's handle.
const HANDLE: f64 = 2.4;
/// Mouth centre below the head centre (head-local).
const MOUTH_Y: f64 = 9.0;
/// Mouth picture cell (mouth sheet).
pub const MOUTH: [u32; 2] = [16, 12];
/// The whole figure is drawn this much larger than the measures above.
const ZOOM: f64 = 1.2;

const GREEN_DARK: Role = Role::Rgb([0x3c, 0x9a, 0x3e]);
const GREEN: Role = Role::Rgb([0x6c, 0xc8, 0x52]);
const GREEN_LIGHT: Role = Role::Rgb([0xa8, 0xe6, 0x86]);
/// Belly and muzzle.
const PALE: Role = Role::Rgb([0xe6, 0xf6, 0xc0]);
/// Antlers and tail spikes.
const HORN: Role = Role::Rgb([0xf8, 0xc8, 0x30]);
const HORN_DARK: Role = Role::Rgb([0xd4, 0x8c, 0x14]);
const SCARF: Role = Role::Rgb([0xe0, 0x34, 0x30]);
const SCARF_DARK: Role = Role::Rgb([0xa8, 0x1c, 0x24]);

/// Konqi's colours; the retro palette is this list in order, after the transparent index 0.
pub const ROLES: [Role; 15] = [
    Role::Ink,
    GREEN_DARK,
    GREEN,
    GREEN_LIGHT,
    PALE,
    HORN,
    HORN_DARK,
    SCARF,
    SCARF_DARK,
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
        self.t(self.hl(u, v))
    }

    fn head(&self) -> P {
        self.t(self.head)
    }

    fn left_hand(&self) -> P {
        self.arm(0).2
    }
}

/// The head frame scaled for the eyes: parts::eyes draws in it.
struct EyeFrame<'a>(&'a Rig);

impl Body for EyeFrame<'_> {
    fn pose(&self) -> &Pose {
        &self.0.p
    }

    fn ws(&self) -> f64 {
        self.0.ws * EYE_K
    }

    fn t(&self, q: P) -> P {
        self.0.t(q)
    }

    fn h(&self, u: f64, v: f64) -> P {
        self.0.h(u * EYE_K, v * EYE_K - EYE_UP)
    }

    fn head(&self) -> P {
        self.0.head()
    }

    fn left_hand(&self) -> P {
        self.0.left_hand()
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

    /// Head-local (origin at the head centre, tilted) to figure coordinates.
    fn hl(&self, u: f64, v: f64) -> P {
        let (c, s) = self.rot;
        (self.head.0 + u * c - v * s, self.head.1 + u * s + v * c)
    }

    /// A point of the body's pear at angle `a` (degrees, 0 = right, 90 = down), `inset`
    /// inside.
    fn pear(&self, a: f64, inset: f64) -> P {
        let (c, s) = dir(a);
        (
            self.body.0 + (BODY_RX - inset) * c * (1.0 + PEAR * s),
            self.body.1 + (self.ry - inset) * s,
        )
    }

    /// Points of an ellipse in head-local coordinates, to canvas.
    fn head_oval(&self, c: P, rx: f64, ry: f64, n: usize) -> Vec<P> {
        (0..n)
            .map(|i| {
                let (co, si) = dir(360.0 * i as f64 / n as f64);
                self.h(c.0 + rx * co, c.1 + ry * si)
            })
            .collect()
    }

    /// Points of an ellipse in figure coordinates, to canvas.
    fn oval(&self, c: P, rx: f64, ry: f64, n: usize) -> Vec<P> {
        (0..n)
            .map(|i| {
                let (co, si) = dir(360.0 * i as f64 / n as f64);
                self.t((c.0 + rx * co, c.1 + ry * si))
            })
            .collect()
    }

    /// Shoulder, elbow, hand and hand direction (degrees) of an arm, figure coordinates.
    fn arm(&self, side: usize) -> (P, P, P, f64) {
        let s = if side == 0 { -1.0 } else { 1.0 };
        let (a, b) = self.p.arms[side];
        let sh = (CX + s * (BODY_RX - 6.0), self.body.1 - self.ry * 0.45);
        let (ca, sa) = dir(a);
        let e = (sh.0 + s * UPPER * sa, sh.1 + UPPER * ca);
        let (cb, sb) = dir(a + b);
        let hand = (e.0 + s * FORE * sb, e.1 + FORE * cb);
        (sh, e, hand, if side == 0 { -(a + b) } else { a + b })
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
    out.push(Shape::Shadow(
        (r.t(r.body).0 + 3.0, GROUND - 1.0),
        27.0 * ZOOM * p.sx,
        3.2 * ZOOM * p.sx,
        0.22,
    ));
    tail(&r, &mut out, ink(1.0));
    // Feet, under the body's lower edge.
    for s in [-1.0, 1.0] {
        let fc = (CX + s * 9.5, GROUND - 2.6);
        let foot = r.oval(fc, 7.6, 3.6, 24);
        out.push(Shape::Polygon(foot.clone(), GREEN));
        edge(&mut out, &foot, 2.0 * EDGE * ws);
        for k in [-1.0, 0.0, 1.0] {
            let x = fc.0 + s * 1.5 + k * 3.0;
            out.push(Shape::Stroke(
                vec![r.t((x, fc.1 + 1.0)), r.t((x, fc.1 + 3.2))],
                ink(0.9),
                Role::Ink,
            ));
        }
    }
    // Body: the pear, its shade on the right, and the pale belly.
    let pear: Vec<P> = (0..48).map(|i| r.t(r.pear(i as f64 * 7.5, 0.0))).collect();
    edge(&mut out, &pear, 2.0 * EDGE * ws);
    out.push(Shape::Polygon(pear, GREEN_DARK));
    out.push(Shape::Polygon(
        (0..48)
            .map(|i| {
                let q = r.pear(i as f64 * 7.5, 1.2);
                r.t((q.0 - 1.4, q.1 - 0.8))
            })
            .collect(),
        GREEN,
    ));
    let (bx, by) = r.body;
    out.push(Shape::Polygon(
        (0..36)
            .map(|i| {
                let (c, s) = dir(i as f64 * 10.0);
                r.t((
                    bx + 11.5 * c * (1.0 + PEAR * s),
                    by + 3.0 + (r.ry - 5.0) * s,
                ))
            })
            .collect(),
        PALE,
    ));
    head(&r, &mut out, retro, ink(1.0));
    // The scarf's band round the neck: the chin tucks into it.
    let neck = (r.head.0 * 0.6 + CX * 0.4, r.head.1 + HEAD_RY + 0.6);
    let band = r.oval(neck, 14.5, 3.9, 28);
    out.push(Shape::Polygon(band.clone(), SCARF));
    edge(&mut out, &band, 2.0 * EDGE * ws);
    out.push(Shape::Stroke(
        vec![
            r.t((neck.0 - 2.0, neck.1 + 1.6)),
            r.t((neck.0 + 9.0, neck.1 + 0.9)),
        ],
        ink(0.9),
        SCARF_DARK,
    ));
    // The scarf's hanging end on the chest, with the K, and the knot above it.
    let (kx, ky) = (neck.0 - 7.0, neck.1 + 1.6);
    let end: Vec<P> = [
        (kx - 3.2, ky),
        (kx + 3.6, ky),
        (kx + 5.4, ky + 14.0),
        (kx + 1.0, ky + 12.2),
        (kx - 4.6, ky + 14.0),
    ]
    .into_iter()
    .map(|q| r.t(q))
    .collect();
    out.push(Shape::Polygon(end.clone(), SCARF));
    edge(&mut out, &end, 2.0 * EDGE * ws);
    let k = |u: f64, v: f64| r.t((kx + 0.2 + u, ky + 7.4 + v));
    let kw = if retro { 1.5 } else { 1.3 } * ws;
    out.push(Shape::Stroke(
        vec![k(-1.7, -3.0), k(-1.7, 3.0)],
        kw,
        Role::White,
    ));
    out.push(Shape::Stroke(
        vec![k(2.0, -3.0), k(-1.7, 0.3), k(2.2, 3.0)],
        kw,
        Role::White,
    ));
    let knot = r.oval((kx + 0.2, ky - 0.4), 4.0, 2.9, 16);
    out.push(Shape::Polygon(knot.clone(), SCARF));
    edge(&mut out, &knot, 2.0 * EDGE * ws);
    out.push(Shape::Stroke(
        vec![r.t((kx - 1.4, ky - 1.2)), r.t((kx + 1.6, ky + 0.6))],
        ink(0.9),
        SCARF_DARK,
    ));
    parts::paper(&r, &mut out, CX + 19.0, 90.0);
    // Arms: edges first, so that arm and hand join without lines between them.
    for side in 0..2 {
        let (s, e, hand, hd) = r.arm(side);
        let (hc, hs) = dir(hd);
        let paw = (hand.0 + 1.4 * hs, hand.1 + 1.4 * hc);
        for (fill, extra) in [(Role::Ink, 2.0 * EDGE), (GREEN, 0.0)] {
            out.push(Shape::Stroke(
                vec![r.t(s), r.t(e), r.t(hand)],
                (ARM_W + extra) * ws,
                fill,
            ));
            out.push(Shape::Disc(r.t(paw), (3.2 + extra / 2.0) * ws, fill));
        }
        // Two lines split the hand into three fingers.
        for a in [-26.0, 26.0] {
            let (c, si) = dir(hd + a);
            out.push(Shape::Stroke(
                vec![
                    r.t((paw.0 + 1.3 * si, paw.1 + 1.3 * c)),
                    r.t((paw.0 + 3.4 * si, paw.1 + 3.4 * c)),
                ],
                ink(0.9),
                Role::Ink,
            ));
        }
        if side == 1 {
            let c = (paw.0 + 3.0 * hs, paw.1 + 3.0 * hc);
            parts::hand_prop(&r, &mut out, c, hd, HANDLE, retro);
        }
    }
    parts::head_prop(&r, &mut out);
    out
}

/// The tail: from behind the body's lower right out and up to a point, wagged by the pose's
/// curl, with three spikes along its outer edge.
fn tail(r: &Rig, out: &mut Vec<Shape>, ink: f64) {
    let ws = r.ws;
    let wag = r.p.curl / 6.0;
    let root = (CX + 10.0, BOTTOM - 7.0);
    let mid = (CX + 30.0 + wag * 0.4, BOTTOM - 3.0);
    let tip = (CX + 34.0 + wag, BOTTOM - 24.0 - wag.abs() * 0.3);
    let n = 14;
    let curve: Vec<(P, P)> = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let u = 1.0 - t;
            let q = (
                u * u * root.0 + 2.0 * u * t * mid.0 + t * t * tip.0,
                u * u * root.1 + 2.0 * u * t * mid.1 + t * t * tip.1,
            );
            let d = (
                2.0 * u * (mid.0 - root.0) + 2.0 * t * (tip.0 - mid.0),
                2.0 * u * (mid.1 - root.1) + 2.0 * t * (tip.1 - mid.1),
            );
            let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
            (q, (-d.1 / l, d.0 / l))
        })
        .collect();
    let width = |i: usize| 6.0 * (1.0 - i as f64 / n as f64) + 0.6;
    // Spikes on the outer (lower right) edge, behind the tail.
    for i in [5, 8, 11] {
        let (q, nv) = curve[i];
        let along = (nv.1, -nv.0);
        let w = width(i);
        let spike: Vec<P> = [
            (
                q.0 + nv.0 * (w - 0.6) - along.0 * 3.2,
                q.1 + nv.1 * (w - 0.6) - along.1 * 3.2,
            ),
            (q.0 + nv.0 * (w + 6.4), q.1 + nv.1 * (w + 6.4)),
            (
                q.0 + nv.0 * (w - 0.6) + along.0 * 3.2,
                q.1 + nv.1 * (w - 0.6) + along.1 * 3.2,
            ),
        ]
        .into_iter()
        .map(|q| r.t(q))
        .collect();
        out.push(Shape::Polygon(spike.clone(), HORN));
        edge(out, &spike, 2.0 * EDGE * ws * 0.6);
    }
    let outline: Vec<P> = (0..=n)
        .map(|i| {
            let (q, nv) = curve[i];
            (q.0 + nv.0 * width(i), q.1 + nv.1 * width(i))
        })
        .chain((0..=n).rev().map(|i| {
            let (q, nv) = curve[i];
            (q.0 - nv.0 * width(i), q.1 - nv.1 * width(i))
        }))
        .map(|q| r.t(q))
        .collect();
    out.push(Shape::Polygon(outline.clone(), GREEN));
    edge(out, &outline, 2.0 * EDGE * ws);
    out.push(Shape::Stroke(
        (2..n - 2)
            .map(|i| {
                let (q, nv) = curve[i];
                let w = (width(i) - 1.8).max(0.3);
                r.t((q.0 - nv.0 * w, q.1 - nv.1 * w))
            })
            .collect(),
        ink * 1.2,
        GREEN_LIGHT,
    ));
}

/// The head: antlers behind it, the wide skull, the muzzle, eyes, nostrils and mouth.
fn head(r: &Rig, out: &mut Vec<Shape>, retro: bool, ink: f64) {
    let p = &r.p;
    let ws = r.ws;
    // Antlers: a stem leaning outward with two branches pointing outward, like a K.
    for s in [-1.0, 1.0] {
        let q = |u: f64, v: f64| r.h(s * u, v);
        let stem = vec![q(8.5, -12.0), q(10.5, -19.5), q(11.5, -27.0)];
        let upper = vec![q(10.5, -20.0), q(16.5, -25.5)];
        let lower = vec![q(10.0, -18.5), q(17.5, -15.5)];
        for (w, fill) in [(3.4 + 2.0 * EDGE, Role::Ink), (3.4, HORN)] {
            for part in [&stem, &upper, &lower] {
                out.push(Shape::Stroke(part.clone(), w * ws, fill));
            }
        }
        out.push(Shape::Stroke(
            vec![q(9.6, -13.0), q(11.2, -19.0)],
            ink,
            HORN_DARK,
        ));
    }
    let skull = r.head_oval((0.0, 0.0), HEAD_RX, HEAD_RY, 48);
    edge(out, &skull, 2.0 * EDGE * ws);
    out.push(Shape::Polygon(skull, GREEN_DARK));
    out.push(Shape::Polygon(
        r.head_oval((-1.2, -0.8), HEAD_RX - 1.4, HEAD_RY - 1.2, 48),
        GREEN,
    ));
    out.push(Shape::Polygon(
        r.head_oval((-8.5, -11.0), 5.0, 1.8, 14),
        GREEN_LIGHT,
    ));
    // The pale muzzle with two nostrils.
    out.push(Shape::Polygon(r.head_oval((0.0, 8.0), 12.0, 7.0, 32), PALE));
    parts::eyes(&EyeFrame(r), out, retro, GREEN);
    for s in [-1.0, 1.0] {
        out.push(Shape::Stroke(
            vec![r.h(s * 2.6, 3.4), r.h(s * 3.0, 4.6)],
            ink * 1.1,
            Role::Ink,
        ));
    }
    match p.mouth {
        Mouth::Smile if p.upright() => {}
        m => parts::mouth(out, &|u, v| r.h(u, MOUTH_Y + v), m, ws, retro),
    }
}

/// Top-left of the mouth picture on an upright pose (canvas units, whole pixels).
pub fn mouth_at(p: &Pose) -> (i32, i32) {
    let c = Rig::new(p).h(0.0, MOUTH_Y);
    (
        (c.0 - MOUTH[0] as f64 / 2.0).round() as i32,
        (c.1 - MOUTH[1] as f64 / 2.0).round() as i32,
    )
}

/// The mouth pictures in the cell: [`parts::mouth_picture`] on the muzzle's colour.
pub fn mouth_shapes(t: u8, retro: bool) -> Vec<Shape> {
    parts::mouth_picture(t, retro, PALE, ZOOM, MOUTH)
}

/// The tray icon: the head with its antlers, from `origin` at `k` pixels per unit.
pub fn icon_view(_retro: bool) -> (P, f64) {
    let r = Rig::new(&REST);
    let head = r.t(r.head);
    let side = 2.0 * (HEAD_RX + 3.0) * ZOOM;
    (
        (head.0 - side / 2.0, head.1 - side / 2.0 - 6.0),
        32.0 / side,
    )
}
