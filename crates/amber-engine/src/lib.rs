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
pub use game::{AmberGame, Mode};
pub use items::{ItemId, Stats};
pub use rooms::RoomKind;
pub use traits::{btn, InputState};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dungeon_generates_start_treasure_and_boss_rooms() {
        let g = AmberGame::new(48_000, 12345);
        assert!(g.world.rooms.len() >= 7);
        assert_eq!(g.world.rooms[0].kind, RoomKind::Start);
        assert!(g.world.rooms.iter().any(|r| r.kind == RoomKind::Boss));
        assert!(g.world.rooms.iter().any(|r| r.kind == RoomKind::Treasure));
    }

    #[test]
    fn stacking_items_combine_synergies_cleanly() {
        let mut g = AmberGame::new(48_000, 42);
        g.restart(42, true);
        g.grant_item(ItemId::PrismSplit);
        g.grant_item(ItemId::SawbladeSigil);
        g.grant_item(ItemId::RicochetRune);
        g.grant_item(ItemId::BrambleRing);
        g.grant_item(ItemId::VitalChalice);

        assert_eq!(g.world.stats.extra_shots, 2);
        assert!(g.world.stats.sawblade);
        assert_eq!(g.world.stats.pierce, 2);
        assert_eq!(g.world.stats.bounces, 2);
        assert_eq!(g.world.stats.shield_orbs, 2);
        assert_eq!(g.world.stats.max_hp, 10);

        // Fire volley -> should spawn 3 piercing, bouncing sawblade discs!
        let stereo = g.step_frame(InputState { p1: btn::B, p2: 0 }, false);
        assert_eq!(g.world.projectiles.len(), 3);
        assert!(g.world.projectiles.iter().all(|p| p.sawblade && p.bounces == 2 && p.pierce == 2));
        assert!(stereo.iter().any(|&s| s.abs() > 200));

        // Rewind works cleanly
        assert!(g.rewind_frame());
        assert_eq!(g.world.projectiles.len(), 0);
    }
}
