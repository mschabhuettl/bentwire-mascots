//! Wilber's vector rig: a figure of our own for the creature GIMP calls its mascot (first
//! drawn by Tuomas Kuosmanen in 1997; current version by Aryeom Han, CC BY-SA 4.0). GIMP
//! describes no whole figure in words. Taken from its text on the current version: the
//! grey-brown face, eyes with a white, a black iris and a light reflection, a black nose
//! with a light reflection, a brush with a wooden handle, a metal ferrule and bristles that
//! carry paint of any colour, and "its smile and friendliness". Invented here: everything
//! else, that is the upright pear-shaped body with a lighter belly, the two ears (moved
//! by the pose's curl), the lighter muzzle, arms, feet, and the place of the brush, tucked
//! behind the ear on the screen left. Every measure is in canvas units of the 128 x 128
//! canvas, y down, before [`ZOOM`].
//!
//! This file is licensed CC BY-SA 4.0 like the drawing it describes (LICENSES/wilber.txt).

use bentwire_convert::own::parts::{self, Body, EDGE};
use bentwire_convert::own::pose::{Brows, Mouth, Pose, REST, dir};
use bentwire_convert::own::raster::{P, Role, Shape};

const CX: f64 = 64.0;
const GROUND: f64 = 118.0;
/// Bottom of the body, its half width and half height (times the pose's coil), and how much
/// wider it is below than above.
const BOTTOM: f64 = 116.5;
const BODY_RX: f64 = 17.5;
const BODY_RY: f64 = 16.5;
const PEAR: f64 = 0.16;
/// Head half width and half height; its centre this far above the body's top.
const HEAD_RX: f64 = 21.0;
const HEAD_RY: f64 = 16.0;
const HEAD_UP: f64 = 8.0;
/// The eyes are parts::eyes, this much larger and higher (head-local).
const EYE_K: f64 = 1.3;
const EYE_UP: f64 = 3.0;
/// Arm widths and lengths.
const ARM_W: f64 = 5.2;
const UPPER: f64 = 8.0;
const FORE: f64 = 7.5;
/// Width of the magnifier's handle.
const HANDLE: f64 = 2.4;
/// Mouth centre below the head centre (head-local).
const MOUTH_Y: f64 = 10.4;
/// Mouth picture cell (mouth sheet).
pub const MOUTH: [u32; 2] = [16, 12];
/// The whole figure is drawn this much larger than the measures above.
const ZOOM: f64 = 1.2;

const FUR_DARK: Role = Role::Rgb([0x66, 0x5c, 0x52]);
/// The face colour GIMP names for the current version.
const FUR: Role = Role::Rgb([0x8c, 0x80, 0x73]);
const FUR_LIGHT: Role = Role::Rgb([0xb0, 0xa4, 0x96]);
/// Belly, muzzle and the inside of the ears.
const PALE: Role = Role::Rgb([0xdc, 0xd2, 0xc4]);
const WOOD: Role = Role::Rgb([0xd8, 0x9a, 0x4a]);
const FERRULE: Role = Role::Rgb([0xbb, 0xbb, 0xbb]);
/// The paint on the bristles.
const PAINT: Role = Role::Rgb([0xe8, 0x5a, 0x2c]);

/// Wilber's colours; the retro palette is this list in order, after the transparent index 0.
pub const ROLES: [Role; 14] = [
    Role::Ink,
    FUR_DARK,
    FUR,
    FUR_LIGHT,
    PALE,
    WOOD,
    FERRULE,
    PAINT,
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
        (r.t(r.body).0, GROUND - 1.0),
        24.0 * ZOOM * p.sx,
        3.2 * ZOOM * p.sx,
        0.22,
    ));
    // Feet, under the body's lower edge.
    for s in [-1.0, 1.0] {
        let fc = (CX + s * 9.5, GROUND - 2.6);
        let foot = r.oval(fc, 7.6, 3.6, 24);
        out.push(Shape::Polygon(foot.clone(), FUR));
        edge(&mut out, &foot, 2.0 * EDGE * ws);
        for k in [-1.0, 1.0] {
            let x = fc.0 + s * 1.5 + k * 2.2;
            out.push(Shape::Stroke(
                vec![r.t((x, fc.1 + 1.0)), r.t((x, fc.1 + 3.2))],
                ink(0.9),
                Role::Ink,
            ));
        }
    }
    // Body: the pear, its shade on the right, and the lighter belly.
    let pear: Vec<P> = (0..48).map(|i| r.t(r.pear(i as f64 * 7.5, 0.0))).collect();
    edge(&mut out, &pear, 2.0 * EDGE * ws);
    out.push(Shape::Polygon(pear, FUR_DARK));
    out.push(Shape::Polygon(
        (0..48)
            .map(|i| {
                let q = r.pear(i as f64 * 7.5, 1.2);
                r.t((q.0 - 1.4, q.1 - 0.8))
            })
            .collect(),
        FUR,
    ));
    let (bx, by) = r.body;
    out.push(Shape::Polygon(
        (0..36)
            .map(|i| {
                let (c, s) = dir(i as f64 * 10.0);
                r.t((
                    bx + 10.5 * c * (1.0 + PEAR * s),
                    by + 3.0 + (r.ry - 5.0) * s,
                ))
            })
            .collect(),
        PALE,
    ));
    head(&r, &mut out, retro, ink(1.0));
    parts::paper(&r, &mut out, CX + 19.0, 90.0);
    // Arms: edges first, so that arm and hand join without lines between them.
    for side in 0..2 {
        let (s, e, hand, hd) = r.arm(side);
        let (hc, hs) = dir(hd);
        let paw = (hand.0 + 1.4 * hs, hand.1 + 1.4 * hc);
        for (fill, extra) in [(Role::Ink, 2.0 * EDGE), (FUR, 0.0)] {
            out.push(Shape::Stroke(
                vec![r.t(s), r.t(e), r.t(hand)],
                (ARM_W + extra) * ws,
                fill,
            ));
            out.push(Shape::Disc(r.t(paw), (3.2 + extra / 2.0) * ws, fill));
        }
        // Two lines split the paw into three fingers.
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

/// The brush behind the ear on the screen left: handle, ferrule and bristles with paint,
/// pointing up and outward.
fn brush(r: &Rig, out: &mut Vec<Shape>, ink: f64) {
    let ws = r.ws;
    let (dx, dy) = (-0.8, -0.6);
    let at = |t: f64, w: f64| r.h(-13.0 + dx * t - dy * w, -8.0 + dy * t + dx * w);
    for (w, fill) in [(2.8 + 2.0 * EDGE, Role::Ink), (2.8, WOOD)] {
        out.push(Shape::Stroke(
            vec![at(0.0, 0.0), at(19.0, 0.0)],
            w * ws,
            fill,
        ));
    }
    let ferrule = vec![at(19.0, -2.0), at(22.5, -2.2), at(22.5, 2.2), at(19.0, 2.0)];
    out.push(Shape::Polygon(ferrule.clone(), FERRULE));
    edge(out, &ferrule, 2.0 * EDGE * ws);
    let bristles = vec![
        at(22.5, -2.2),
        at(25.5, -3.0),
        at(28.5, -1.8),
        at(31.5, 0.0),
        at(28.5, 1.8),
        at(25.5, 3.0),
        at(22.5, 2.2),
    ];
    out.push(Shape::Polygon(bristles.clone(), PAINT));
    edge(out, &bristles, 2.0 * EDGE * ws);
    out.push(Shape::Stroke(
        vec![at(24.5, -1.0), at(27.5, -0.8)],
        ink,
        Role::White,
    ));
}

/// The head: the brush and the ears behind it, the wide skull, the muzzle with the nose,
/// eyes and mouth.
fn head(r: &Rig, out: &mut Vec<Shape>, retro: bool, ink: f64) {
    let p = &r.p;
    let ws = r.ws;
    brush(r, out, ink);
    // Ears: upright leaves; the pose's curl moves both tips outward (positive) or inward
    // and lowers them.
    let wig = p.curl / 8.0;
    for s in [-1.0, 1.0] {
        let q = |u: f64, v: f64| r.h(s * u, v);
        let tip = (20.0 + wig, -25.0 + wig.abs() * 1.2);
        let ear = vec![
            q(8.0, -12.0),
            q(11.0, -19.0),
            q(tip.0, tip.1),
            q(21.5, -15.0),
            q(19.0, -6.0),
        ];
        out.push(Shape::Polygon(ear.clone(), FUR));
        edge(out, &ear, 2.0 * EDGE * ws);
        out.push(Shape::Polygon(
            vec![
                q(12.5, -13.0),
                q(14.0, -18.0),
                q(tip.0 - 1.2, tip.1 + 4.0),
                q(18.6, -14.5),
                q(17.0, -9.0),
            ],
            PALE,
        ));
    }
    let skull = r.head_oval((0.0, 0.0), HEAD_RX, HEAD_RY, 48);
    edge(out, &skull, 2.0 * EDGE * ws);
    out.push(Shape::Polygon(skull, FUR_DARK));
    out.push(Shape::Polygon(
        r.head_oval((-1.2, -0.8), HEAD_RX - 1.4, HEAD_RY - 1.2, 48),
        FUR,
    ));
    out.push(Shape::Polygon(
        r.head_oval((-9.0, -12.0), 4.6, 1.5, 14),
        FUR_LIGHT,
    ));
    // The lighter muzzle.
    out.push(Shape::Polygon(r.head_oval((0.0, 8.4), 12.5, 7.2, 32), PALE));
    // No eyebrows are described for Wilber: the brow of parts::eyes (the last shape of each
    // eye) is drawn only when the pose moves it.
    let mut eyes = Vec::new();
    parts::eyes(&EyeFrame(r), &mut eyes, retro, FUR);
    if p.brows == Brows::Neutral {
        eyes.remove(eyes.len() - 1);
        eyes.remove(eyes.len() / 2);
    }
    out.append(&mut eyes);
    // The black nose with its light reflection.
    out.push(Shape::Polygon(
        r.head_oval((0.0, 1.8), 4.6, 3.0, 24),
        Role::Ink,
    ));
    out.push(Shape::Disc(r.h(-1.5, 0.8), 0.9 * ws, Role::White));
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

/// The tray icon: the head with its ears and without the brush, which lies outside this
/// view, from `origin` at `k` pixels per unit.
pub fn icon_view(_retro: bool) -> (P, f64) {
    let r = Rig::new(&REST);
    let head = r.t(r.head);
    let side = 2.0 * (HEAD_RX + 0.8) * ZOOM;
    (
        (head.0 - side / 2.0, head.1 - side / 2.0 - 5.0),
        32.0 / side,
    )
}
