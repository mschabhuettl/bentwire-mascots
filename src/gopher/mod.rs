//! Gopher, a plump pocket gopher of the bentwire mascots pack, described once as a vector rig
//! ([`rig`]) and rendered by the shared code of [`bentwire_convert::own`] as `gopher` (modern)
//! and `gopher-retro` (16-colour indexed sheets: 15 colours and transparent). Its own
//! touches on the shared animation table: it pops out of its burrow for Show and dives back
//! for Hide, ducks into the burrow and peeks out when idle, sniffs with a wiggling nose and
//! twitching ears, pricks its ears when listening or surprised, and sleeps half down in its
//! burrow.

pub mod rig;

use bentwire_character::{Info, Pcm};

use bentwire_convert::own::pose::{Eyes, Mouth, Pose, Prop, REST};
use bentwire_convert::own::{self, Anim, Design, Seq, Style, pose, rest};

pub const GOPHER: Design = Design {
    id: "gopher",
    name: "Gopher",
    shapes: rig::shapes,
    mouth_at: rig::mouth_at,
    mouth_shapes: rig::mouth_shapes,
    mouth: rig::MOUTH,
    icon_view: rig::icon_view,
    roles: &rig::ROLES,
    info,
    sounds,
    adapt,
    provenance: &crate::licences::GOPHER,
};

fn info(style: Style) -> Vec<Info> {
    let intro = [
        "Hi, I'm Gopher! I'll dig up whatever you need.~~Sniff, sniff... is that a fresh build I smell?",
        "Hallo, ich bin Gopher! Ich grabe für dich aus, was du brauchst.~~Schnupper, schnupper ... riecht es hier nach einem frischen Build?",
    ];
    match style {
        Style::Modern => own::info(
            [
                "Gopher",
                "The Go gopher, designed by Renee French (CC BY 4.0), drawn anew: it pops out of its burrow, sniffs the air, twitches its ears and dives back down when it is time to go. Drawn by code, not endorsed by the Go project.",
                intro[0],
            ],
            [
                "Gopher",
                "Der Go-Gopher, entworfen von Renee French (CC BY 4.0), neu gezeichnet: Er springt aus seinem Bau, schnuppert, zuckt mit den Ohren und taucht wieder ab, wenn es Zeit ist. Per Code gezeichnet, nicht vom Go-Projekt unterstützt.",
                intro[1],
            ],
        ),
        Style::Retro => own::info(
            [
                "Gopher (retro)",
                "Gopher as in 1997: 16 colours, hard edges. Drawn by code, not endorsed by the Go project.",
                intro[0],
            ],
            [
                "Gopher (retro)",
                "Gopher wie 1997: 16 Farben, harte Kanten. Per Code gezeichnet, nicht vom Go-Projekt unterstützt.",
                intro[1],
            ],
        ),
    }
}

/// A pose `tuck` deep in the burrow (hole open), looking `x` to the side.
fn burrow(tuck: f64, x: f64, eyes: Eyes) -> Pose {
    pose(|p| {
        p.tuck = tuck;
        p.shutter = 1.0;
        p.look = (x, 0.0);
        p.eyes = eyes;
        p.arms = [(20.0, 10.0), (20.0, 10.0)];
    })
}

/// A sniff: the nose wiggles (curl), the ears twitch (hands), the eyes look up.
fn sniff(curl: f64, ears: f64) -> Pose {
    pose(|p| {
        p.curl = curl;
        p.hands = ears;
        p.look = (0.2, -0.8);
        p.nod = -1.0;
    })
}

/// Show pops out of the burrow, Hide dives back, Idle1_3 ducks in and peeks out, Idle1_4
/// sniffs, listening and surprise prick the ears, and the gopher sleeps half in its burrow.
fn adapt(anims: &mut [Anim]) {
    let hole = |size: f64| burrow(1.0, 0.0, Eyes::Closed).with_shutter(size);
    let peek = |tuck: f64, x: f64| burrow(tuck, x, Eyes::Open);
    let pop = |dy: f64, coil: f64| {
        pose(|p| {
            p.shutter = 1.0;
            p.dy = dy;
            p.coil = coil;
            p.eyes = Eyes::Happy;
            p.mouth = Mouth::Grin;
            p.arms = [(115.0, 25.0), (115.0, 25.0)];
            p.hands = 14.0;
        })
    };
    let show = Seq::at(hole(0.25), 70)
        .to(hole(0.6), 1, 70)
        .to(hole(1.0), 1, 70)
        .to(peek(0.62, 0.0), 1, 90)
        .to(peek(0.5, -1.0), 1, 90)
        .hold(160)
        .to(peek(0.5, 1.0), 2, 70)
        .hold(160)
        .to(pop(-12.0, 1.08), 1, 90)
        .to(pop(0.0, 0.9), 1, 80)
        .to(pose(|p| p.shutter = 0.6), 1, 80)
        .to(pose(|p| p.shutter = 0.2), 1, 70)
        .to(REST, 1, 100);
    let hide = rest(60)
        .to(sniff(-20.0, 10.0), 1, 90)
        .to(sniff(16.0, -8.0), 1, 90)
        .to(pose(|p| p.shutter = 0.5), 1, 70)
        .to(
            pose(|p| {
                p.shutter = 1.0;
                p.eyes = Eyes::Wide;
            }),
            1,
            70,
        )
        .to(pop(-10.0, 1.1), 1, 80)
        .to(
            pose(|p| {
                *p = burrow(0.45, 0.0, Eyes::Closed);
                p.arms = [(150.0, 20.0), (150.0, 20.0)];
            }),
            1,
            70,
        )
        .to(burrow(1.0, 0.0, Eyes::Closed), 1, 70)
        .hold(120)
        .to(hole(0.5), 1, 70)
        .to(hole(0.15), 1, 70);
    let duck = rest(80)
        .to(pose(|p| p.shutter = 1.0), 1, 80)
        .to(burrow(1.0, 0.0, Eyes::Closed), 2, 60)
        .hold(700)
        .to(peek(0.55, 0.0), 1, 120)
        .to(peek(0.5, -1.0), 1, 110)
        .hold(300)
        .to(peek(0.5, 1.0), 2, 90)
        .hold(300)
        .to(pop(-8.0, 1.06), 1, 90)
        .to(pop(0.0, 0.94), 1, 80)
        .to(pose(|p| p.shutter = 0.4), 1, 80)
        .to(REST, 1, 100);
    let sniffing = rest(100)
        .to(sniff(0.0, 0.0), 1, 200)
        .to(sniff(-24.0, 12.0), 1, 80)
        .to(sniff(22.0, 0.0), 1, 80)
        .to(sniff(-24.0, -10.0), 1, 80)
        .to(sniff(22.0, 0.0), 1, 80)
        .to(sniff(0.0, 0.0), 1, 260)
        .to(sniff(-18.0, 14.0), 1, 80)
        .to(sniff(16.0, 0.0), 1, 80)
        .to(sniff(0.0, 0.0), 1, 200)
        .to(REST, 1, 150);
    for a in anims.iter_mut() {
        let sound = a.sound;
        match a.name.as_str() {
            "Show" => *a = Anim::plain("Show", show.0.clone()),
            "Hide" => *a = Anim::plain("Hide", hide.0.clone()),
            "Idle1_3" => *a = Anim::plain("Idle1_3", duck.0.clone()),
            "Idle1_4" => *a = Anim::plain("Idle1_4", sniffing.0.clone()),
            "Hearing_1" | "StartListening" | "StopListening" | "Surprised" | "Alert"
            | "GetAttention" | "GetAttentionReturn" => {
                // Ears pricked: up and out while listening or startled.
                for (p, _) in &mut a.frames {
                    if p.prop == Prop::Waves || p.eyes == Eyes::Wide || p.arms[0].0 == 105.0 {
                        p.hands = 16.0;
                    }
                }
            }
            "Idle3_1" => {
                // Asleep half down in the burrow, paws folded on the rim.
                let n = a.frames.len();
                for (i, (p, _)) in a.frames.iter_mut().enumerate() {
                    if let Prop::Zzz(_) = p.prop {
                        p.tuck = 0.3;
                        p.shutter = 1.0;
                        p.arms = [(25.0, 95.0), (25.0, 95.0)];
                        p.hands = -12.0;
                    } else if i == 1 || i == n - 3 {
                        p.shutter = 1.0;
                        p.tuck = 0.1;
                    } else if i == n - 2 {
                        p.shutter = 0.5;
                    }
                }
            }
            _ => {}
        }
        a.sound = match a.name.as_str() {
            "Alert" | "GetAttention" => Some("squeak"),
            _ => sound,
        };
    }
}

/// Pose helpers the adaptations share.
trait With {
    fn with_shutter(self, s: f64) -> Pose;
}

impl With for Pose {
    fn with_shutter(mut self, s: f64) -> Pose {
        self.shutter = s;
        self
    }
}

fn sounds() -> Vec<(&'static str, Pcm)> {
    let pcm = |data: Vec<i16>| Pcm {
        channels: 1,
        rate: RATE,
        bits: 16,
        data: data.iter().flat_map(|v| v.to_le_bytes()).collect(),
    };
    let mix = |a: Vec<i16>, b: Vec<i16>| -> Vec<i16> {
        let n = a.len().max(b.len());
        (0..n)
            .map(|i| {
                let v = *a.get(i).unwrap_or(&0) as i32 + *b.get(i).unwrap_or(&0) as i32;
                v.clamp(i16::MIN as i32, i16::MAX as i32) as i16
            })
            .collect()
    };
    vec![
        (
            "show",
            // Scrabbling claws in the dirt, then a pop and a happy chirp.
            pcm(mix(
                scratches(&[0, 60, 120, 180, 240], 700),
                squeak(
                    &[(330, 900, 1800, 70, 6000), (440, 1500, 2100, 90, 5000)],
                    700,
                ),
            )),
        ),
        (
            "hide",
            // A chirp, a pop, the scrabble down the burrow.
            pcm(mix(
                squeak(&[(0, 1900, 1200, 80, 5000)], 600),
                scratches(&[200, 260, 320, 380, 440], 600),
            )),
        ),
        (
            "squeak",
            pcm(squeak(
                &[(0, 1600, 2600, 70, 6500), (110, 1700, 2900, 80, 6500)],
                320,
            )),
        ),
    ]
}

const RATE: u32 = 22050;

/// Squeaks: each (start ms, from Hz, to Hz, length ms, peak) a triangle tone gliding in
/// pitch, rising fast and dying away; `ms` long in all. Integer arithmetic only.
fn squeak(notes: &[(u64, u64, u64, u64, i64)], ms: u64) -> Vec<i16> {
    let rate = RATE as u64;
    let n = (ms * rate / 1000) as usize;
    let mut out = vec![0i64; n];
    for &(start, f0, f1, len, peak) in notes {
        let s0 = (start * rate / 1000) as usize;
        let l = (len * rate / 1000).max(1);
        let mut phase: u64 = 0;
        for (i, v) in out.iter_mut().skip(s0).take(l as usize).enumerate() {
            let i = i as u64;
            let f = (f0 * (l - i) + f1 * i) / l;
            phase += f * 65536 / rate;
            let tri = ((phase & 0xFFFF) as i64 - 32768).abs() - 16384;
            // Attack over the first eighth, then a straight fall.
            let env = if i < l / 8 {
                peak * i as i64 / (l / 8).max(1) as i64
            } else {
                peak * (l - i) as i64 / (l - l / 8) as i64
            };
            *v += tri * env / 16384;
        }
    }
    out.into_iter()
        .map(|v| v.clamp(i16::MIN as i64, i16::MAX as i64) as i16)
        .collect()
}

/// Claws scratching dirt: at each start (ms) a short burst of low, rough noise; `ms` long
/// in all. Integer arithmetic only.
fn scratches(starts: &[u64], ms: u64) -> Vec<i16> {
    let rate = RATE as u64;
    let n = (ms * rate / 1000) as usize;
    let mut out = vec![0i64; n];
    let mut noise: u32 = 0x2f6b_91c3;
    for (k, &start) in starts.iter().enumerate() {
        let s0 = (start * rate / 1000) as usize;
        let mut env: i64 = (3500 + 700 * (k as i64 % 3)) << 10;
        let mut last: i64 = 0;
        for v in out.iter_mut().skip(s0) {
            noise = noise.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let hiss = ((noise >> 16) & 0x7FFF) as i64 - 16384;
            // A one-pole low pass makes the hiss rough and dull, like dirt.
            last += (hiss - last) / 3;
            *v += last * (env >> 10) / 16384;
            // About 12 ms to a third.
            env = env * 1016 / 1024;
        }
    }
    out.into_iter()
        .map(|v| v.clamp(i16::MIN as i64, i16::MAX as i64) as i16)
        .collect()
}
