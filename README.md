# Big Blocks

<p align="center">
  <img src="https://github.com/big-comm/bigblocks/blob/main/usr/share/icons/hicolor/scalable/apps/org.communitybig.bigblocks.svg" alt="Big Blocks Logo" width="128" height="128">
</p>

<p align="center">
  <strong>Linux Distribution Themed Puzzle Game</strong>
</p>

<p align="center">
  <a href="https://github.com/big-comm/bigblocks/releases"><img src="https://img.shields.io/badge/Version-2.0.0-blue.svg" alt="Version"/></a>
  <a href="https://bigcommunity.com"><img src="https://img.shields.io/badge/BigCommunity-Platform-blue" alt="BigCommunity Platform"/></a>
  <a href="https://github.com/big-comm/bigblocks/blob/main/LICENSE"><img src="https://img.shields.io/badge/License-MIT-green.svg" alt="License"/></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-2024-orange.svg" alt="Rust edition"/></a>
  <a href="https://gnome.pages.gitlab.gnome.org/libadwaita/"><img src="https://img.shields.io/badge/GTK4-libadwaita-purple.svg" alt="GTK4 and libadwaita"/></a>
</p>

## Overview

Big Blocks is an innovative puzzle game that combines classic falling-block gameplay with Linux distribution themes. Each game piece represents a different Linux distro, with its own shape, color, and letter. Challenge yourself with combo chains, perfect clears, and the powerful BigLinux Super Mode!

## Features

- **7 Linux distribution themes**: Ubuntu, Debian, Fedora, Arch Linux, Linux Mint, openSUSE, and BigLinux
- **BigLinux Power System**: Charge and unleash devastating clearing power
- **Ghost piece preview** and hold functionality for strategic gameplay
- **Dynamic scoring** with combos, perfect clears, and level progression
- **Top 5 high scores** with persistent storage and comprehensive statistics
- **Smooth animations**, visual effects, and distro-themed styling

## Screenshots

> New screenshots of the GTK version will be available soon.

## Installation

### BigCommunity Distributions

If you're using a BigCommunity distribution, simply install via pacman:

```bash
sudo pacman -S bigblocks
```

### Other Arch-based Distributions

For other Arch Linux based distributions, you need to add the BigCommunity repository first:

1. Add the repository to your `/etc/pacman.conf`:

```ini
[community-stable]
SigLevel = PackageRequired
Server = https://repo.communitybig.org/$repo/$arch
```

2. Import the GPG keys:

```bash
sudo pacman-key --recv-keys 1EA0CEEEB09B44A3
sudo pacman-key --lsign-key 1EA0CEEEB09B44A3
```

3. Update package databases and install:

```bash
sudo pacman -Sy
sudo pacman -S bigblocks
```

## Game Controls

| Key | Action |
|-----|--------|
| **←/→** | Move piece left/right |
| **↓** | Soft drop (faster descent) |
| **↑/Z** | Rotate piece clockwise |
| **Space** | Hard drop / BigLinux Power (when charged) |
| **C** | Hold current piece |
| **P** | Pause/unpause game |
| **T** | View top 5 scores |
| **Enter** | Start game / Play again |
| **ESC** | Exit confirmation / Return to menu |
| **Y/N** | Answer the exit question (or the shortcut letter in your language) |

## Gameplay Mechanics

**Scoring:** Lines cleared give 100-800 × level points, with combo bonuses (50% per combo) and perfect clear bonuses (1000 × level).

**Level Progression:** Advance every 10 lines with increasing speed.

**BigLinux Power:** Charge 15% per line cleared. At 100%, press Space to clear bottom 3 rows and gain 500 × level bonus points.

## Technical Requirements

**Dependencies:** GTK 4.24+, libadwaita 1.10+

Top scores are kept in `~/.local/share/bigblocks/top-scores`. Scores from the earlier Qt version are carried over.

## Development

### Building from Source

1. Clone the repository:
```bash
git clone https://github.com/big-comm/bigblocks.git
cd bigblocks
```

2. Install dependencies:
```bash
sudo pacman -S base-devel rust gtk4 libadwaita
```

3. Run the game and its tests:
```bash
cargo run
cargo test
```

### Translations

The game speaks 30 languages. The catalogs are in `locale/`; after changing a text in the code, run `locale/update.sh` to bring them up to date. Translations show once the package is installed.

## Contributing

We welcome contributions to Big Blocks! Here's how you can help:

### Bug Reports
- Use GitHub Issues to report bugs
- Include system information and steps to reproduce
- Attach screenshots if relevant

### Feature Requests
- Suggest new Linux distributions to include
- Propose gameplay enhancements
- Suggest a language or a better translation

### Code Contributions
- Fork the repository
- Create a feature branch
- Run `cargo fmt`, `cargo clippy --all-targets` and `cargo test`
- Test thoroughly before submitting PR

## Game Statistics

Big Blocks tracks comprehensive gameplay statistics:

- **Pieces placed**: Total pieces used
- **Perfect clears**: Complete board clears
- **Maximum combo**: Highest combo achieved
- **Super mode uses**: BigLinux power activations
- **Top 5 scores**: Best historical performances

## Credits

### Development
- **BigCommunity**: Game design and development
- **GTK and libadwaita**: Application toolkit
- **Linux Community**: Inspiration for distro themes

## License

This project is licensed under the MIT. See the [LICENSE](LICENSE) file for details.

## Support

### Community Support
- **BigCommunity**: [https://communitybig.org/](https://communitybig.org/)
- **GitHub Issues**: [https://github.com/big-comm/bigblocks/issues](https://github.com/big-comm/bigblocks/issues)

### Documentation
- **gtk-rs book**: [https://gtk-rs.org/gtk4-rs/stable/latest/book/](https://gtk-rs.org/gtk4-rs/stable/latest/book/)
