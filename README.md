<div align="center">

# bentwire-mascots

**Mascots of free software projects, drawn anew as characters for [bentwire](https://github.com/mschabhuettl/bentwire).**

[![Latest release](https://img.shields.io/github/v/release/mschabhuettl/bentwire-mascots)](https://github.com/mschabhuettl/bentwire-mascots/releases/latest)
[![bentwire](https://img.shields.io/badge/needs-bentwire%200.13.0-blue)](https://github.com/mschabhuettl/bentwire)
[![Licence: per character](https://img.shields.io/badge/licence-per%20character-lightgrey)](#licences)

</div>

> **Not endorsed by the projects.** These characters are fan drawings of the projects'
> mascots. The Rust project, the Linux kernel community, the Go project, KDE, the GIMP
> team and the creators of the mascots do not endorse, sponsor or support bentwire or this
> pack, and nothing here is official artwork of any of them. No wordmark of any project is
> used and no logo is reproduced. One character needs a word on that: GIMP calls Wilber
> its logo and its mascot, and welcomes versions of one's own as long as nobody pretends
> to be the GIMP team. The Wilber here is a whole figure of our own, drawn without looking
> at GIMP's logo; it is not that logo, not by the GIMP team and not endorsed by it.
> If you speak for one of the projects or creators and want a character changed or
> removed, please [open an issue](https://github.com/mschabhuettl/bentwire-mascots/issues).

The `mascots` character pack for [bentwire](https://github.com/mschabhuettl/bentwire):
five mascots, each in a modern (anti-aliased) and a retro (16 colours, hard edges)
version, with the full bentwire animation set, a talking mouth and sounds. Every character
is a new drawing made by code: a vector rig in `src/<id>/` draws every pose, and
`cargo run --release` writes the `.bwc` files. No existing picture of a mascot was copied,
traced or used as a template; the rigs follow a written description of each character.
For Wilber GIMP gives only a few features in words; the rest of that figure is invented
(see [LICENSES/wilber.txt](LICENSES/wilber.txt)).

## Contents

- [Gallery](#gallery)
- [Animations](#animations)
- [Licences](#licences)
- [Not included](#not-included)
- [Install](#install)
- [Regenerate](#regenerate)

## Gallery

Every character in its rest pose, at 1x (shown scaled to one height). The images and this
table are made from the `.bwc` files by bentwire's `scripts/gallery.sh` (with
`BENTWIRE_CLASSICS` pointing here) and are reproducible byte for byte.

<!-- gallery:start -->
<table>
<tr>
<td align="center" valign="bottom"><img src="gallery/ferris.png" height="100" alt="Ferris (Rust mascot)"><br><b>Ferris</b><br><code>ferris</code><br><sub>agent, Rust mascot</sub></td>
<td align="center" valign="bottom"><img src="gallery/ferris-retro.png" height="100" alt="Ferris (Rust mascot, retro)"><br><b>Ferris</b><br><code>ferris-retro</code><br><sub>agent, Rust mascot (retro)</sub></td>
<td align="center" valign="bottom"><img src="gallery/tux.png" height="100" alt="Tux (Linux mascot)"><br><b>Tux</b><br><code>tux</code><br><sub>agent, Linux mascot</sub></td>
<td align="center" valign="bottom"><img src="gallery/tux-retro.png" height="100" alt="Tux (Linux mascot, retro)"><br><b>Tux</b><br><code>tux-retro</code><br><sub>agent, Linux mascot (retro)</sub></td>
<td align="center" valign="bottom"><img src="gallery/gopher.png" height="100" alt="Gopher (Go mascot)"><br><b>Gopher</b><br><code>gopher</code><br><sub>agent, Go mascot</sub></td>
</tr>
<tr>
<td align="center" valign="bottom"><img src="gallery/gopher-retro.png" height="100" alt="Gopher (Go mascot, retro)"><br><b>Gopher</b><br><code>gopher-retro</code><br><sub>agent, Go mascot (retro)</sub></td>
<td align="center" valign="bottom"><img src="gallery/konqi.png" height="100" alt="Konqi (KDE mascot)"><br><b>Konqi</b><br><code>konqi</code><br><sub>agent, KDE mascot</sub></td>
<td align="center" valign="bottom"><img src="gallery/konqi-retro.png" height="100" alt="Konqi (KDE mascot, retro)"><br><b>Konqi</b><br><code>konqi-retro</code><br><sub>agent, KDE mascot (retro)</sub></td>
<td align="center" valign="bottom"><img src="gallery/wilber.png" height="100" alt="Wilber (GIMP mascot)"><br><b>Wilber</b><br><code>wilber</code><br><sub>agent, GIMP mascot</sub></td>
<td align="center" valign="bottom"><img src="gallery/wilber-retro.png" height="100" alt="Wilber (GIMP mascot, retro)"><br><b>Wilber</b><br><code>wilber-retro</code><br><sub>agent, GIMP mascot (retro)</sub></td>
</tr>
</table>
<!-- gallery:end -->

## Animations

Every character has the 81 animations of bentwire's own characters, under the same names
(`bentwire animations` lists them; `bentwire play Greeting` plays one), and a talking
mouth. `./check.sh` compares the names with those of the installed bentwire. On top of
that table each mascot moves in its own way:

| Mascot | Its own touches |
|---|---|
| Ferris | snaps its claws on `Alert`, scuttles for the moves and as `Idle1_3`, hops with snapping claws in `Idle2_2`, droops for `Sad`, sleeps with its claws on the ground |
| Tux | waddles in `Idle1_3`, slides on his belly for `MoveLeft` and `MoveRight`, flaps when `Surprised`, squawks on `Alert` and `GetAttention`, sleeps with his head tucked down |
| Gopher | pops out of a burrow for `Show` and dives back for `Hide`, ducks in and peeks out in `Idle1_3`, sniffs in `Idle1_4`, pricks its ears when listening or surprised, sleeps half in its burrow |
| Konqi | wags his tail in `Idle1_3` and when `Pleased`, hops when `Surprised`, roars on `Alert` and `GetAttention`, sleeps with his head sunk onto his scarf |
| Wilber | wiggles his ears in `Idle1_3` and when `Pleased` or congratulating, hops with a yip when `Surprised`, yips on `Alert` and `GetAttention`, sleeps with his ears out and down |

## Licences

Each character has its own licence; its `LICENSE` file (also in [LICENSES/](LICENSES))
holds the credit and the full licence text. The generator code (`src/`, scripts) is
[MIT](LICENSE), except `src/konqi/` and `src/wilber/`: those rigs are the descriptions of
share-alike drawings and are under [CC BY-SA 4.0](LICENSES/CC-BY-SA-4.0.txt) like the
drawings. The research behind this table read each project's and creator's own statements
(fetched 2026-12-10; Konqi 2026-12-31; Wilber 2027-01-01); the Sources column links them.

| Character | Creator of the mascot | Terms of the mascot | This pack's drawing | Credit | Sources |
|---|---|---|---|---|---|
| **Ferris** (`ferris`) | Karen Rustad Tölva | Dedicated to the public domain (CC0 1.0) | [CC0 1.0](LICENSES/ferris.txt) | Ferris the Rustacean by Karen Rustad Tölva (courtesy) | [rustacean.net](https://rustacean.net/); [Rust trademark policy](https://rustfoundation.org/policy/rust-trademark-policy/) (covers "Rust", "Cargo" and the logos, not Ferris) |
| **Tux** (`tux`) | Larry Ewing, with The GIMP (1996) | "Permission to use and/or modify this image is granted provided you acknowledge me lewing@isc.tamu.edu and The GIMP if someone asks." | [CC0 1.0 for our own work, with the acknowledgement](LICENSES/tux.txt) | Tux was originally drawn by Larry Ewing (lewing@isc.tamu.edu) using The GIMP | [Ewing's page (archived 2024-01-12)](https://web.archive.org/web/20240112082933/https://isc.tamu.edu/~lewing/linux/); [kernel COPYING-logo](https://kernel.org/doc/Documentation/images/COPYING-logo); [The Linux Foundation on the Linux mark and Tux](https://www.linuxfoundation.org/legal/the-linux-mark) |
| **Gopher** (`gopher`) | Renee French | The design is licensed CC BY 4.0 | [CC BY 4.0, changed (redrawn, animated)](LICENSES/gopher.txt) | The Go gopher was designed by Renee French (CC BY 4.0) | [go.dev/brand](https://go.dev/brand); [go.dev/blog/gopher](https://go.dev/blog/gopher); [golang/website doc/gopher/README](https://raw.githubusercontent.com/golang/website/master/_content/doc/gopher/README) |
| **Konqi** (`konqi`) | Stefan Spatz (1999); current design by Tyson Tan | "Licensed under Creative Commons BY-SA, GFDL and LGPL"; "We welcome your own interpretation of the KDE Dragons. There is no limit on art style" | [CC BY-SA 4.0, changed (redrawn, animated)](LICENSES/konqi.txt) | Konqi was designed by Tyson Tan for KDE (CC BY-SA) | [KDE's mascots page](https://community.kde.org/Promo/Material/Mascots); [KDE's description of Konqi](https://community.kde.org/Konqi) |
| **Wilber** (`wilber`) | Tuomas Kuosmanen (1997); current version by Aryeom Han | "we welcome anyone else to make their own version of Wilber (the name of our logo/mascot) [...] (our logo is CC by-sa 4.0)"; "we ask of people not to pretend to be the GIMP team if you are not" | [CC BY-SA 4.0, a version of our own](LICENSES/wilber.txt) | Wilber, the GIMP mascot, was created by Tuomas Kuosmanen; current version by Aryeom Han with the GIMP team (CC BY-SA 4.0) | [GIMP's logo guidelines](https://gitlab.gnome.org/GNOME/gimp-data/-/blob/d951065324959c490a10398678be640c33fd5a2f/images/logo/README.md); [gimp.org on reusing its images](https://www.gimp.org/about/linking.html) |

For Konqi, several things are not established. KDE's sentence welcoming "your own
interpretation" stands in the section of its wiki page on uploading artwork to that
page, which asks for CC BY-SA, GFDL and LGPL together; it is not a general policy on fan
art, and this pack rests on the CC BY-SA licence of the artworks. KDE publishes a rule
for its logo ([clipart page](https://kde.org/stuff/clipart/): "can be used freely as
long as it is not used to refer to projects other than KDE itself") and none that names
its mascots. KDE's page names no version of CC BY-SA;
this pack uses 4.0, which the KDE community wiki states for its own content. No statement
by KDE or Tyson Tan against drawings made with AI assistance was found (KDE's mascot
pages, tysontan.com, and KDE's discussion of an AI policy, which had adopted none by
September 2026); his Chinese site tai3.cn could not be reached and is unchecked. And
nobody at KDE was asked.

For Wilber: GIMP publishes no description of a whole figure, so only the features its
logo guidelines name are taken over (the grey-brown face, the eyes, the black nose, the
brush, the smile) and the body, ears, limbs and the place of the brush are invented.
GIMP's page on selling GIMP still names CC BY-SA 3.0 for an earlier Wilber; the current
version is under 4.0. No rule by GIMP that names Wilber as a trademark was found, no
trademark register was searched, and nobody at GIMP was asked. GIMP accepts no
AI-generated contributions ("a strict no-genAI rule (be it for code, images, text…)")
and says "We do not control what you do elsewhere"
([developer pages](https://developer.gimp.org/core/maintainer/giving-developer-right/),
read 2027-01-02). This figure is code written with AI assistance; it is not offered to
GIMP and must not be submitted there.

The names Rust, Linux, Go, KDE and GIMP appear only to say whose mascot a character is; the pack
and its characters are not named after the projects.

Built with AI assistance. Contains no AI: the drawings are code written with AI help, and
the characters run without any AI.

## Not included

Mascots checked and left out, and why (same research; fetched 2026-12-10, the BSD
Daemon, Puffy, Slonik, Glenda, Hexley and the Mozilla dinosaur 2026-12-31):

**Would need permission** (not asked; nobody was contacted for this pack):

- **Geeko** (openSUSE chameleon): a registered trademark of SUSE LLC that covers "the
  Geeko and the logotype"; other uses are reserved
  ([openSUSE trademark guidelines](https://en.opensuse.org/openSUSE:Trademark_guidelines)).
  It would need permission from the openSUSE Board.
- **GNU head**: the artwork is free (GFDL, Free Art, CC BY-SA), but the FSF calls it a
  trademark of the GNU Project; other uses go through licensing@fsf.org
  ([gnu.org](https://www.gnu.org/graphics/heckert_gnu.html)).

- **BSD Daemon** (Beastie): copyright Marshall Kirk McKusick, who allows "personal use
  within the bounds of good taste"; other uses need his permission
  ([his statement](https://www.mckusick.com/beastie/mainpage/copyright.html)).
- **Puffy** (OpenBSD): "anyone be able to use these images to represent OpenBSD in a
  positive light -- but do not make profit from them"; the page grants use of the
  images, not changed drawings
  ([archived 2017-12-22](https://web.archive.org/web/20171222160302/https://www.openbsd.org/art1.html)).
- **Slonik** (PostgreSQL elephant): a registered trademark; "The marks should not be
  modified in any way without prior approval"
  ([PostgreSQL trademark policy](https://www.postgresql.org/about/policies/trademarks/)).
- **Glenda** (Plan 9 bunny): "Feel free to use these images to make t-shirts and other
  paraphernalia"; the page says nothing about changed drawings
  ([9p.io](https://9p.io/plan9/glenda.html)).
- **Hexley** (Darwin platypus): "I would prefer that the original designs be the ones
  that you use" ([hexley.com](http://www.hexley.com/license.html)).
- **Mozilla dinosaur**: "Mozilla Dino" is on Mozilla's
  [trademark list](https://www.mozilla.org/en-US/foundation/trademarks/list/).

**Excluded:**

- **Xenia** (the Linux fox): the only statement from the creator's side (1996) reads
  "all rights reserved. Freely distributable with anything having to do with Linux"; it
  does not allow changes. Later fan sites mark it CC0 but cite no statement by Alan
  Mackey ([1997 archive](https://web.archive.org/web/19970517213342/http://www.early.com/~emackey/linux/)).
- **Pepper and Carrot**: David Revoy prohibits AI derivations of his characters since
  2026-10-08 ([his notice](https://www.davidrevoy.com/article1178/license-update-ai-derivation-prohibited-on-all-my-art-lore-stories-and-comics));
  these rigs are written with AI assistance.
- **Duke** (Java): said to be BSD-licensed since 2006, but Oracle's own Duke repository
  carries no licence text or copyright line, and Duke's trademark status is unclear
  ([openjdk/duke](https://github.com/openjdk/duke)). Unsure, so left out.
- **Kiki** (Krita): the artwork is free ("dual-licensed under GNU GPL and Creative
  Commons BY-SA") and Krita invites fan art "on social media"
  ([mascot page](https://krita.org/en/about/mascot/)). But her designer writes that
  "Krita’s logo and mascot are Krita’s trademarks" and that the Krita Foundation owns Kiki
  ([forum, 2022](https://krita-artists.org/t/terms-of-use-for-the-krita-logo/46157)),
  and the project keeps AI-made work out of its own spaces: "the Krita team doesn’t
  support AI in its current state"
  ([forum, 2023](https://krita-artists.org/t/change-in-policy-for-topics-related-to-generative-ai-tools-on-krita-artists/75230)),
  "No AI use whatsoever" in its call for artwork
  ([2025](https://krita-artists.org/t/call-for-artwork-for-banners-and-icons/152426)).
  None of this forbids a fan drawing elsewhere; these rigs are written with AI
  assistance, so Kiki is left out (read 2027-01-01 and 2027-01-02).

**Possible later** (share-alike, allowed with CC BY-SA 4.0 for the character; not drawn
yet): Katie and Kori (KDE, the same terms as Konqi), Kate the Cyber Woodpecker (Kate
editor).

## Install

```sh
bentwire characters install mascots
```

This needs bentwire 0.13.0 or later. It downloads the latest release, checks its SHA-256
and unpacks it into `~/.local/share/bentwire/characters/mascots`. A running `bentwired`
finds the characters at once; `bentwire select ferris` switches. Run the command again to
update; delete that folder to remove the pack.

## Regenerate

```sh
cargo run --release              # writes <id>.bwc for every character, here
cargo run --release -- --folders DIR   # character folders instead, to look at the sheets
```

The output is byte-identical on every run; `./check.sh --regenerate` (and CI) checks it
against the committed files, together with the licence files, the README tables, the
sounds and a load of every character in the released bentwire. The rigs use the
character rig of `bentwire-convert` (the same as bentwire's own characters), pinned to a
bentwire release in `Cargo.toml`.

A release is a tag `YYYY.MM.N` with two assets: `bentwire-mascots-<tag>.tar.gz`
(`git archive --prefix=mascots/ <tag> | gzip -n`) and `sha256sums.txt`.
