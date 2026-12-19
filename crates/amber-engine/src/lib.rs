pub mod apu;
pub mod audio;
pub mod font;
pub mod game;
pub mod items;
pub mod rooms;
pub mod sprites;
pub mod traits;

pub use audio::{ChiptuneEngine, Sfx};
pub use font::{SCREEN_H, SCREEN_W};
pub use game::{AmberGame, MageClass, MetaSave, Mode};
pub use items::{ItemId, Stats, Synergy};
pub use rooms::{floor_biome, Biome, PedestalKind, RoomKind};
pub use traits::{btn, InputState};

#[cfg(test)]
mod tests {
    use super::*;
    use rooms::{RoomTile, ROOM_W};

    #[test]
    fn dungeon_generates_start_shop_treasure_boss_and_clear_doors() {
        for seed in 1..=25u64 {
            let g = AmberGame::new(48_000, seed * 997);
            assert!(g.world.rooms.len() >= 10, "floor should have >= 10 rooms for real pacing");
            assert_eq!(g.world.rooms[0].kind, RoomKind::Start);
            assert!(g.world.rooms.iter().any(|r| r.kind == RoomKind::Boss));
            assert_eq!(g.world.rooms.iter().filter(|r| r.kind == RoomKind::Treasure).count(), 1, "Isaac economy: exactly 1 Treasure room per floor");
            let shop = g.world.rooms.iter().find(|r| r.kind == RoomKind::Shop).expect("shop room missing");
            assert_eq!(shop.pedestals.len(), 3);
            assert!(shop.pedestals.iter().all(|p| p.price > 0));

            // Verify NO solid block ever obstructs ANY doorway across all 25 seeds!
            for r in &g.world.rooms {
                if r.door_d {
                    for x in 13..=16 {
                        assert_ne!(r.tiles[14 * ROOM_W + x], RoomTile::Solid, "seed {seed} door_d blocked at y=14");
                        assert_eq!(r.tiles[15 * ROOM_W + x], RoomTile::Platform, "seed {seed} door_d should be Platform");
                        assert_eq!(r.tiles[16 * ROOM_W + x], RoomTile::Air, "seed {seed} door_d should be Air at y=16");
                    }
                }
                if r.door_u {
                    for x in 13..=16 {
                        assert_eq!(r.tiles[0 * ROOM_W + x], RoomTile::Air, "seed {seed} door_u blocked at y=0");
                        assert_eq!(r.tiles[1 * ROOM_W + x], RoomTile::Air, "seed {seed} door_u blocked at y=1");
                    }
                }
                if r.door_l {
                    for y in 11..=14 {
                        assert_eq!(r.tiles[y * ROOM_W + 0], RoomTile::Air, "seed {seed} door_l blocked");
                    }
                }
                if r.door_r {
                    for y in 11..=14 {
                        assert_eq!(r.tiles[y * ROOM_W + (ROOM_W - 1)], RoomTile::Air, "seed {seed} door_r blocked");
                    }
                }
            }
        }
    }

    #[test]
    fn stacking_items_and_named_synergies_work_cleanly() {
        let mut g = AmberGame::new(48_000, 42);
        g.restart(42, true);
        g.grant_item(ItemId::PrismSplit);
        g.grant_item(ItemId::SawbladeSigil); // unlocks SHREDDER STORM!
        g.grant_item(ItemId::RicochetRune);
        g.grant_item(ItemId::BrambleRing);
        g.grant_item(ItemId::VitalChalice);

        assert!(g.has_synergy(Synergy::ShredderStorm));
        assert_eq!(g.world.stats.extra_shots, 2);
        assert!(g.world.stats.sawblade);
        assert_eq!(g.world.stats.pierce, 2);
        assert_eq!(g.world.stats.bounces, 2);
        assert_eq!(g.world.stats.shield_orbs, 2);
        assert_eq!(g.world.stats.max_hp, 8);

        // Shredder Storm synergy upgrades the volley to a 5-blade razor fan!
        let stereo = g.step_frame(InputState { p1: btn::B, p2: 0 }, false, false);
        assert_eq!(g.world.projectiles.len(), 5);
        assert!(g.world.projectiles.iter().all(|p| p.sawblade && p.bounces == 2 && p.pierce == 2));
        assert!(stereo.iter().any(|&s| s.abs() > 200));

        // Rewind works cleanly
        assert!(g.rewind_frame());
        assert_eq!(g.world.projectiles.len(), 0);
    }

    #[test]
    fn down_door_drops_cleanly_into_room_below() {
        let seed = (1..200u64)
            .find(|&s| AmberGame::new(48_000, s).world.rooms[0].door_d)
            .expect("find seed with down door from start room");
        let mut g = AmberGame::new(48_000, seed);
        g.restart(seed, true);
        let start_room = g.world.cur_room;
        g.world.px = 240.0;
        g.world.py = 15.0 * 16.0;
        g.world.room_grace = 0;

        for _ in 0..16 {
            let _ = g.step_frame(InputState { p1: btn::DOWN, p2: 0 }, false, false);
            if g.world.cur_room != start_room {
                break;
            }
        }
        assert_ne!(g.world.cur_room, start_room, "Holding Down on floor exit grate must transition down!");
    }

    #[test]
    fn soul_shields_protect_red_hp_and_boss_triggers_vs_card_and_altar() {
        let mut g = AmberGame::new(48_000, 777);
        g.restart(777, true);
        g.world.soul_hp = 2;
        let hp_before = g.world.hp;

        // Place an enemy bullet directly on the mage -> Soul Shield absorbs it, Vital HP untouched!
        g.world.projectiles.push(game::Projectile {
            x: g.world.px, y: g.world.py - 11.0,
            vx: 0.0, vy: 0.0, damage: 1, size: 6, color: 0xFF3377,
            friendly: false, bounces: 0, pierce: 0, sawblade: false, frost: false,
            cluster: 0, homing: 0, charged: false, life: 10, hit_ids: Vec::new(),
        });
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.soul_hp, 1);
        assert_eq!(g.world.hp, hp_before);
        assert!(!g.world.floor_red_hit, "Shield hit must preserve No-Hit Sun Altar deal!");

        // Entering Boss room triggers Boss VS intro card!
        let boss_idx = g.world.rooms.iter().position(|r| r.kind == RoomKind::Boss).unwrap();
        g.world.rooms[boss_idx].cleared = false;
        g.world.boss_intro = 0;
        g.world.rooms[boss_idx].visited = false;
        // Clear current enemies after moving to boss via stepping through boss clear:
        g.world.cur_room = boss_idx;
        g.world.enemies.clear();
        let _ = g.step_frame(InputState::default(), false, false);
        assert!(g.world.rooms[boss_idx].cleared);
        assert!(g.world.rooms[boss_idx].pedestals.iter().any(|p| matches!(p.kind, PedestalKind::AltarDeal(_))));
    }

    #[test]
    fn pedestals_and_floor_portal_require_up_confirm() {
        let mut g = AmberGame::new(48_000, 123);
        g.restart(123, true);
        // Start room has a starter relic at x=240, y=240. Standing on it without UP must NOT take it!
        assert_eq!(g.world.items.len(), 0);
        g.world.px = 240.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.items.len(), 0, "Walking over pedestal must NOT auto-take!");
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, false);
        assert_eq!(g.world.items.len(), 1, "Pressing UP must take the pedestal!");

        // Floor portal must also require UP
        g.world.rooms[0].floor_portal = true;
        g.world.px = 240.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState::default(), false, false); // release UP
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.floor, 1, "Walking onto portal must NOT auto-advance!");
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, false);
        assert_eq!(g.world.floor, 2, "Pressing UP on portal must advance to Floor 2!");
    }

    #[test]
    fn sunfire_keeps_autofire_and_new_relics_scale_cleanly() {
        let mut g = AmberGame::new(48_000, 999);
        g.restart(999, true);
        assert_eq!(ItemId::ALL.len(), 28);

        // Floor-1 first combat room must be gentle (2 non-elite Hop-Slimes!)
        let first_combat = g.world.rooms.iter().find(|r| r.kind == RoomKind::Combat).unwrap();
        assert_eq!(first_combat.spawns.len(), 2);
        assert!(first_combat.spawns.iter().all(|s| !s.is_elite));

        // Sunfire Core MUST keep auto-firing AND auto-unleash a charged shot while holding B!
        g.grant_item(ItemId::SunfireCore);
        g.grant_item(ItemId::ChainSpark);
        g.grant_item(ItemId::StormTriplet);
        assert!(g.has_synergy(Synergy::Thunderbolt));

        let mut saw_normal = false;
        let mut saw_charged = false;
        for _ in 0..72 {
            let _ = g.step_frame(InputState { p1: btn::B, p2: 0 }, false, false);
            for p in &g.world.projectiles {
                if p.charged { saw_charged = true; } else { saw_normal = true; }
            }
        }
        assert!(saw_normal, "Sunfire Core must NOT disable normal auto-fire!");
        assert!(saw_charged, "Sunfire Core must auto-unleash charged Sunblast while holding B!");

        // Phoenix Feather revives once at 4 HP instead of dying!
        g.grant_item(ItemId::PhoenixFeather);
        g.world.hp = 1;
        g.world.soul_hp = 0;
        g.world.hurt_timer = 0;
        g.world.projectiles.push(game::Projectile {
            x: g.world.px, y: g.world.py - 11.0,
            vx: 0.0, vy: 0.0, damage: 1, size: 6, color: 0xFF3377,
            friendly: false, bounces: 0, pierce: 0, sawblade: false, frost: false,
            cluster: 0, homing: 0, charged: false, life: 10, hit_ids: Vec::new(),
        });
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.mode, Mode::Playing, "Phoenix Feather must prevent fatal hit!");
        assert_eq!(g.world.hp, 4);
        assert_eq!(g.world.revives, 0);
    }

    #[test]
    fn pyro_archon_never_teleports_and_shop_prices_scale() {
        let mut g = AmberGame::new(48_000, 321);
        g.restart(321, true);
        // Spawn PyroArchon directly and toggle chill/chrono/enrage violently
        g.world.enemies = vec![game::Enemy {
            kind: rooms::EnemyKind::PyroArchon,
            x: 240.0 + 0.7f32.sin() * 145.0,
            y: 104.0 + 1.4f32.sin() * 24.0,
            vx: 0.7,
            vy: 0.0,
            hp: 40,
            max_hp: 40,
            alive: true,
            timer: 0,
            spawn_in: 0,
            is_elite: false,
            shielded: false,
            telegraph: false,
            chill: 0,
            hurt_flash: 0,
        }];
        let mut prev_x = g.world.enemies[0].x;
        let mut prev_y = g.world.enemies[0].y;
        for f in 0..40 {
            if f == 10 { g.world.enemies[0].chill = 50; }
            if f == 15 { g.world.chrono_slow = 40; }
            if f == 20 { g.world.enemies[0].hp = 15; } // triggers enrage!
            if f == 25 { g.world.chrono_slow = 0; g.world.enemies[0].chill = 0; }
            let _ = g.step_frame(InputState::default(), false, false);
            let e = &g.world.enemies[0];
            assert!((e.x - prev_x).abs() < 12.0, "PyroArchon teleported X at frame {f}: {prev_x} -> {}", e.x);
            assert!((e.y - prev_y).abs() < 8.0, "PyroArchon teleported Y at frame {f}: {prev_y} -> {}", e.y);
            prev_x = e.x;
            prev_y = e.y;
        }

        // Verify Shop prices start balanced and scale up per floor
        let shop_f1 = g.world.rooms.iter().find(|r| r.kind == RoomKind::Shop).unwrap();
        assert_eq!(shop_f1.pedestals[0].price, 18);
        assert!(g.world.gold < shop_f1.pedestals[0].price, "Player shouldn't afford shop relic on frame 0!");
        let mut rng = rooms::Rng::new(99);
        let f3 = rooms::generate_floor(3, 99, &mut rng);
        let shop_f3 = f3.iter().find(|r| r.kind == RoomKind::Shop).unwrap();
        assert_eq!(shop_f3.pedestals[0].price, 28);
        assert!(f3.iter().any(|r| r.kind == RoomKind::Combat && !r.wave2_spawns.is_empty()), "Floor 3 combat rooms must have Wave 2 reinforcements!");
    }

    #[test]
    fn five_floor_biomes_music_tracks_active_spell_meta_and_victory() {
        // 1. All 5 floors have distinct biome names and music tracks
        let names: Vec<&str> = (1..=5).map(|f| floor_biome(f).name).collect();
        for i in 0..5 {
            for j in (i + 1)..5 {
                assert_ne!(names[i], names[j], "Floors {} and {} must have distinct biomes", i + 1, j + 1);
            }
        }
        let mut audio_sigs = Vec::new();
        for floor in 1..=5u32 {
            let mut eng = ChiptuneEngine::new(48_000);
            let mut sig = 0i64;
            for f in 0..8 {
                let s = eng.step_frame_stereo_floor(true, false, floor);
                sig = sig.wrapping_add(s.iter().take(40).map(|&v| v as i64).sum::<i64>() * (f + 1));
            }
            audio_sigs.push(sig);
        }
        for i in 0..5 {
            for j in (i + 1)..5 {
                assert_ne!(audio_sigs[i], audio_sigs[j], "Floors {} and {} must have distinct audio tracks", i + 1, j + 1);
            }
        }

        // 2. MetaSave encode/decode round-trip + Frost/Storm unlocks
        let mut meta = MetaSave {
            wins: 1,
            runs: 4,
            best_floor: 5,
            high_score: 12_500,
            discovered_items: 0b10101,
            discovered_synergies: 0b0011,
        };
        assert!(MageClass::Amber.is_unlocked(&MetaSave::default()));
        assert!(!MageClass::Frost.is_unlocked(&MetaSave::default()));
        assert!(!MageClass::Storm.is_unlocked(&MetaSave::default()));
        assert!(MageClass::Frost.is_unlocked(&meta));
        assert!(MageClass::Storm.is_unlocked(&meta));
        let enc = meta.encode();
        assert_eq!(MetaSave::decode(&enc), meta);
        assert!(meta.mark_item(ItemId::RicochetRune));
        assert!(!meta.mark_item(ItemId::RicochetRune));

        // 3. Active Spell clears nearby bullets and launches 12-shard golden nova
        let mut g = AmberGame::new(48_000, 555);
        g.restart(555, true);
        assert_eq!(g.world.spell_charges, 1);
        g.world.projectiles.push(game::Projectile {
            x: g.world.px + 20.0, y: g.world.py - 12.0,
            vx: -1.0, vy: 0.0, damage: 1, size: 5, color: 0xFF3377,
            friendly: false, bounces: 0, pierce: 0, sawblade: false, frost: false,
            cluster: 0, homing: 0, charged: false, life: 50, hit_ids: Vec::new(),
        });
        let _ = g.step_frame(InputState::default(), false, true);
        assert_eq!(g.world.spell_charges, 0);
        assert!(g.world.projectiles.iter().all(|p| p.friendly), "Active Spell must purge nearby enemy bullets!");
        assert_eq!(g.world.projectiles.len(), 12, "Solar Nova must fire 12 shards!");

        // 4. Floor 5 spawns SolarSovereign & defeating it triggers Mode::Won + increments wins
        let mut rng = rooms::Rng::new(777);
        let f5 = rooms::generate_floor(5, 777, &mut rng);
        let f5_boss = f5.iter().find(|r| r.kind == RoomKind::Boss).unwrap();
        assert_eq!(f5_boss.spawns[0].kind, rooms::EnemyKind::SolarSovereign);

        let boss_idx = f5.iter().position(|r| r.kind == RoomKind::Boss).unwrap();
        g.world.floor = 5;
        g.world.rooms = f5;
        g.world.cur_room = boss_idx;
        g.world.boss_intro = 0;
        g.world.hitstop = 0;
        g.world.enemies.clear();
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.mode, Mode::Won, "Clearing Floor 5 Solar Sovereign must trigger Victory!");
        assert_eq!(g.meta.wins, 1);
    }
}
