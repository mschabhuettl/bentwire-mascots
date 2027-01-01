//! Gopher's vector rig: the Go gopher (designed by Renee French, CC BY 4.0), drawn anew
//! from a description: a chubby light blue gopher seen from the front, head and body one
//! bean-shaped silhouette, two very large wide-set white eyes, two small round ears with a
//! tan inside (twitched by the pose's `hands`), a small tan muzzle with a dark brown nose
//! (wiggled by the pose's curl), two buck teeth over the mouth, short arms with tan paws and
//! two small tan feet. The pose's tuck sinks the gopher into its burrow
//! and the pose's `shutter` opens the burrow's hole in the ground. Every measure is in
//! canvas units of the 128 x 128 canvas, y down, before [`ZOOM`].

use bentwire_convert::own::parts::{self, Body, EDGE};
use bentwire_convert::own::pose::{Brows, Mouth, Pose, REST, dir};
use bentwire_convert::own::raster::{P, Role, Shape};

const CX: f64 = 64.0;
const GROUND: f64 = 118.0;
/// Body: bottom, half width and half height (times the pose's coil).
const BOTTOM: f64 = 117.0;
const BODY_RX: f64 = 21.0;
const BODY_RY: f64 = 21.0;
/// Head half width and half height; its centre this far above the body's top.
const HEAD_RX: f64 = 19.5;
const HEAD_RY: f64 = 17.0;
const HEAD_UP: f64 = 4.0;
/// The eyes are parts::eyes, this much larger and higher (head-local).
const EYE_K: f64 = 1.4;
const EYE_UP: f64 = 0.0;
/// Arm widths and lengths.
const UPPER_W: f64 = 5.6;
const FORE_W: f64 = 5.0;
const UPPER: f64 = 8.0;
const FORE: f64 = 7.5;
/// Width of the magnifier's handle.
const HANDLE: f64 = 2.4;
/// The lip's centre below the head centre (head-local); the mouth hangs from it.
const LIP_Y: f64 = 8.6;
/// Mouth picture cell (mouth sheet) and the lip centre in it.
pub const MOUTH: [u32; 2] = [16, 12];
const MOUTH_C: P = (8.0, 4.0);
/// The whole figure is drawn this much larger than the measures above.
const ZOOM: f64 = 1.3;
/// How far the gopher sinks at tuck 1, and the burrow's hole (half width, half height).
const DEPTH: f64 = 96.0;
const HOLE: (f64, f64) = (27.0, 6.5);
const HOLE_Y: f64 = 116.0;

const FUR_DARK: Role = Role::Rgb([0x4c, 0xa8, 0xc6]);
const FUR: Role = Role::Rgb([0x7f, 0xd5, 0xea]);
const FUR_LIGHT: Role = Role::Rgb([0xc6, 0xf0, 0xf8]);
/// Muzzle, ears inside, paws and feet.
const CREAM: Role = Role::Rgb([0xe9, 0xd2, 0xaa]);
/// The nose.
const NOSE: Role = Role::Rgb([0x4a, 0x30, 0x22]);
const SOIL: Role = Role::Rgb([0x8c, 0x6a, 0x4c]);
const SOIL_DARK: Role = Role::Rgb([0x5c, 0x42, 0x2e]);
const HOLLOW: Role = Role::Rgb([0x26, 0x18, 0x10]);

/// Gopher's colours; the retro palette is this list in order, after the transparent index 0.
pub const ROLES: [Role; 15] = [
    Role::Ink,
    FUR_DARK,
    FUR,
    FUR_LIGHT,
    CREAM,
    NOSE,
    Role::White,
    Role::MouthDark,
    Role::Tongue,
    SOIL,
    SOIL_DARK,
    HOLLOW,
    Role::Yellow,
    Role::Blue,
    Role::Grey,
];

/// Placement of a pose: figure transform and the head frame.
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
            GROUND + x * s + y * c + self.p.dy + DEPTH * self.p.tuck,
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

/// The head frame scaled for the big eyes: parts::eyes draws in it.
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
        let sh = (CX + s * (BODY_RX - 7.0), self.body.1 - self.ry * 0.62);
        let (ca, sa) = dir(a);
        let e = (sh.0 + s * UPPER * sa, sh.1 + UPPER * ca);
        let (cb, sb) = dir(a + b);
        let hand = (e.0 + s * FORE * sb, e.1 + FORE * cb);
        (sh, e, hand, if side == 0 { -(a + b) } else { a + b })
    }
}

/// A closed ink outline around canvas points.
fn edge(out: &mut Vec<Shape>, pts: &[P], w: f64) {
    let mut closed = pts.to_vec();
    closed.push(pts[0]);
    out.push(Shape::Stroke(closed, w, Role::Ink));
}

/// The shapes of `p`, back to front. `retro` adapts line widths to hard pixels and leaves out
/// the translucent shadow.
pub fn shapes(p: &Pose, retro: bool) -> Vec<Shape> {
    let r = Rig::new(p);
    let mut out = Vec::new();
    // The burrow stays on the ground: it follows dx, not the sinking.
    let hole = p.shutter > 0.0;
    let ground = |q: P| {
        (
            CX + (q.0 - CX) * ZOOM + p.dx,
            GROUND + (q.1 - GROUND) * ZOOM,
        )
    };
    let (hx, hy) = (HOLE.0 * p.shutter, HOLE.1 * p.shutter);
    let ring = |rx: f64, ry: f64, a0: f64, a1: f64| -> Vec<P> {
        (0..=24)
            .map(|i| {
                let (co, si) = dir(a0 + (a1 - a0) * i as f64 / 24.0);
                ground((CX + rx * co, HOLE_Y + ry * si))
            })
            .collect()
    };
    if hole {
        // The mound around the hole, and the dark inside.
        let mound = ring(hx + 9.0 * p.shutter, hy + 4.5 * p.shutter, 0.0, 360.0);
        out.push(Shape::Polygon(mound.clone(), SOIL));
        edge(&mut out, &mound, 2.0 * EDGE * ZOOM);
        out.push(Shape::Polygon(ring(hx, hy, 0.0, 360.0), HOLLOW));
    } else if !retro {
        out.push(Shape::Shadow(
            r.t((CX, GROUND - 1.0)),
            25.0 * ZOOM * p.sx,
            3.0 * ZOOM * p.sx,
            0.22,
        ));
    }
    let mut fig = Vec::new();
    gopher(&r, &mut fig, retro);
    if hole {
        // Only what is above the hole's front edge shows (its middle line beside the hole);
        // the front rim covers the rest, so arms and body end along the curved rim.
        let (x0, cut) = ground((CX, HOLE_Y));
        let (ex, ey) = (hx * ZOOM, hy * ZOOM);
        let edge_y = move |x: f64| {
            let u = (x - x0) / ex.max(1e-6);
            cut + ey * (1.0 - u * u).max(0.0).sqrt()
        };
        out.extend(fig.into_iter().flat_map(|s| clip(s, &edge_y)));
        let mut front = ring(hx, hy, 0.0, 180.0);
        front.extend(ring(hx + 9.0 * p.shutter, hy + 4.5 * p.shutter, 180.0, 0.0));
        out.push(Shape::Polygon(front, SOIL));
        out.push(Shape::Stroke(
            ring(hx, hy, 0.0, 180.0),
            if retro { 1.2 } else { 1.4 } * ZOOM,
            SOIL_DARK,
        ));
        out.push(Shape::Stroke(
            ring(hx + 9.0 * p.shutter, hy + 4.5 * p.shutter, 0.0, 180.0),
            2.0 * EDGE * ZOOM,
            Role::Ink,
        ));
        // A few crumbs on the mound.
        for (x, y) in [(-0.62, 0.7), (0.15, 1.05), (0.7, 0.55)] {
            out.push(Shape::Disc(
                ground((CX + x * (hx + 4.0), HOLE_Y + hy + 1.6 * y * p.shutter)),
                0.9 * ZOOM * p.shutter.max(0.5),
                SOIL_DARK,
            ));
        }
    } else {
        out.extend(fig);
    }
    out
}

/// The gopher itself, back to front.
fn gopher(r: &Rig, out: &mut Vec<Shape>, retro: bool) {
    let p = &r.p;
    let ws = r.ws;
    let ink = |w: f64| if retro { w.max(1.2) } else { w } * ws;
    let e2 = 2.0 * EDGE * ws;
    // Ears, behind the head: round, a pink inside; the hands field twitches them.
    for side in [-1.0, 1.0] {
        let tw = p.hands * if side < 0.0 { 1.0 } else { -0.6 };
        let (tc, ts) = dir(tw);
        let base = (side * 13.5, -12.5);
        let off = (side * 1.2, -2.6);
        let c = (
            base.0 + off.0 * tc - off.1 * ts,
            base.1 + off.0 * ts + off.1 * tc,
        );
        out.push(Shape::Disc(r.h(c.0, c.1), (4.6 + EDGE) * ws, Role::Ink));
        out.push(Shape::Disc(r.h(c.0, c.1), 4.6 * ws, FUR));
        out.push(Shape::Disc(
            r.h(c.0 - side * 0.3, c.1 + 0.4),
            2.5 * ws,
            CREAM,
        ));
    }
    // Silhouette: body and head one bean, edges first so they merge.
    let (bx, by) = r.body;
    let body = r.oval(r.body, BODY_RX, r.ry, 48);
    let head = r.head_oval((0.0, 0.0), HEAD_RX, HEAD_RY, 48);
    for pts in [&body, &head] {
        edge(out, pts, e2);
    }
    out.push(Shape::Polygon(body.clone(), FUR_DARK));
    out.push(Shape::Polygon(
        r.oval((bx - 2.0, by - 2.5), BODY_RX - 3.0, r.ry - 2.5, 40),
        FUR,
    ));
    // Feet: flat ovals in front of the body's bottom, with toes.
    for s in [-1.0, 1.0] {
        let fc = (CX + s * 10.0, GROUND - 2.4);
        let foot = r.oval(fc, 7.2, 3.3, 24);
        edge(out, &foot, e2);
        out.push(Shape::Polygon(foot, CREAM));
        for k in [-1.0, 0.0, 1.0] {
            let x = fc.0 + s * 3.0 + k * 2.2;
            out.push(Shape::Stroke(
                vec![r.t((x, fc.1 + 0.4)), r.t((x, fc.1 + 2.6))],
                ink(0.7),
                Role::Ink,
            ));
        }
    }
    // Head: shade, the lit part up and left, a highlight.
    out.push(Shape::Polygon(head, FUR_DARK));
    out.push(Shape::Polygon(
        r.head_oval((-1.2, -1.6), HEAD_RX - 2.4, HEAD_RY - 2.4, 40),
        FUR,
    ));
    // Where head and body meet, the lit part carries on: no neck.
    out.push(Shape::Polygon(
        r.oval((bx - 2.0, by - r.ry * 0.7), BODY_RX - 4.0, r.ry * 0.6, 32),
        FUR,
    ));
    out.push(Shape::Polygon(
        r.head_oval((-9.0, -12.0), 4.0, 1.8, 14),
        FUR_LIGHT,
    ));
    // The big eyes, then the muzzle over their inner lower edge, and the nose; the curl
    // wiggles the nose.
    // No eyebrows are described for the gopher: the brow of parts::eyes (the last shape of each eye)
    // is drawn only when the pose moves it.
    let mut eyes = Vec::new();
    parts::eyes(&EyeFrame(r), &mut eyes, retro, FUR);
    if p.brows == Brows::Neutral {
        eyes.remove(eyes.len() - 1);
        eyes.remove(eyes.len() / 2);
    }
    out.append(&mut eyes);
    let wig = p.curl / 28.0;
    let muzzle = r.head_oval((0.0, 7.6), 7.4, 5.6, 32);
    edge(out, &muzzle, ink(1.0));
    out.push(Shape::Polygon(muzzle, CREAM));
    let nose = (0.5 * wig, 3.4 - 0.7 * wig.abs());
    out.push(Shape::Stroke(
        vec![r.h(0.0, nose.1 + 1.0), r.h(0.0, LIP_Y)],
        ink(0.9),
        Role::Ink,
    ));
    let nw = 3.0 + 0.4 * wig.abs();
    let nose_pts = r.head_oval(nose, nw, 2.0, 20);
    edge(out, &nose_pts, ink(1.1));
    out.push(Shape::Polygon(nose_pts, NOSE));
    out.push(Shape::Disc(
        r.h(nose.0 - 1.0, nose.1 - 0.7),
        0.7 * ws,
        Role::White,
    ));
    match p.mouth {
        Mouth::Smile if p.upright() => {}
        m => {
            let (u0, v0) = (0.0, LIP_Y);
            mouth(out, &|u, v| r.h(u0 + u, v0 + v), ws, retro, expression(m));
        }
    }
    parts::paper(r, out, CX + 19.0, 90.0);
    // Arms: edges first, so that arm and paw join without lines between them.
    for side in 0..2 {
        let (s, e, hand, hd) = r.arm(side);
        let (hc, hs) = dir(hd);
        let paw = (hand.0 + 1.6 * hs, hand.1 + 1.6 * hc);
        for (fill, paw_fill, extra) in [(Role::Ink, Role::Ink, 2.0 * EDGE), (FUR, CREAM, 0.0)] {
            out.push(Shape::Stroke(
                vec![r.t(s), r.t(e)],
                (UPPER_W + extra) * ws,
                fill,
            ));
            out.push(Shape::Stroke(
                vec![r.t(e), r.t(hand)],
                (FORE_W + extra) * ws,
                fill,
            ));
            out.push(Shape::Disc(r.t(paw), (3.3 + extra / 2.0) * ws, paw_fill));
        }
        // Little claws at the paw's tip; in retro they would merge with the outline, so
        // there two toe lines split the paw instead.
        let (claws, from, to): (&[f64], f64, f64) = if retro {
            (&[-24.0, 24.0], 1.4, 3.6)
        } else {
            (&[-35.0, 0.0, 35.0], 2.6, 4.2)
        };
        for &a in claws {
            let (c, si) = dir(hd + a);
            out.push(Shape::Stroke(
                vec![
                    r.t((paw.0 + from * si, paw.1 + from * c)),
                    r.t((paw.0 + to * si, paw.1 + to * c)),
                ],
                ink(0.9),
                Role::Ink,
            ));
        }
        if side == 1 {
            let c = (paw.0 + 3.0 * hs, paw.1 + 3.0 * hc);
            parts::hand_prop(r, out, c, hd, HANDLE, retro);
        }
    }
    parts::head_prop(r, out);
}

/// How the mouth under the teeth is opened and shaped.
#[derive(Clone, Copy)]
struct Jaw {
    /// The opening's half width and half height (0: closed).
    rx: f64,
    ry: f64,
    /// The lip's curve: positive smiles, negative frowns.
    smile: f64,
    wavy: bool,
    tongue: bool,
}

const CLOSED: Jaw = Jaw {
    rx: 0.0,
    ry: 0.0,
    smile: 1.0,
    wavy: false,
    tongue: false,
};

fn expression(m: Mouth) -> Jaw {
    match m {
        Mouth::Smile => CLOSED,
        Mouth::Grin => Jaw {
            rx: 4.6,
            ry: 3.0,
            smile: 1.4,
            tongue: true,
            ..CLOSED
        },
        Mouth::Frown => Jaw {
            smile: -1.0,
            ..CLOSED
        },
        Mouth::O => Jaw {
            rx: 3.0,
            ry: 3.6,
            smile: 0.2,
            ..CLOSED
        },
        Mouth::Flat => Jaw {
            smile: 0.0,
            ..CLOSED
        },
        Mouth::Wavy => Jaw {
            smile: 0.0,
            wavy: true,
            ..CLOSED
        },
        Mouth::Yawn => Jaw {
            rx: 3.8,
            ry: 4.2,
            smile: 0.3,
            tongue: true,
            ..CLOSED
        },
    }
}

/// The mouth around the lip's centre (0, 0), mapped by `m`: the opening below, the two
/// buck teeth hanging from the lip, the lip line on top; widths times `ws`.
fn mouth(out: &mut Vec<Shape>, m: &dyn Fn(f64, f64) -> P, ws: f64, retro: bool, j: Jaw) {
    let ink = if retro { 1.2 } else { 0.9 } * ws;
    if j.rx > 0.0 {
        let c = (0.0, 0.9 * j.ry - 0.4);
        let ring = |rx: f64, ry: f64| -> Vec<P> {
            (0..24)
                .map(|i| {
                    let (co, si) = dir(15.0 * i as f64);
                    m(c.0 + rx * co, c.1 + ry * si)
                })
                .collect()
        };
        let open = ring(j.rx, j.ry);
        edge(out, &open, ink);
        out.push(Shape::Polygon(open, Role::MouthDark));
        if j.tongue {
            out.push(Shape::Polygon(
                (0..16)
                    .map(|i| {
                        let (co, si) = dir(22.5 * i as f64);
                        m(c.0 + 0.6 * j.rx * co, c.1 + 0.55 * j.ry + 0.35 * j.ry * si)
                    })
                    .collect(),
                Role::Tongue,
            ));
        }
    }
    // Buck teeth: two white blocks with rounded ends.
    for s in [-1.0, 1.0] {
        let tooth = vec![
            m(s * 0.15, 0.0),
            m(s * 2.4, 0.0),
            m(s * 2.3, 3.2),
            m(s * 1.8, 3.8),
            m(s * 0.6, 3.8),
            m(s * 0.15, 3.3),
        ];
        edge(out, &tooth, ink * 0.9);
        out.push(Shape::Polygon(tooth, Role::White));
    }
    // The lip: two small curves meeting under the nose.
    for s in [-1.0, 1.0] {
        let lip: Vec<P> = (0..=8)
            .map(|i| {
                let t = i as f64 / 8.0;
                let wave = if j.wavy { 0.6 * dir(t * 540.0).1 } else { 0.0 };
                let sag = j.smile * (1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0)) * 0.9;
                (s * 4.6 * t, sag + wave - 0.2 * t)
            })
            .map(|(u, v)| m(u, v))
            .collect();
        out.push(Shape::Stroke(lip, ink, Role::Ink));
    }
}

/// `s` with only what lies above the curve `y = edge(x)` (canvas): polygons cut along the
/// curve, strokes cut into pieces, discs and ellipses as polygons. The hole's front rim
/// covers the stroke caps.
fn clip(s: Shape, edge: &dyn Fn(f64) -> f64) -> Vec<Shape> {
    let inside = |q: P| q.1 <= edge(q.0);
    // Where the segment a-b crosses the curve (a and b on different sides).
    let cross = |a: P, b: P| -> P {
        let (mut lo, mut hi) = (0.0, 1.0);
        let at = |t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        for _ in 0..24 {
            let m = (lo + hi) / 2.0;
            if inside(at(m)) == inside(a) {
                lo = m;
            } else {
                hi = m;
            }
        }
        at((lo + hi) / 2.0)
    };
    // Edges no longer than a pixel, so that none crosses the curve unseen.
    let dense = |pts: &[P], closed: bool| -> Vec<P> {
        let mut out = Vec::new();
        let n = if closed { pts.len() } else { pts.len() - 1 };
        for i in 0..n {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            let k = ((b.0 - a.0).hypot(b.1 - a.1)).ceil().max(1.0) as usize;
            out.extend((0..k).map(|j| {
                let t = j as f64 / k as f64;
                (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
            }));
        }
        if !closed {
            out.push(pts[pts.len() - 1]);
        }
        out
    };
    let poly = |pts: &[P]| -> Vec<P> {
        let pts = dense(pts, true);
        // Start at a point inside, so that every entry follows an exit.
        let Some(first) = pts.iter().position(|&q| inside(q)) else {
            return vec![];
        };
        let n = pts.len();
        let mut out = Vec::new();
        let mut exit: Option<P> = None;
        for i in 0..n {
            let (a, b) = (pts[(first + i) % n], pts[(first + i + 1) % n]);
            if inside(a) {
                out.push(a);
            }
            if inside(a) != inside(b) {
                let c = cross(a, b);
                if let Some(e) = exit.take() {
                    // Back in: follow the curve from the exit to here.
                    let k = (c.0 - e.0).abs().ceil() as usize;
                    out.extend((1..k).map(|j| {
                        let x = e.0 + (c.0 - e.0) * j as f64 / k as f64;
                        (x, edge(x))
                    }));
                } else {
                    exit = Some(c);
                }
                out.push(c);
            }
        }
        out
    };
    // Whether the box around an ellipse lies wholly above the curve.
    let inside_box = |c: P, rx: f64, ry: f64| {
        [-1.0, 0.0, 1.0]
            .iter()
            .all(|&k| inside((c.0 + k * rx, c.1 + ry)))
    };
    let ell = |c: P, rx: f64, ry: f64| -> Vec<P> {
        (0..32)
            .map(|i| {
                let (co, si) = dir(11.25 * i as f64);
                (c.0 + rx * co, c.1 + ry * si)
            })
            .collect()
    };
    match s {
        Shape::Polygon(pts, role) => {
            let c = poly(&pts);
            if c.len() < 3 {
                vec![]
            } else {
                vec![Shape::Polygon(c, role)]
            }
        }
        Shape::Disc(c, rad, role) if !inside_box(c, rad, rad) => {
            clip(Shape::Polygon(ell(c, rad, rad), role), edge)
        }
        Shape::Ellipse(c, rx, ry, role) if !inside_box(c, rx, ry) => {
            clip(Shape::Polygon(ell(c, rx, ry), role), edge)
        }
        Shape::Stroke(pts, w, role) => {
            let pts = dense(&pts, false);
            let mut pieces: Vec<Vec<P>> = vec![vec![]];
            for i in 0..pts.len() {
                let a = pts[i];
                if inside(a) {
                    pieces.last_mut().unwrap().push(a);
                }
                if let Some(&b) = pts.get(i + 1)
                    && inside(a) != inside(b)
                {
                    pieces.last_mut().unwrap().push(cross(a, b));
                    if inside(a) {
                        pieces.push(vec![]);
                    }
                }
            }
            pieces
                .into_iter()
                .filter(|v| v.len() > 1)
                .map(|v| Shape::Stroke(v, w, role))
                .collect()
        }
        Shape::Shadow(..) => vec![],
        s => vec![s],
    }
}

/// Top-left of the mouth picture on an upright pose (canvas units, whole pixels).
pub fn mouth_at(p: &Pose) -> (i32, i32) {
    let c = Rig::new(p).h(0.0, LIP_Y);
    (
        (c.0 - MOUTH_C.0).round() as i32,
        (c.1 - MOUTH_C.1).round() as i32,
    )
}

/// The mouth pictures in the cell: Agent mouth types 0..6 (acs-format 5.4: closed, f/n,
/// t/d/s, e, a, sh, o/w), then 7 = the closed mouth. Each sits on a cream patch of the
/// muzzle that covers the closed mouth below it.
pub fn mouth_shapes(t: u8, retro: bool) -> Vec<Shape> {
    let mut out = vec![Shape::Ellipse((0.0, 1.4), 6.2, 3.8, CREAM)];
    // The line from the nose down to the lip, under the patch.
    out.push(Shape::Stroke(
        vec![(0.0, -3.0), (0.0, 0.0)],
        if retro { 1.2 } else { 0.9 },
        Role::Ink,
    ));
    let (rx, ry, smile) = [
        (0.0, 0.0, 0.4),
        (2.8, 1.2, 0.6),
        (3.4, 1.8, 0.8),
        (3.8, 2.3, 1.0),
        (4.0, 2.7, 1.0),
        (2.9, 2.1, 0.4),
        (2.2, 2.5, 0.2),
        (0.0, 0.0, 1.0),
    ][t as usize];
    let j = Jaw {
        rx,
        ry,
        smile,
        tongue: matches!(t, 3 | 4),
        ..CLOSED
    };
    mouth(&mut out, &|u, v| (u, v), 1.0, retro, j);
    out.iter()
        .map(|s| s.scaled((0.0, 0.0), ZOOM, MOUTH_C))
        .collect()
}

/// The tray icon: the head, from `origin` at `k` pixels per unit.
pub fn icon_view(_retro: bool) -> (P, f64) {
    let r = Rig::new(&REST);
    let head = r.t(r.head);
    let side = 2.0 * (HEAD_RX + 5.0) * ZOOM;
    (
        (head.0 - side / 2.0, head.1 - side / 2.0 - 1.5),
        32.0 / side,
    )
}
