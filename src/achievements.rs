//! What a player can be proud of beyond the score.

use crate::game::Game;
use crate::translation::tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Achievement {
    HelloWorld,
    ArchByTheWay,
    KillNine,
    Rebooted,
    YesHead,
    SudoAgain,
    RemoveAll,
    Uptime,
    DistroHopper,
    CronJob,
}

impl Achievement {
    pub const ALL: [Self; 10] = [
        Self::HelloWorld,
        Self::ArchByTheWay,
        Self::KillNine,
        Self::Rebooted,
        Self::YesHead,
        Self::SudoAgain,
        Self::RemoveAll,
        Self::Uptime,
        Self::DistroHopper,
        Self::CronJob,
    ];

    /// The name in the saved file.
    pub fn key(self) -> &'static str {
        match self {
            Self::HelloWorld => "hello-world",
            Self::ArchByTheWay => "arch-btw",
            Self::KillNine => "kill-9",
            Self::Rebooted => "rebooted",
            Self::YesHead => "yes-head",
            Self::SudoAgain => "sudo-again",
            Self::RemoveAll => "rm-rf",
            Self::Uptime => "uptime",
            Self::DistroHopper => "distro-hopper",
            Self::CronJob => "cron-job",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::HelloWorld => "Hello, World!",
            Self::ArchByTheWay => "I use Arch, btw",
            Self::KillNine => "kill -9",
            Self::Rebooted => "sudo reboot",
            Self::YesHead => "yes | head -5",
            Self::SudoAgain => "sudo !!",
            Self::RemoveAll => "rm -rf /",
            Self::Uptime => "uptime",
            Self::DistroHopper => "Distro Hopper",
            Self::CronJob => "@daily",
        }
    }

    pub fn description(self) -> String {
        match self {
            Self::HelloWorld => tr("Clear a line"),
            Self::ArchByTheWay => tr("Clear four lines at once with the Arch piece"),
            Self::KillNine => tr("Blow blocks up with the BigLinux cross"),
            Self::Rebooted => tr("Clear a Kernel Panic row"),
            Self::YesHead => tr("Reach a x5 combo"),
            Self::SudoAgain => tr("Use the BigLinux Power twice in one game"),
            Self::RemoveAll => tr("Empty the whole board"),
            Self::Uptime => tr("Reach level 5"),
            Self::DistroHopper => tr("Trigger the power of all six distributions in one game"),
            Self::CronJob => tr("Finish a Daily Challenge"),
        }
    }

    /// Whether the game so far earns it. `daily` is a Daily Challenge.
    pub fn is_earned(self, game: &Game, daily: bool) -> bool {
        match self {
            Self::HelloWorld => game.lines > 0,
            Self::ArchByTheWay => game.arch_four,
            Self::KillNine => game.blasts > 0,
            Self::Rebooted => game.solved_panics > 0,
            Self::YesHead => game.max_combo >= 5,
            Self::SudoAgain => game.power_uses >= 2,
            Self::RemoveAll => game.perfect_clears > 0,
            Self::Uptime => game.level >= 5,
            Self::DistroHopper => game.has_seen_every_power(),
            Self::CronJob => daily && game.is_over(),
        }
    }
}
