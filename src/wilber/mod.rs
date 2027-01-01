//! Wilber, the creature GIMP calls its mascot (first drawn by Tuomas Kuosmanen in 1997,
//! current version by Aryeom Han, CC BY-SA 4.0), as a figure of our own for the bentwire
//! mascots pack: a vector rig ([`rig`]) rendered by the shared code of
//! [`bentwire_convert::own`] as `wilber` (modern) and `wilber-retro` (16-colour indexed
//! sheets: 14 colours and transparent). His own touches on the shared animation table: he
//! wiggles his ears when idle and when pleased, hops with a yip when surprised, and sleeps
//! with his head sunk and his ears out and down.
//!
//! This file is licensed CC BY-SA 4.0 like the drawing it describes (LICENSES/wilber.txt).

pub mod rig;

use bentwire_character::{Info, Pcm};

use bentwire_convert::own::pose::{Brows, Eyes, Mouth, Pose, Prop, REST};
use bentwire_convert::own::{Anim, Design, Style, pose, rest};

pub const WILBER: Design = Design {
    id: "wilber",
    name: "Wilber",
    shapes: rig::shapes,
    mouth_at: rig::mouth_at,
    mouth_shapes: rig::mouth_shapes,
    mouth: rig::MOUTH,
    icon_view: rig::icon_view,
    roles: &rig::ROLES,
    info,
    sounds,
    adapt,
    provenance: &crate::licences::WILBER,
};

fn info(style: Style) -> Vec<Info> {
    let intro = [
        "Hi, I'm Wilber! I keep a brush behind my ear, in case something needs a bit of colour.~~Shall we look at your pictures, or at your build first?",
        "Hallo, ich bin Wilber! Hinter meinem Ohr steckt ein Pinsel, falls etwas ein bisschen Farbe braucht.~~Schauen wir zuerst auf deine Bilder oder auf deinen Build?",
    ];
    match style {
        Style::Modern => bentwire_convert::own::info(
            [
                "Wilber",
                "Wilber, GIMP's mascot (first drawn by Tuomas Kuosmanen, current version by Aryeom Han, CC BY-SA 4.0), as a figure of our own: a grey-brown creature with big eyes, a black nose and a brush behind his ear. Drawn by code, not by the GIMP team and not endorsed by it.",
                intro[0],
            ],
            [
                "Wilber",
                "Wilber, das GIMP-Maskottchen (zuerst gezeichnet von Tuomas Kuosmanen, aktuelle Fassung von Aryeom Han, CC BY-SA 4.0), als eigene Figur: ein graubraunes Wesen mit großen Augen, schwarzer Nase und einem Pinsel hinter dem Ohr. Per Code gezeichnet, nicht vom GIMP-Team und nicht von ihm unterstützt.",
                intro[1],
            ],
        ),
        Style::Retro => bentwire_convert::own::info(
            [
                "Wilber (retro)",
                "Wilber, GIMP's mascot (current version by Aryeom Han, CC BY-SA 4.0), as a figure of our own, as in 1997: 16 colours, hard edges. Drawn by code, not by the GIMP team and not endorsed by it.",
                intro[0],
            ],
            [
                "Wilber (retro)",
                "Wilber, das GIMP-Maskottchen (aktuelle Fassung von Aryeom Han, CC BY-SA 4.0), als eigene Figur, wie 1997: 16 Farben, harte Kanten. Per Code gezeichnet, nicht vom GIMP-Team und nicht von ihm unterstützt.",
                intro[1],
            ],
        ),
    }
}

/// The ears out (positive `curl`) or in, the head tilting along.
fn wiggle(curl: f64, eyes: Eyes) -> Pose {
    pose(|p| {
        p.curl = curl;
        p.tilt = curl / 10.0;
        p.eyes = eyes;
    })
}

/// A step of the startled hop `dy` high: eyes wide, ears and arms up.
fn hop(dy: f64, coil: f64) -> Pose {
    pose(|p| {
        p.dy = dy;
        p.coil = coil;
        p.eyes = Eyes::Wide;
        p.brows = Brows::Up;
        p.mouth = Mouth::O;
        p.curl = -24.0;
        p.arms = [(120.0, 20.0), (120.0, 20.0)];
    })
}

/// Idle1_3 wiggles the ears, Pleased and Congratulate wiggle along, Surprised hops, Alert
/// and GetAttention yip, and Wilber sleeps with his head sunk and his ears out and down.
fn adapt(anims: &mut [Anim]) {
    let wiggling = rest(80)
        .to(wiggle(-24.0, Eyes::Open), 1, 110)
        .to(wiggle(24.0, Eyes::Happy), 1, 110)
        .to(wiggle(-24.0, Eyes::Happy), 1, 110)
        .to(wiggle(24.0, Eyes::Happy), 1, 110)
        .to(wiggle(-24.0, Eyes::Happy), 1, 110)
        .to(wiggle(16.0, Eyes::Open), 1, 120)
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
            "Idle1_3" => *a = Anim::plain("Idle1_3", wiggling.0.clone()),
            "Surprised" => {
                *a = Anim::plain("Surprised", surprised.0.clone());
                a.sound = Some("yip");
            }
            "Pleased" | "Congratulate" => {
                // The ears wiggle out and in from frame to frame while he is glad.
                for (i, (p, _)) in a.frames.iter_mut().enumerate() {
                    if *p != REST {
                        p.curl = if i % 2 == 0 { -20.0 } else { 20.0 };
                    }
                }
            }
            "Idle3_1" => {
                for (p, _) in &mut a.frames {
                    if let Prop::Zzz(_) = p.prop {
                        p.nod += 5.0;
                        p.tilt = -6.0;
                        p.curl = 40.0;
                        p.arms = [(25.0, -20.0), (25.0, -20.0)];
                    }
                }
            }
            _ => {}
        }
        if matches!(a.name.as_str(), "Alert" | "GetAttention") {
            a.sound = Some("yip");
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
    let mut show = chirp(520, 820, 90, 6000, 0);
    show.extend(vec![0; 400]);
    show.extend(chirp(760, 1180, 120, 6500, 0));
    let mut hide = chirp(1040, 720, 100, 6000, 0);
    hide.extend(vec![0; 400]);
    hide.extend(chirp(700, 440, 150, 6000, 0));
    let mut yip = chirp(640, 1240, 90, 7500, 0);
    yip.extend(vec![0; 700]);
    yip.extend(chirp(700, 1320, 110, 7500, 0));
    vec![("show", pcm(show)), ("hide", pcm(hide)), ("yip", pcm(yip))]
}

const RATE: u32 = 22050;

/// A small creature's voice: a triangle tone with a soft second partial whose pitch slides
/// from `f0` to `f1` Hz over `ms`, rising fast and fading from `peak`; `growl` (Hz, 0 for
/// none) flutters its loudness, which roughens the chirp. Integer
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
