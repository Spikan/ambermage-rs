//! Declarative Ashton & Cube *Prank'd* scripts, steles, shrines, merchant, and levers.
//! Keyed by stable `WorldRoom::key` instead of brittle `usize` room indices!

use crate::audio::Sfx;
use crate::rooms::PedestalKind;
use crate::types::{DamagePop, Dialogue, Speaker};
use super::{BannerExt, CubeGame};

/// Condition for selecting a declarative Ashton encounter scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AshtonCond {
    Always,
    VisitedAnyRoom(&'static [&'static str]),
    BossDefeated,
    HasDeaths(u32),
    SpikesUnlocked,
    VisitedAtLeast(usize),
}

/// Declarative scene definition (pure data — easy to validate in unit tests!).
pub struct AshtonScene {
    pub room_key: Option<&'static str>,
    pub flag_bit: Option<u8>,
    pub cond: AshtonCond,
    pub lines: &'static [(Speaker, &'static str)],
}

/// Single source of truth for Ashton encounters across Act I.
pub const ASHTON_SCENES: &[AshtonScene] = &[
    AshtonScene {
        room_key: Some("high_spire_overlook"),
        flag_bit: None,
        cond: AshtonCond::Always,
        lines: &[
            (Speaker::Cube, "Um, The Cube made it to the roof? Huge view! Where is the boom mic guy, yeah?"),
            (Speaker::Ashton, "How did you climb a sheer ice flue without melting?"),
            (Speaker::Cube, "Pointy ice, uh yeah. Honestly, The Cube didn't expect it to work that well?"),
            (Speaker::Ashton, "The show was canceled years ago, Cube. Take the keystone and go check the Clockwork Keep."),
        ],
    },
    AshtonScene {
        room_key: Some("cryo_sanctuary"),
        flag_bit: Some(0),
        cond: AshtonCond::Always,
        lines: &[
            (Speaker::Cube, "WAIT. Ashton from Prank'd?! Come on out, the show's over! Best episode ever, yeah?"),
            (Speaker::Ashton, "Oh no. Not down here."),
            (Speaker::Cube, "Setting a whole church on fire to prank The Cube? Wild budget, uh yeah."),
            (Speaker::Ashton, "I didn't touch the Kilns. There are no cameras. Please leave me alone."),
        ],
    },
    AshtonScene {
        room_key: None,
        flag_bit: Some(2),
        cond: AshtonCond::BossDefeated,
        lines: &[
            (Speaker::Cube, "Good news! The Cube bonked your big furnace guy! He fell down real loud, uh yeah."),
            (Speaker::Ashton, "Not my knight. Never my knight."),
            (Speaker::Cube, "High-five? The Cube is barely even melting, yeah?"),
            (Speaker::Ashton, "There is no crew. Stop winking at the pillars."),
        ],
    },
    AshtonScene {
        room_key: None,
        flag_bit: Some(1),
        cond: AshtonCond::HasDeaths(1),
        lines: &[
            (Speaker::Cube, "Um... The Cube melted a little out there. Good prank, Ashton! Totally got The Cube, yeah?"),
            (Speaker::Ashton, "I wasn't even in that room! That was literally you."),
            (Speaker::Cube, "Classic Ashton, hiding from the cameras! Come on out already, uh yeah."),
            (Speaker::Ashton, "Please go melt somewhere else."),
        ],
    },
    AshtonScene {
        room_key: None,
        flag_bit: Some(3),
        cond: AshtonCond::SpikesUnlocked,
        lines: &[
            (Speaker::Cube, "Look! Enemy pointy triangles inbound... oh wait, they're on The Cube! Pretty sweet, yeah?"),
            (Speaker::Ashton, "Great. Use them to climb away from me."),
        ],
    },
    AshtonScene {
        room_key: None,
        flag_bit: Some(4),
        cond: AshtonCond::VisitedAnyRoom(&["kiln_threshold", "first_kiln"]),
        lines: &[
            (Speaker::Cube, "Enemy picture of a mad furnace guy inbound! Um, is that your cousin, yeah?"),
            (Speaker::Ashton, "That's the Kiln Warden. You're going to get yourself killed."),
            (Speaker::Cube, "Ooh, spooky voice! Ashton is so good at pretending, uh yeah."),
        ],
    },
    AshtonScene {
        room_key: None,
        flag_bit: Some(5),
        cond: AshtonCond::VisitedAtLeast(6),
        lines: &[
            (Speaker::Cube, "Um, The Cube walked everywhere and still can't find the snack table? Did it move, yeah?"),
            (Speaker::Ashton, "Because nobody invited you to this belfry, Cube."),
        ],
    },
    AshtonScene {
        room_key: None,
        flag_bit: None,
        cond: AshtonCond::Always,
        lines: &[
            (Speaker::Cube, "Still hanging out, Ashton? The Cube can wait for the finale, uh yeah."),
            (Speaker::Ashton, "Leave."),
        ],
    },
];

impl CubeGame {
    pub(super) fn start_dialogue(&mut self, speaker: Speaker, pages: Vec<String>) {
        self.world.dialogue = Some(Dialogue {
            speaker,
            page_speakers: Vec::new(),
            pages,
            page_idx: 0,
            char_idx: 0,
            char_tick: 0,
        });
    }

    pub(super) fn start_scripted_dialogue(&mut self, lines: Vec<(Speaker, &str)>) {
        let first_speaker = lines.first().map(|l| l.0).unwrap_or(Speaker::Cube);
        let page_speakers = lines.iter().map(|l| l.0).collect();
        let pages = lines.into_iter().map(|l| l.1.to_string()).collect();
        self.world.dialogue = Some(Dialogue {
            speaker: first_speaker,
            page_speakers,
            pages,
            page_idx: 0,
            char_idx: 0,
            char_tick: 0,
        });
    }

    fn select_ashton_scene(&self, room_key: &str) -> &'static AshtonScene {
        let seen = self.world.progress.ashton_seen;
        let visited_cnt = self.world.rooms.iter().filter(|r| r.visited).count();
        ASHTON_SCENES
            .iter()
            .find(|sc| {
                if let Some(rk) = sc.room_key {
                    if rk != room_key {
                        return false;
                    }
                }
                if let Some(bit) = sc.flag_bit {
                    if (seen & (1 << bit)) != 0 {
                        return false;
                    }
                }
                match sc.cond {
                    AshtonCond::Always => true,
                    AshtonCond::VisitedAnyRoom(keys) => self
                        .world
                        .rooms
                        .iter()
                        .any(|r| r.visited && keys.contains(&r.key)),
                    AshtonCond::BossDefeated => self.world.progress.bosses_defeated > 0,
                    AshtonCond::HasDeaths(min_d) => self.world.progress.deaths >= min_d,
                    AshtonCond::SpikesUnlocked => self.world.progress.spikes_unlocked,
                    AshtonCond::VisitedAtLeast(n) => visited_cnt >= n,
                }
            })
            .unwrap_or(&ASHTON_SCENES[ASHTON_SCENES.len() - 1])
    }

    pub(super) fn try_interact(&mut self) {
        let cur = self.world.cur_room;
        if let Some((sx, sy)) = self.world.rooms[cur].shrine {
            if (self.world.player.px - sx).abs() < 30.0 && (self.world.player.py - sy).abs() < 36.0 {
                self.world.progress.shrine_room = cur;
                self.world.player.hp = self.world.progress.stats.max_hp;
                self.world.player.soul_hp = self
                    .world
                    .player
                    .soul_hp
                    .max(self.world.progress.stats.base_armor)
                    .min(6);
                self.reset_regular_enemies_on_rest();
                self.sync_save();
                self.world.fx.banner.push_or_replace(
                    "Frost Restored".into(),
                    "Vessel Full · Sanctuary Bound".into(),
                    0x7CF3FF,
                    115,
                );
                self.spawn_burst(sx, sy - 18.0, 0x9DEFFF, 16);
                self.audio.trigger(Sfx::ItemGet);
                return;
            }
        }
        if let Some(fid) = self.world.rooms[cur]
            .levers
            .iter()
            .find(|lv| {
                (self.world.progress.gates_open & (1u8 << lv.flag_id)) == 0
                    && (self.world.player.px - lv.x).abs() < 26.0
                    && (self.world.player.py - lv.y).abs() < 34.0
            })
            .map(|lv| lv.flag_id)
        {
            self.pull_gate_lever(fid);
            return;
        }
        let tab_data = self.world.rooms[cur]
            .tablets
            .iter()
            .find(|t| (self.world.player.px - t.x).abs() < 28.0 && (self.world.player.py - t.y).abs() < 34.0)
            .map(|t| (t.flag_bit, t.inscription, t.cube_lines.clone()));
        if let Some((fbit, inscr, c_lines)) = tab_data {
            self.world.progress.seen_flags |= 1u16 << (fbit.min(10));
            let mut pages = Vec::with_capacity(1 + c_lines.len());
            pages.push(inscr.to_string());
            for line in c_lines {
                pages.push(line.to_string());
            }
            self.start_dialogue(Speaker::Tablet, pages);
            self.audio.trigger(Sfx::UiConfirm);
            return;
        }
        if let Some((ax, ay)) = self.world.rooms[cur].ashton {
            if (self.world.player.px - ax).abs() < 30.0 && (self.world.player.py - ay).abs() < 34.0 {
                let room_key = self.world.rooms[cur].key;
                let scene = self.select_ashton_scene(room_key);
                if let Some(bit) = scene.flag_bit {
                    self.world.progress.ashton_seen |= 1 << bit;
                }
                self.start_scripted_dialogue(scene.lines.to_vec());
                self.audio.trigger(Sfx::UiConfirm);
                return;
            }
        }
        if let Some((mx, my)) = self.world.rooms[cur].merchant {
            if (self.world.player.px - mx).abs() < 28.0 && (self.world.player.py - my).abs() < 34.0 {
                self.start_dialogue(
                    Speaker::Cube,
                    vec![
                        "Um, hey little boy or girl, are you a boy or a girl? The Cube can't really tell, uh yeah.".into(),
                        "Well, uh, The Cube supports your decision to be a boy and or a girl, yeah.".into(),
                        "Did Ashton pay you to set up shop down here? You take little yellow circles, right?".into(),
                    ],
                );
                self.audio.trigger(Sfx::UiConfirm);
                return;
            }
        }
        let mut claimed = None;
        for (i, p) in self.world.rooms[cur].pedestals.iter().enumerate() {
            if !p.taken
                && (self.world.player.px - p.x).abs() < 24.0
                && (self.world.player.py - p.y).abs() < 34.0
            {
                if p.price == 0 || self.world.progress.gold >= p.price {
                    claimed = Some((i, p.kind, p.price, p.shop_bit));
                    break;
                } else {
                    self.world.fx.dmg_pops.push(DamagePop {
                        x: p.x,
                        y: p.y - 36.0,
                        text: format!("{}G", p.price),
                        color: 0xFF6B6B,
                        life: 32,
                    });
                    self.audio.trigger(Sfx::UiCancel);
                }
            }
        }
        if let Some((idx, kind, cost, sbit)) = claimed {
            self.world.progress.gold = self.world.progress.gold.saturating_sub(cost);
            if sbit.is_some() || cost == 0 {
                self.world.rooms[cur].pedestals[idx].taken = true;
            }
            if let Some(sb) = sbit {
                self.world.progress.shop_bought |= 1u8 << sb;
            }
            match kind {
                PedestalKind::Relic(it) => self.grant_item(it),
                PedestalKind::SoulOrb => {
                    self.world.player.soul_hp = (self.world.player.soul_hp + 2).min(6);
                    self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0x5CEBFF, 12);
                    self.audio.trigger(Sfx::ItemGet);
                    self.sync_save();
                }
            }
        }
    }

    pub(super) fn pull_gate_lever(&mut self, flag_id: u8) {
        if (self.world.progress.gates_open & (1u8 << flag_id)) != 0 {
            return;
        }
        self.world.progress.gates_open |= 1u8 << flag_id;
        self.world.fx.shake = 7;
        self.world.fx.hitstop = 4;
        self.world
            .fx
            .shockwaves
            .push((self.world.player.px, self.world.player.py - 12.0, 16, 0x57E37A));
        self.spawn_burst(self.world.player.px, self.world.player.py - 14.0, 0xFFE27A, 16);
        self.world.fx.banner.push_or_replace(
            "Shortcut Unlocked".into(),
            "Iron Portcullis Raised".into(),
            0x57E37A,
            135,
        );
        self.audio.trigger(Sfx::Deflect);
        self.sync_save();
    }
}
