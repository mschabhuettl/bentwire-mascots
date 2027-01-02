# Changelog

All notable changes to the mascots pack are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions are calendar versions
`YYYY.MM.N`.

## [Unreleased]

## [2027.01.1] - 2027-01-02

Requires bentwire 0.13.0 or later; checked with bentwire 0.20.3. 10 characters; the six
of Ferris, Tux and the Gopher are unchanged, and the two Konqi files differ only in the
licence note.

### Added

- Wilber, GIMP's mascot, as a figure of our own (`wilber`, `wilber-retro`), CC BY-SA 4.0:
  only the features GIMP's logo guidelines name in words are taken over, the rest is
  invented; no picture of Wilber was used. The licence note and the README say that GIMP
  accepts no AI-generated contributions and that this figure, code written with AI
  assistance, is not offered to GIMP.

### Changed

- README: a section on the animations and on what each mascot does in its own way.
- Konqi's licence note names both dates on which KDE's page was read; the README links
  KDE's rule for its logo.
- README: Kiki (Krita) moves from "possible later" to "not included", with the reasons.
- The generator uses the character rig of bentwire 0.20.3, and CI checks the pack with
  the released bentwire 0.20.3. No `.bwc` changes by that.

## [2027.01.0] - 2027-01-02

Requires bentwire 0.13.0 or later; checked with bentwire 0.20.0. 8 characters; `tux` and
`tux-retro` are unchanged, and the two Konqi files differ only in the licence note.

### Changed

- Ferris and the Gopher no longer wear an eyebrow in neutral poses: the descriptions
  the rigs follow mention no eyebrows. A brow still appears where a pose raises, lowers or tilts it.
- Konqi's licence note and the README say where KDE's sentence welcoming "your own
  interpretation" stands (the section on uploading artwork to KDE's wiki page), and that
  KDE publishes a rule for its logo and none that names its mascots.
- The generator uses the character rig of bentwire 0.20.0, and CI checks the pack with
  the released bentwire 0.20.0. That alone changes no `.bwc`: each was byte-identical
  with the one written with 0.17.0.

## [2026.12.1] - 2026-12-31

Requires bentwire 0.13.0 or later; checked with bentwire 0.17.0. 8 characters; the six
earlier `.bwc` files are unchanged.

### Added

- Konqi, the KDE dragon (`konqi`, `konqi-retro`): a new drawing by code from KDE's written
  description, CC BY-SA 4.0. He wags his tail when idle and pleased, hops with a little
  roar when surprised and sleeps with his head sunk onto his scarf.
- README, "Not included": the BSD Daemon, Puffy, Slonik, Glenda, Hexley and the Mozilla
  dinosaur, each with the statement that keeps it out.
- This changelog.

### Changed

- The generator uses the character rig of bentwire 0.17.0. Every `.bwc` is unchanged: it
  regenerates all six byte-identically.
- `check.sh` loads every character of the pack in the released bentwire (before, the
  three mascots were named in the script), checks the keys and labels of `pack.toml`,
  and checks that every character has the 81 animations of bentwire's own characters.
  With `BENTWIRE_GALLERY` it also compares `gallery/` with a fresh run of bentwire's
  gallery example.
- CI checks the pack with the released bentwire 0.17.0, and every Monday with the newest
  bentwire release.

## [2026.12.0] - 2026-12-11

First release. Requires bentwire 0.13.0 or later. Ferris, Tux and the Go gopher, each
modern and retro, drawn anew by code.

[Unreleased]: https://github.com/mschabhuettl/bentwire-mascots/compare/2027.01.1...HEAD
[2027.01.1]: https://github.com/mschabhuettl/bentwire-mascots/releases/tag/2027.01.1
[2027.01.0]: https://github.com/mschabhuettl/bentwire-mascots/releases/tag/2027.01.0
[2026.12.1]: https://github.com/mschabhuettl/bentwire-mascots/releases/tag/2026.12.1
[2026.12.0]: https://github.com/mschabhuettl/bentwire-mascots/releases/tag/2026.12.0
