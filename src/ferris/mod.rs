//! Ferris, a small friendly crab of the mascots pack: described once as a vector rig ([`rig`])
//! and rendered by the shared code of [`bentwire_convert::own`] as `ferris` (modern) and
//! `ferris-retro` (16-colour indexed sheets: 15 colours and transparent). Its own touches on
//! the shared animation table: its claws snap as they wave and on Alert and GetAttention, it
//! scuttles sideways when it moves and as an idle, hops for joy, and sleeps with its eyes
//! pulled down and its claws on the ground.

pub mod rig;

use bentwire_character::{Info, Pcm};

use bentwire_convert::own::pose::{Brows, Eyes, Mouth, Pose, Prop, REST};
use bentwire_convert::own::{self, Anim, Design, Seq, Style, pose, rest};

pub const FERRIS: Design = Design {
    id: "ferris",
    name: "Ferris",
    shapes: rig::shapes,
    mouth_at: rig::mouth_at,
    mouth_shapes: rig::mouth_shapes,
    mouth: rig::MOUTH,
    icon_view: rig::icon_view,
    roles: &rig::ROLES,
    info,
    sounds,
    adapt,
    provenance: &crate::licences::FERRIS,
};

fn info(style: Style) -> Vec<Info> {
    let intro = [
        "Hi, I'm Ferris, a crab who loves safe, fast code!~~Snip snap! No data races while I'm watching.~~Mind if I borrow your attention? You'll get it back, promise.",
        "Hallo, ich bin Ferris, ein Krebs, der sicheren, schnellen Code liebt!~~Schnipp schnapp! Keine Data Races, solange ich aufpasse.~~Darf ich mir kurz deine Aufmerksamkeit ausleihen? Du bekommst sie garantiert zurück.",
    ];
    match style {
        Style::Modern => own::info(
            [
                "Ferris",
                "A small, friendly crab: it snaps its claws, scuttles sideways and hops for joy. Drawn by code, not endorsed by the Rust project.",
                intro[0],
            ],
            [
                "Ferris",
                "Ein kleiner, freundlicher Krebs: Er schnappt mit den Scheren, krabbelt seitwärts und hüpft vor Freude. Per Code gezeichnet, nicht vom Rust-Projekt unterstützt.",
                intro[1],
            ],
        ),
        Style::Retro => own::info(
            [
                "Ferris (retro)",
                "Ferris as in 1997: 16 colours, hard edges. Drawn by code, not endorsed by the Rust project.",
                intro[0],
            ],
            [
                "Ferris (retro)",
                "Ferris wie 1997: 16 Farben, harte Kanten. Per Code gezeichnet, nicht vom Rust-Projekt unterstützt.",
                intro[1],
            ],
        ),
    }
}

/// Claws up, the forearm bent `b` degrees: below 40 closed, open by 80 (the rig opens a claw
/// as its forearm bends up).
fn claws(b: f64) -> [(f64, f64); 2] {
    [(100.0, b), (100.0, b)]
}

/// A sideways step: legs at phase `ph` (degrees), the body `x` to the side, rocking.
fn scuttle(ph: f64, x: f64, look: f64) -> Pose {
    pose(|p| {
        p.hands = ph;
        p.droop = 1.0;
        p.dx = x;
        p.rock = 2.5 * dir_sin(ph);
        p.dy = -1.2 * dir_sin(ph).abs();
        p.look = (look, 0.0);
        p.lean = 1.5 * look;
        p.arms = claws(45.0);
    })
}

/// sin of a multiple of 90 degrees.
fn dir_sin(deg: f64) -> f64 {
    [0.0, 1.0, 0.0, -1.0][((deg / 90.0).round() as i64).rem_euclid(4) as usize]
}

/// A hop: up by `dy`, squashed by `coil`, claws open or shut.
fn hop(dy: f64, coil: f64, open: bool) -> Pose {
    pose(|p| {
        p.dy = dy;
        p.coil = coil;
        p.eyes = Eyes::Happy;
        p.mouth = Mouth::Grin;
        p.arms = claws(if open { 80.0 } else { 40.0 });
    })
}

/// Claws snap on Alert, the crab scuttles for the moves and as Idle1_3, hops with snapping
/// claws for Idle2_2, droops for Sad and sleeps with its claws on the ground.
fn adapt(anims: &mut [Anim]) {
    let alert = |open: bool, dy: f64| {
        pose(|p| {
            p.eyes = Eyes::Wide;
            p.brows = Brows::Up;
            p.mouth = Mouth::O;
            p.dy = dy;
            p.coil = 1.2;
            p.prop = Prop::Exclaim;
            p.arms = claws(if open { 80.0 } else { 40.0 });
        })
    };
    let alert_anim = rest(60)
        .to(alert(true, -5.0), 1, 90)
        .to(alert(false, 0.0), 1, 90)
        .to(alert(true, 0.0), 1, 90)
        .to(alert(false, 0.0), 1, 90)
        .to(alert(true, 0.0), 1, 90)
        .to(alert(false, 0.0), 1, 90)
        .hold(400)
        .to(REST, 2, 100);
    let shuffle = rest(80)
        .to(scuttle(0.0, 0.0, -1.0), 1, 90)
        .to(scuttle(90.0, -2.0, -1.0), 1, 90)
        .to(scuttle(180.0, -4.0, -1.0), 1, 90)
        .to(scuttle(270.0, -6.0, -1.0), 1, 90)
        .to(scuttle(360.0, -6.0, 0.0), 1, 300)
        .to(scuttle(450.0, -4.0, 1.0), 1, 90)
        .to(scuttle(540.0, -2.0, 1.0), 1, 90)
        .to(scuttle(630.0, 0.0, 1.0), 1, 90)
        .to(scuttle(720.0, 0.0, 0.0), 1, 90)
        .to(REST, 1, 200);
    let bounce = Seq::at(hop(0.0, 0.8, false), 90)
        .to(hop(-8.0, 1.12, true), 1, 90)
        .to(hop(-11.0, 1.05, false), 1, 100)
        .to(hop(-6.0, 1.1, true), 1, 90)
        .to(hop(0.0, 0.82, false), 1, 90);
    let hops = rest(80)
        .then(bounce.clone())
        .then(bounce.clone())
        .then(bounce)
        .to(REST, 1, 200);
    // Claws folded in front of the body, down low.
    let low = |p: &mut Pose| p.arms = [(10.0, 290.0), (10.0, 290.0)];
    let sad = pose(|p| {
        low(p);
        p.coil = 0.6;
        p.nod = 2.0;
        p.look = (0.0, 1.0);
        p.brows = Brows::Sad;
        p.mouth = Mouth::Frown;
    });
    let sad_anim = rest(60).to(sad, 3, 140).hold(1200).to(REST, 2, 120);
    for a in anims.iter_mut() {
        let name = a.name.clone();
        match name.as_str() {
            "Alert" => *a = Anim::plain("Alert", alert_anim.0.clone()),
            "Idle1_3" => *a = Anim::plain("Idle1_3", shuffle.0.clone()),
            "Idle2_2" => *a = Anim::plain("Idle2_2", hops.0.clone()),
            "Sad" => *a = Anim::plain("Sad", sad_anim.0.clone()),
            "Idle3_1" => {
                for (p, _) in &mut a.frames {
                    if let Prop::Zzz(_) = p.prop {
                        low(p);
                        p.coil = 0.45;
                    }
                }
            }
            _ => {}
        }
        // Moves: scuttle sideways (MoveRight goes to the screen's left), up and down too;
        // the held travel pose is mid-step.
        if let Some(dir) = name.strip_prefix("Move") {
            let (x, y) = match dir.trim_end_matches("Return") {
                "Right" => (-1.0, 0.0),
                "Left" => (1.0, 0.0),
                "Up" => (0.0, -1.0),
                _ => (0.0, 1.0),
            };
            let travel = |ph: f64| {
                pose(|p| {
                    *p = scuttle(ph, 0.0, x);
                    p.look = (x, y);
                    p.lean = 3.0 * x;
                    p.arms = claws(55.0);
                })
            };
            a.frames = if dir.ends_with("Return") {
                Seq::at(travel(450.0), 60)
                    .to(travel(540.0), 1, 80)
                    .to(REST, 1, 90)
                    .0
            } else {
                rest(60)
                    .to(travel(0.0), 1, 70)
                    .to(travel(90.0), 1, 70)
                    .to(travel(180.0), 1, 70)
                    .to(travel(270.0), 1, 70)
                    .to(travel(360.0), 1, 70)
                    .to(travel(450.0), 1, 70)
                    .0
            };
            a.sound = if dir.ends_with("Return") {
                None
            } else {
                Some("scuttle")
            };
        }
        if matches!(name.as_str(), "Alert" | "GetAttention") {
            a.sound = Some("snap");
        }
        smooth(&mut a.frames);
    }
}

/// Table arms Ferris holds its own way: the hand at the chin becomes a claw at the cheek,
/// the writing hand reaches down to the paper beside the crab, and the small lift of
/// speaking raises a claw a little higher than at rest (instead of dropping it).
fn retarget(arm: (f64, f64)) -> (f64, f64) {
    if arm == (40.0, 10.0) {
        (108.0, 62.0)
    } else if arm == own::A_CHIN {
        (20.0, 210.0)
    } else if arm.0 == own::A_WRITE.0 && (arm.1 == own::A_WRITE.1 || arm.1 == own::A_WRITE.1 + 12.0)
    {
        (30.0, arm.1 + 5.0)
    } else {
        arm
    }
}

/// Retargets the arms and eases between them again: the table eases between its arm poses
/// in its own angles, which dip low between the raised claws at rest and a raised pose;
/// Ferris eases between the claws as the rig draws them. A frame is eased when its arm lies
/// strictly between its neighbours' on a line (a tween).
fn smooth(frames: &mut [(Pose, u32)]) {
    let n = frames.len();
    for side in 0..2 {
        let v: Vec<(f64, f64)> = frames.iter().map(|f| f.0.arms[side]).collect();
        let dist = |a: (f64, f64), b: (f64, f64)| {
            ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt()
        };
        let key: Vec<bool> = (0..n)
            .map(|k| {
                if k == 0 || k + 1 == n {
                    return true;
                }
                let (a, b, c) = (v[k - 1], v[k], v[k + 1]);
                if a == b || b == c || a == c {
                    return true;
                }
                let cross = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
                let dot = (b.0 - a.0) * (c.0 - b.0) + (b.1 - a.1) * (c.1 - b.1);
                !(cross.abs() <= 1e-6 * dist(a, b) * dist(a, c) && dot > 0.0)
            })
            .collect();
        for k in 0..n {
            frames[k].0.arms[side] = if key[k] {
                retarget(v[k])
            } else {
                let i = (0..k).rev().find(|&i| key[i]).unwrap();
                let j = (k + 1..n).find(|&j| key[j]).unwrap();
                let t = dist(v[i], v[k]) / dist(v[i], v[j]);
                let (a, b) = (rig::claw(retarget(v[i])), rig::claw(retarget(v[j])));
                (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
            };
        }
    }
}

fn sounds() -> Vec<(&'static str, Pcm)> {
    let pcm = |data: Vec<i16>| Pcm {
        channels: 1,
        rate: RATE,
        bits: 16,
        data: data.iter().flat_map(|v| v.to_le_bytes()).collect(),
    };
    vec![
        (
            "show",
            pcm(clicks(
                &[(0, 700, 6500), (260, 1700, 5000), (340, 2200, 5500)],
                520,
            )),
        ),
        (
            "hide",
            pcm(clicks(
                &[(0, 2000, 5000), (110, 1500, 5000), (260, 650, 7500)],
                420,
            )),
        ),
        (
            "snap",
            pcm(clicks(
                &[
                    (0, 2600, 7000),
                    (90, 2400, 6500),
                    (180, 2600, 7000),
                    (270, 2800, 7500),
                ],
                380,
            )),
        ),
        (
            "scuttle",
            pcm(clicks(
                &[
                    (0, 3200, 2600),
                    (45, 3600, 2400),
                    (90, 3000, 2600),
                    (135, 3500, 2400),
                    (180, 3100, 2600),
                    (225, 3600, 2400),
                ],
                300,
            )),
        ),
    ]
}

const RATE: u32 = 22050;

/// Hard little clicks, as of a claw or a crab's feet: each (start ms, pitch Hz, peak) a
/// triangle tone with a breath of noise at its start, dying away fast; `ms` long in all.
/// Integer arithmetic only.
fn clicks(hits: &[(u64, u64, i64)], ms: u64) -> Vec<i16> {
    let n = (ms * RATE as u64 / 1000) as usize;
    let mut out = vec![0i64; n];
    let mut noise: u32 = 0x3c6e_f372;
    for &(start, f, peak) in hits {
        let s0 = (start * RATE as u64 / 1000) as usize;
        let mut env = peak << 10;
        let mut phase: u64 = 0;
        for (i, v) in out.iter_mut().enumerate().skip(s0) {
            phase += f * 65536 / RATE as u64;
            let tri = ((phase & 0xFFFF) as i64 - 32768).abs() - 16384;
            noise = noise.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let hiss = ((noise >> 16) & 0x7FFF) as i64 - 16384;
            let wave = if i - s0 < 60 { (tri + hiss) / 2 } else { tri };
            *v += wave * (env >> 10) / 16384;
            // About 7 ms to a third.
            env = env * 1008 / 1024;
        }
    }
    out.into_iter()
        .map(|v| v.clamp(i16::MIN as i64, i16::MAX as i64) as i16)
        .collect()
}
