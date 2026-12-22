<p align="center">
  <img src="usr/share/icons/hicolor/scalable/apps/org.communitybig.bigblocks.svg" alt="Big Blocks icon" width="128" height="128">
</p>

<h1 align="center">Big Blocks</h1>

<p align="center">
  <strong>The falling-block puzzle where every piece is a Linux distribution.</strong>
</p>

<p align="center">
  <a href="https://github.com/big-comm/bigblocks/releases"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fbig-comm%2Fbigblocks%2Fmain%2FCargo.toml&query=%24.package.version&label=version&color=blue" alt="Version"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Rust-2024-B7410E.svg?logo=rust&logoColor=white" alt="Rust 2024">
  <img src="https://img.shields.io/badge/GTK-4%20%2B%20libadwaita-4A86CF.svg?logo=gtk&logoColor=white" alt="GTK 4 and libadwaita">
  <img src="https://img.shields.io/badge/languages-30-orange.svg" alt="30 languages">
  <a href="https://communitybig.org"><img src="https://img.shields.io/badge/BigCommunity-platform-blue.svg" alt="BigCommunity"></a>
</p>

<p align="center">
  <a href="#how-to-play">How to play</a> •
  <a href="#powers">Powers</a> •
  <a href="#scoring">Scoring</a> •
  <a href="#installation">Installation</a> •
  <a href="#building-from-source">Building</a> •
  <a href="#contributing">Contributing</a>
</p>

<p align="center">
  <img src="docs/screenshots/start.png" alt="Start page with the seven pieces and the keys" width="49%">
  <img src="docs/screenshots/game.png" alt="A game in progress: a cleared line triggers the powers of Mint and Debian" width="49%">
</p>

Stack Ubuntu, Debian, Fedora, Arch, Mint, openSUSE and BigLinux, complete rows and chain combos. Every distribution has a power of its own, and the **BigLinux cross**, the piece with a fifth block, blows up whatever surrounds the line it completes.

## Features

- **Seven pieces**, each with the color and the initial of its distribution. The five-block BigLinux cross is the rare one, and explodes when it completes a line.
- **Distribution powers**, from Debian's stability to Arch's rolling release.
- **Kernel Panic** rows that push the board up, and pay well when cleared.
- **A Daily Challenge** that deals the same pieces to everyone.
- **Ten achievements**, for those who read man pages.
- **Sound effects and music**, which M silences.
- **BigLinux Power**, a charge that empties the three bottom rows.
- **Hold and next piece**, with a preview of where the falling piece will land.
- **Combos, perfect clears and levels** that speed the game up.
- **Top 5 scores**, kept between games.
- **A picture of your game**, ready to copy and paste in a chat when it ends.
- **Native and light**: Rust, GTK 4 and libadwaita, in 30 languages.

<p align="center">
  <img src="docs/screenshots/powers.png" alt="The power of each distribution" width="49%">
  <img src="docs/screenshots/achievements.png" alt="The ten achievements, six of them earned" width="49%">
</p>

## How to play

| Key | Action |
|:---:|--------|
| <kbd>←</kbd> <kbd>→</kbd> | Move the piece |
| <kbd>↑</kbd> or <kbd>Z</kbd> | Rotate it clockwise |
| <kbd>↓</kbd> | Soft drop |
| <kbd>Space</kbd> | Hard drop, or the BigLinux Power when it is charged |
| <kbd>C</kbd> | Hold the piece, once per piece |
| <kbd>P</kbd> | Pause and continue |
| <kbd>D</kbd> | Daily Challenge, from the start page |
| <kbd>T</kbd> | Top scores |
| <kbd>M</kbd> | Sound on or off |
| <kbd>Enter</kbd> | Start, or play again |
| <kbd>Esc</kbd> | Exit, or go back to the start page after a game |

## Powers

A line with four or more blocks of one distribution triggers its power.

| Distribution | Power | What it does |
|--------------|-------|--------------|
| Ubuntu | LTS | The combo survives one piece that clears nothing |
| Debian | Stability | Pieces fall at half speed for 10 seconds |
| Fedora | Bleeding Edge | The next lines are worth double |
| Arch | Rolling Release | Swaps the next piece for another |
| Mint | Fresh Mint | The bottom row goes away |
| openSUSE | Chameleon | The next piece turns into the BigLinux cross |

## Scoring

| Move | Points |
|------|--------|
| 1, 2, 3 or 4 lines at once | 100, 300, 500 or 800 × level |
| Combo | +50% for each clear in a row before this one |
| Perfect clear (empty board) | 1000 × level |
| BigLinux Power | 500 × level |
| Kernel Panic row | 500 × level |
| Block blown up by the BigLinux cross | 10 × level |
| Soft drop, hard drop | 1 or 2 for each row |

Every 10 lines raise the level, and each level makes the pieces fall faster. Each line charges 15% of the BigLinux Power.

## Installation

On BigCommunity:

```bash
sudo pacman -S bigblocks
```

<details>
<summary><strong>Other Arch-based distributions</strong></summary>

1. Add the BigCommunity repository to `/etc/pacman.conf`:

   ```ini
   [community-stable]
   SigLevel = PackageRequired
   Server = https://repo.communitybig.org/$repo/$arch
   ```

2. Import its key:

   ```bash
   sudo pacman-key --recv-keys 1EA0CEEEB09B44A3
   sudo pacman-key --lsign-key 1EA0CEEEB09B44A3
   ```

3. Update the system and install the game:

   ```bash
   sudo pacman -Syu bigblocks
   ```

</details>

It needs GTK 4.24 and libadwaita 1.10 or newer. The top scores are in `~/.local/share/bigblocks/top-scores`, and those of the earlier Qt version are carried over.

## Building from source

```bash
sudo pacman -S --needed base-devel git rust gtk4 libadwaita libpulse
git clone https://github.com/big-comm/bigblocks.git
cd bigblocks
cargo run --release
```

The game runs in English this way: the package is what installs the translations.

## Contributing

Bug reports, new ideas and translations are welcome in the [issues](https://github.com/big-comm/bigblocks/issues).

- **Code:** run `cargo fmt`, `cargo clippy --all-targets` and `cargo test` before opening a pull request.
- **Translations:** the catalogs are the `locale/*.po` files. After changing a text in the code, run `locale/update.sh` to bring them up to date.

## License

[MIT](LICENSE), by [BigCommunity](https://communitybig.org).
