//! Dialogue, reactive Ashton banter, steles, shrines, merchant, and levers.

#![allow(unused_imports)]
use crate::audio::Sfx;
use crate::font::{RENDER_SCALE, SCREEN_H, SCREEN_W, WORLD_H, WORLD_W};
use crate::items::ItemId;
use crate::rooms::{EnemyKind, PedestalKind, RoomKind, RoomTile, TILE};
use crate::types::{
    DamagePop, Dialogue, Mode, Particle, Pickup, PickupKind, Projectile, Speaker, SpikeFace,
    Transition,
};
use crate::world::DoorSide;
use super::{
    BannerExt, CubeGame, AIM_HOLD_THRESHOLD, CUBE_H, DOUBLE_TAP_WINDOW, GRAVITY, HALF_W, JUMP_VEL,
    MAX_FALL, SKATE_SPD, SLIDE_FRAMES, SLIDE_SPD, TACKLE_FRAMES, TACKLE_SPD, WALK_SPD,
};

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


    pub(super) fn try_interact(&mut self) {
        let cur = self.world.cur_room;
        if let Some((sx, sy)) = self.world.rooms[cur].shrine {
            if (self.world.player.px - sx).abs() < 30.0 && (self.world.player.py - sy).abs() < 36.0 {
                self.world.progress.shrine_room = cur;
                self.world.player.hp = self.world.progress.stats.max_hp;
                self.world.player.soul_hp = self.world.player.soul_hp.max(self.world.progress.stats.base_armor).min(6);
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
                let visited_cnt = self.world.rooms.iter().filter(|r| r.visited).count();
                let saw_kiln = self.world.rooms.get(18).map(|r| r.visited).unwrap_or(false)
                    || self.world.rooms.get(20).map(|r| r.visited).unwrap_or(false);
                let seen = self.world.progress.ashton_seen;
                let script = if cur == 24 {
                    vec![
                        (Speaker::Cube, "Top of the whole castle. Huge view. Respect, Ashton."),
                        (Speaker::Ashton, "How did you climb a sheer ice flue without dying?"),
                        (Speaker::Cube, "The Cube grabbed the walls with frost spikes. Totally locked in."),
                        (Speaker::Ashton, "Ugh. Fine. Take the keystone and go bother the Clockwork Keep."),
                    ]
                } else if cur == 4 && (seen & (1 << 0)) == 0 {
                    self.world.progress.ashton_seen |= 1 << 0;
                    vec![
                        (Speaker::Cube, "No way. Ashton? The Cube is a huge fan."),
                        (Speaker::Ashton, "Don't talk to me, Cube."),
                        (Speaker::Cube, "Turning on the Kilns to melt The Cube is a solid prank, uh, yeah?"),
                        (Speaker::Ashton, "I didn't touch the Kilns. Leave me alone."),
                    ]
                } else if self.world.progress.bosses_defeated > 0 && (seen & (1 << 2)) == 0 {
                    self.world.progress.ashton_seen |= 1 << 2;
                    vec![
                        (Speaker::Cube, "Friendly update: The Cube took out your furnace knight."),
                        (Speaker::Ashton, "Not my knight. Never my knight."),
                        (Speaker::Cube, "Tell the crew the bit is over. The Cube survived."),
                        (Speaker::Ashton, "There is no crew. Stop talking to me."),
                    ]
                } else if self.world.progress.deaths > 0 && (seen & (1 << 1)) == 0 {
                    self.world.progress.ashton_seen |= 1 << 1;
                    vec![
                        (Speaker::Cube, "Um... The Cube melted out there. Good one, Ashton."),
                        (Speaker::Ashton, "I wasn't even out there! That was literally you."),
                        (Speaker::Cube, "Classic misdirection. Putting cameras in the ash too?"),
                        (Speaker::Ashton, "Please go melt somewhere else."),
                    ]
                } else if self.world.progress.spikes_unlocked && (seen & (1 << 3)) == 0 {
                    self.world.progress.ashton_seen |= 1 << 3;
                    vec![
                        (Speaker::Cube, "Check it out. Triangular spikes now. Pretty cool, right?"),
                        (Speaker::Ashton, "Great. Now use them to climb away from me."),
                    ]
                } else if saw_kiln && (seen & (1 << 4)) == 0 {
                    self.world.progress.ashton_seen |= 1 << 4;
                    vec![
                        (Speaker::Cube, "Enemy furnace inbound down by the chains. Huge production."),
                        (Speaker::Ashton, "That's the Kiln Warden. You're going to get yourself killed."),
                        (Speaker::Cube, "The Cube appreciates the tip. Very method acting."),
                    ]
                } else if cur == 11 && (self.world.progress.gates_open & 1) != 0 && (seen & (1 << 6)) == 0 {
                    self.world.progress.ashton_seen |= 1 << 6;
                    vec![
                        (Speaker::Cube, "Gate is open. The Cube is a fan of good level flow."),
                        (Speaker::Ashton, "Then flow down the shaft and leave me alone."),
                    ]
                } else if cur == 11 && (seen & (1 << 5)) == 0 {
                    self.world.progress.ashton_seen |= 1 << 5;
                    vec![
                        (Speaker::Cube, "Ashton again. Are you running the iron gate bit right here too?"),
                        (Speaker::Ashton, "It's a shortcut. Hit the lever and go away."),
                        (Speaker::Cube, "So aloof. So mysterious. Classic Ashton."),
                    ]
                } else if visited_cnt >= 10 && (seen & (1 << 7)) == 0 {
                    self.world.progress.ashton_seen |= 1 << 7;
                    vec![
                        (Speaker::Cube, "The Cube has mapped half this tower. Still no prize crew."),
                        (Speaker::Ashton, "Because nobody invited you here, Cube."),
                    ]
                } else if self.world.progress.deaths >= 2 {
                    vec![
                        (Speaker::Cube, "Back at the font again. You keep raising the stakes."),
                        (Speaker::Ashton, "I am literally standing in one spot."),
                    ]
                } else {
                    vec![
                        (Speaker::Cube, "Still chilling with The Cube? Respect."),
                        (Speaker::Ashton, "Leave."),
                    ]
                };
                self.start_scripted_dialogue(script);
                self.audio.trigger(Sfx::UiConfirm);
                return;
            }
        }
        if let Some((mx, my)) = self.world.rooms[cur].merchant {
            if (self.world.player.px - mx).abs() < 28.0 && (self.world.player.py - my).abs() < 34.0 {
                self.start_dialogue(
                    Speaker::Cube,
                    vec![
                        "Hey, purple cloak. Boy or a girl? The Cube can't tell.".into(),
                        "Did Ashton pay you to set up shop down here?".into(),
                        "You take gold coins, right?".into(),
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
                PedestalKind::HeartPotion => {
                    self.world.player.hp = self.world.progress.stats.max_hp;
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
            .fx.shockwaves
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
