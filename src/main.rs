//! Generator of the bentwire mascots pack: `cargo run --release [-- --folders] [DIR]`
//! writes `<id>.bwc` (modern and retro of every mascot) into DIR (default: the repository
//! root); with `--folders`, character folders instead (for a look with bentwire's gallery
//! example or `bentwired --characters`). Byte-identical on every run.

mod ferris;
mod gopher;
mod konqi;
mod licences;
mod tux;
mod wilber;

use bentwire_convert::own::{Design, Style};
use std::path::PathBuf;

const MASCOTS: [Design; 5] = [
    ferris::FERRIS,
    tux::TUX,
    gopher::GOPHER,
    konqi::KONQI,
    wilber::WILBER,
];

fn main() {
    let mut folders = false;
    let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for a in std::env::args().skip(1) {
        if a == "--folders" {
            folders = true;
        } else {
            dir = PathBuf::from(a);
        }
    }
    std::fs::create_dir_all(&dir).expect("create the output folder");
    for (design, style) in MASCOTS
        .iter()
        .flat_map(|d| [(d, Style::Modern), (d, Style::Retro)])
    {
        let id = design.id(style);
        let pkg = design
            .build(style)
            .unwrap_or_else(|e| panic!("{id}: {e:?}"));
        if folders {
            let d = dir.join(&id);
            if d.exists() {
                std::fs::remove_dir_all(&d).expect("remove the old folder");
            }
            pkg.write_folder(&d).expect("write the character");
        } else {
            pkg.write_bwc(&dir.join(format!("{id}.bwc")))
                .expect("write the character");
        }
        println!("wrote {id}");
    }
}
