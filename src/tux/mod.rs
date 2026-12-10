//! Tux, the Linux penguin (created by Larry Ewing using The GIMP), drawn anew by code for the
//! bentwire mascots pack as a vector rig ([`rig`]) and rendered by the shared code of
//! [`bentwire_convert::own`] as `tux` (modern) and `tux-retro` (15-colour indexed sheets: 14
//! colours and transparent). His own touches on the shared animation table: a happy waddle
//! when idle, a belly slide when he moves sideways, flapping flippers when surprised, and
//! sleep with his head tucked down.

pub mod rig;

use bentwire_character::{Info, Pcm};

use bentwire_convert::own::pose::{Brows, Eyes, Mouth, Pose, Prop, REST};
use bentwire_convert::own::{self, Anim, Design, Seq, Style, pose, rest};

pub const TUX: Design = Design {
    id: "tux",
    name: "Tux",
    shapes: rig::shapes,
    mouth_at: rig::mouth_at,
    mouth_shapes: rig::mouth_shapes,
    mouth: rig::MOUTH,
    icon_view: rig::icon_view,
    roles: &rig::ROLES,
    info,
    sounds,
    adapt,
    provenance: &crate::licences::TUX,
};

fn info(style: Style) -> Vec<Info> {
    let intro = [
        "Hi, I'm Tux, a well-fed penguin. I'll keep an eye on your terminal and waddle over when something needs you!~~If a build takes long, I'll just have a little nap.",
        "Hallo, ich bin Tux, ein gut genährter Pinguin. Ich behalte dein Terminal im Auge und watschle herbei, wenn etwas dich braucht!~~Dauert ein Build lange, mache ich einfach ein kleines Nickerchen.",
    ];
    match style {
        Style::Modern => own::info(
            [
                "Tux",
                "Tux, the Linux penguin, created by Larry Ewing using The GIMP: a plump, contented penguin who waddles, flaps his flippers and slides on his belly. Drawn by code, not endorsed by the Linux project.",
                intro[0],
            ],
            [
                "Tux",
                "Tux, der Linux-Pinguin, geschaffen von Larry Ewing mit The GIMP: ein rundlicher, zufriedener Pinguin, der watschelt, mit den Flossen flattert und auf dem Bauch rutscht. Per Code gezeichnet, nicht vom Linux-Projekt unterstützt.",
                intro[1],
            ],
        ),
        Style::Retro => own::info(
            [
                "Tux (retro)",
                "Tux, the Linux penguin (created by Larry Ewing using The GIMP), as in 1997: 15 colours, hard edges. Drawn by code, not endorsed by the Linux project.",
                intro[0],
            ],
            [
                "Tux (retro)",
                "Tux, der Linux-Pinguin (geschaffen von Larry Ewing mit The GIMP), wie 1997: 15 Farben, harte Kanten. Per Code gezeichnet, nicht vom Linux-Projekt unterstützt.",
                intro[1],
            ],
        ),
    }
}

/// The belly slide towards screen side `x` (-1 or 1), `k` of the way down (0 upright, 1 flat
/// on the belly).
fn slide(x: f64, k: f64) -> Pose {
    pose(|p| {
        p.rock = 78.0 * x * k;
        p.dx = -38.0 * x * k;
        p.dy = -29.0 * k;
        p.sx = 1.0 - 0.14 * k;
        p.sy = 1.0 - 0.14 * k;
        p.look = (0.0, -k);
        p.nod = -2.0 * k;
        // The head up, looking ahead and at you.
        p.tilt = -50.0 * x * k;
        p.eyes = if k > 0.5 { Eyes::Happy } else { Eyes::Open };
        p.mouth = if k > 0.5 { Mouth::Grin } else { Mouth::Smile };
        // Flippers back along the body.
        p.arms = [(25.0 + 10.0 * k, -10.0), (25.0 + 10.0 * k, -10.0)];
    })
}

/// A step of the waddle: rocked `a` degrees, the flippers out a little.
fn waddle(a: f64, e: Eyes) -> Pose {
    pose(|p| {
        p.rock = a;
        p.eyes = e;
        p.lean = -a / 4.0;
        p.look = (a / 8.0, 0.0);
        p.arms = [(55.0 + a * 2.0, -90.0), (55.0 - a * 2.0, -90.0)];
    })
}

/// A flap of both flippers, up (`up` true) or down, from a jump `dy` high.
fn flap(up: bool, dy: f64) -> Pose {
    pose(|p| {
        p.eyes = Eyes::Wide;
        p.brows = Brows::Up;
        p.mouth = Mouth::O;
        p.dy = dy;
        let a = if up { (120.0, 30.0) } else { (85.0, 0.0) };
        p.arms = [a, a];
    })
}

/// Idle1_3 waddles, MoveLeft and MoveRight are belly slides, Surprised flaps, Tux sleeps with
/// his head tucked down, a flipper reaches the beak for the hand at the chin, Alert and
/// GetAttention squawk and Congratulate gets the flap sound.
fn adapt(anims: &mut [Anim]) {
    let waddling = rest(80)
        .to(waddle(-7.0, Eyes::Open), 1, 130)
        .to(waddle(7.0, Eyes::Happy), 1, 150)
        .to(waddle(-7.0, Eyes::Happy), 1, 150)
        .to(waddle(7.0, Eyes::Happy), 1, 150)
        .to(waddle(-4.0, Eyes::Open), 1, 140)
        .to(REST, 1, 200);
    let surprised = rest(60)
        .to(flap(true, -9.0), 1, 70)
        .to(flap(false, -6.0), 1, 70)
        .to(flap(true, -4.0), 1, 70)
        .to(flap(false, -1.0), 1, 70)
        .to(flap(true, 0.0), 1, 80)
        .hold(600)
        .to(REST, 2, 100);
    for a in anims.iter_mut() {
        for (p, _) in &mut a.frames {
            // Hand to chin: the flipper reaches up past the cheek to the beak.
            if p.arms[1] == own::A_CHIN {
                p.arms[1] = (150.0, 88.0);
            }
            // The magnifier held up, never out sideways past the canvas.
            if p.prop == Prop::Lens {
                let (u, b) = p.arms[1];
                p.arms[1] = (u.max(105.0), b.max(40.0));
            }
        }
        let x = match a.name.as_str() {
            "MoveRight" | "MoveRightReturn" => -1.0,
            _ => 1.0,
        };
        match a.name.as_str() {
            "Idle1_3" => *a = Anim::plain("Idle1_3", waddling.0.clone()),
            "Surprised" => {
                *a = Anim::plain("Surprised", surprised.0.clone());
                a.sound = Some("flap");
            }
            "MoveLeft" | "MoveRight" => {
                a.frames = rest(60)
                    .to(
                        pose(|p| {
                            p.coil = 0.88;
                            p.lean = 2.0 * x;
                            p.arms = [(70.0, 10.0), (70.0, 10.0)];
                        }),
                        1,
                        90,
                    )
                    .to(slide(x, 0.45), 1, 80)
                    .to(slide(x, 1.0), 1, 90)
                    .0
            }
            "MoveLeftReturn" | "MoveRightReturn" => {
                a.frames = Seq::at(slide(x, 1.0), 60)
                    .to(slide(x, 0.45), 1, 80)
                    .to(REST, 1, 90)
                    .0
            }
            "Idle3_1" => {
                for (p, _) in &mut a.frames {
                    if let Prop::Zzz(_) = p.prop {
                        p.nod += 9.0;
                        p.tilt = 5.0;
                        p.arms = [(20.0, -15.0), (20.0, -15.0)];
                    }
                }
            }
            _ => {}
        }
        match a.name.as_str() {
            "Alert" | "GetAttention" => a.sound = Some("squawk"),
            "Congratulate" => a.sound = Some("flap"),
            _ => {}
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
    let mut show = honk(330, 420, 110, 6000);
    show.extend(vec![0; 600]);
    show.extend(honk(440, 600, 170, 7000));
    let mut hide = honk(520, 400, 130, 6000);
    hide.extend(vec![0; 500]);
    hide.extend(honk(380, 250, 200, 6500));
    let mut squawk = honk(560, 700, 120, 7500);
    squawk.extend(vec![0; 700]);
    squawk.extend(honk(600, 760, 160, 8000));
    vec![
        ("show", pcm(show)),
        ("hide", pcm(hide)),
        ("squawk", pcm(squawk)),
        ("flap", pcm(flaps(&[0, 90, 180], 300))),
    ]
}

const RATE: u32 = 22050;

/// A penguin's honk: a buzzy, nasal tone (a sawtooth with a little square and noise) whose
/// pitch slides from `f0` to `f1` Hz over `ms`, with a quick attack and a fade to `peak`.
/// Integer arithmetic only.
fn honk(f0: u64, f1: u64, ms: u64, peak: i64) -> Vec<i16> {
    let n = ms * RATE as u64 / 1000;
    let mut phase: u64 = 0;
    let mut noise: u32 = 0x5bd1_e995;
    (0..n)
        .map(|i| {
            let f = (f0 * (n - i) + f1 * i) / n;
            phase += f * 65536 / RATE as u64;
            let p = (phase & 0xFFFF) as i64;
            let saw = p / 2 - 16384;
            // A second, slightly detuned partial makes it rasp.
            let p2 = ((phase * 2 + phase / 50) & 0xFFFF) as i64;
            let sq = if p2 < 32768 { 8192 } else { -8192 };
            noise = noise.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let hiss = ((noise >> 16) & 0x7FFF) as i64 - 16384;
            let wave = (saw * 5 + sq * 2 + hiss) / 7;
            let attack = n / 10;
            let env = if i < attack {
                i as i64 * peak / attack as i64
            } else {
                (n - i) as i64 * peak / (n - attack) as i64
            };
            (wave * env / 16384) as i16
        })
        .collect()
}

/// Soft flutters of flippers: at each start (ms) a burst of low-passed noise dying away fast;
/// `ms` long in all. Integer arithmetic only.
fn flaps(starts: &[u64], ms: u64) -> Vec<i16> {
    let n = (ms * RATE as u64 / 1000) as usize;
    let mut out = vec![0i64; n];
    let mut noise: u32 = 0x2f6b_1c39;
    for &start in starts {
        let s0 = (start * RATE as u64 / 1000) as usize;
        let mut env: i64 = 9000 << 10;
        let mut low: i64 = 0;
        for v in out.iter_mut().skip(s0) {
            noise = noise.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let x = ((noise >> 16) & 0x7FFF) as i64 - 16384;
            low += (x - low) / 6;
            *v += low * 2 * (env >> 10) / 16384;
            // About 12 ms to a third.
            env = env * 1016 / 1024;
        }
    }
    out.into_iter()
        .map(|v| v.clamp(i16::MIN as i64, i16::MAX as i64) as i16)
        .collect()
}
