//! Konqi, the KDE dragon (current design by Tyson Tan), drawn anew by code for the bentwire
//! mascots pack as a vector rig ([`rig`]) and rendered by the shared code of
//! [`bentwire_convert::own`] as `konqi` (modern) and `konqi-retro` (16-colour indexed
//! sheets: 15 colours and transparent). His own touches on the shared animation table: he
//! wags his tail when idle and when pleased, hops with a little roar when surprised, and
//! sleeps with his head sunk onto his scarf.
//!
//! This file is licensed CC BY-SA 4.0 like the drawing it describes (LICENSES/konqi.txt).

pub mod rig;

use bentwire_character::{Info, Pcm};

use bentwire_convert::own::pose::{Brows, Eyes, Mouth, Pose, Prop, REST};
use bentwire_convert::own::{Anim, Design, Style, pose, rest};

pub const KONQI: Design = Design {
    id: "konqi",
    name: "Konqi",
    shapes: rig::shapes,
    mouth_at: rig::mouth_at,
    mouth_shapes: rig::mouth_shapes,
    mouth: rig::MOUTH,
    icon_view: rig::icon_view,
    roles: &rig::ROLES,
    info,
    sounds,
    adapt,
    provenance: &crate::licences::KONQI,
};

fn info(style: Style) -> Vec<Info> {
    let intro = [
        "Hi, I'm Konqi, a small green dragon! I'm cheerful, quick to learn and a little forgetful.~~What was I about to tell you? Oh yes: your build is done!",
        "Hallo, ich bin Konqi, ein kleiner grüner Drache! Ich bin fröhlich, lerne schnell und bin ein bisschen vergesslich.~~Was wollte ich dir gerade sagen? Ach ja: Dein Build ist fertig!",
    ];
    match style {
        Style::Modern => bentwire_convert::own::info(
            [
                "Konqi",
                "Konqi, the KDE dragon, designed by Tyson Tan (CC BY-SA), drawn anew: a green dragon kid with two yellow antlers, a red scarf and a wagging tail. Drawn by code, not endorsed by KDE.",
                intro[0],
            ],
            [
                "Konqi",
                "Konqi, der KDE-Drache, entworfen von Tyson Tan (CC BY-SA), neu gezeichnet: ein grünes Drachenkind mit zwei gelben Geweihstangen, rotem Schal und wedelndem Schwanz. Per Code gezeichnet, nicht von KDE unterstützt.",
                intro[1],
            ],
        ),
        Style::Retro => bentwire_convert::own::info(
            [
                "Konqi (retro)",
                "Konqi, the KDE dragon (designed by Tyson Tan, CC BY-SA), as in 1997: 16 colours, hard edges. Drawn by code, not endorsed by KDE.",
                intro[0],
            ],
            [
                "Konqi (retro)",
                "Konqi, der KDE-Drache (entworfen von Tyson Tan, CC BY-SA), wie 1997: 16 Farben, harte Kanten. Per Code gezeichnet, nicht von KDE unterstützt.",
                intro[1],
            ],
        ),
    }
}

/// A wag of the tail to `curl`, the head tilting along.
fn wag(curl: f64, eyes: Eyes) -> Pose {
    pose(|p| {
        p.curl = curl;
        p.tilt = curl / 12.0;
        p.eyes = eyes;
    })
}

/// A step of the startled hop `dy` high: eyes wide, arms up.
fn hop(dy: f64, coil: f64) -> Pose {
    pose(|p| {
        p.dy = dy;
        p.coil = coil;
        p.eyes = Eyes::Wide;
        p.brows = Brows::Up;
        p.mouth = Mouth::O;
        p.curl = 30.0;
        p.arms = [(120.0, 20.0), (120.0, 20.0)];
    })
}

/// Idle1_3 wags the tail, Pleased and Congratulate wag along, Surprised hops, Alert and
/// GetAttention roar, and Konqi sleeps with his head sunk onto his scarf.
fn adapt(anims: &mut [Anim]) {
    let wagging = rest(80)
        .to(wag(-30.0, Eyes::Open), 1, 110)
        .to(wag(30.0, Eyes::Happy), 1, 110)
        .to(wag(-30.0, Eyes::Happy), 1, 110)
        .to(wag(30.0, Eyes::Happy), 1, 110)
        .to(wag(-30.0, Eyes::Happy), 1, 110)
        .to(wag(20.0, Eyes::Open), 1, 120)
        .to(REST, 1, 160);
    let surprised = rest(60)
        .to(hop(0.0, 0.9), 1, 60)
        .to(hop(-10.0, 1.08), 1, 70)
        .to(hop(-12.0, 1.04), 1, 70)
        .to(hop(0.0, 0.92), 1, 70)
        .to(hop(0.0, 1.0), 1, 80)
        .hold(600)
        .to(REST, 2, 100);
    for a in anims.iter_mut() {
        match a.name.as_str() {
            "Idle1_3" => *a = Anim::plain("Idle1_3", wagging.0.clone()),
            "Surprised" => {
                *a = Anim::plain("Surprised", surprised.0.clone());
                a.sound = Some("roar");
            }
            "Pleased" | "Congratulate" => {
                // The tail wags left and right from frame to frame while he is glad.
                for (i, (p, _)) in a.frames.iter_mut().enumerate() {
                    if *p != REST {
                        p.curl = if i % 2 == 0 { -28.0 } else { 28.0 };
                    }
                }
            }
            "Idle3_1" => {
                for (p, _) in &mut a.frames {
                    if let Prop::Zzz(_) = p.prop {
                        p.nod += 5.0;
                        p.tilt = -6.0;
                        p.curl = -40.0;
                        p.arms = [(25.0, -20.0), (25.0, -20.0)];
                    }
                }
            }
            _ => {}
        }
        if matches!(a.name.as_str(), "Alert" | "GetAttention") {
            a.sound = Some("roar");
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
    let mut show = chirp(420, 700, 110, 6000, 0);
    show.extend(vec![0; 500]);
    show.extend(chirp(620, 980, 150, 6500, 0));
    let mut hide = chirp(900, 600, 120, 6000, 0);
    hide.extend(vec![0; 500]);
    hide.extend(chirp(620, 380, 170, 6000, 0));
    vec![
        ("show", pcm(show)),
        ("hide", pcm(hide)),
        ("roar", pcm(chirp(300, 520, 340, 7500, 38))),
    ]
}

const RATE: u32 = 22050;

/// A small dragon's voice: a triangle tone with a soft second partial whose pitch slides
/// from `f0` to `f1` Hz over `ms`, rising fast and fading from `peak`; `growl` (Hz, 0 for
/// none) flutters its loudness, which turns the chirp into a little roar. Integer
/// arithmetic only.
fn chirp(f0: u64, f1: u64, ms: u64, peak: i64, growl: u64) -> Vec<i16> {
    let rate = RATE as u64;
    let n = ms * rate / 1000;
    let (mut phase, mut flutter): (u64, u64) = (0, 0);
    (0..n)
        .map(|i| {
            let f = (f0 * (n - i) + f1 * i) / n;
            phase += f * 65536 / rate;
            flutter += growl * 65536 / rate;
            let tri = |ph: u64| ((ph & 0xFFFF) as i64 - 32768).abs() - 16384;
            let wave = (tri(phase) * 3 + tri(phase * 2)) / 4;
            let attack = n / 8;
            let env = if i < attack {
                peak * i as i64 / attack as i64
            } else {
                peak * (n - i) as i64 / (n - attack) as i64
            };
            // The growl: loudness between a half and full, as a square.
            let env = if growl > 0 && flutter & 0x8000 != 0 {
                env / 2
            } else {
                env
            };
            (wave * env / 16384) as i16
        })
        .collect()
}
