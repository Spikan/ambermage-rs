# ambermage-rs

A 100% original, ROM-free native Rust roguelike action platformer fusing **crisp Mega Man-DNA controls** with **Binding of Isaac-style stacking arcane relics**.

You play as an orange-robed mage delving through seeded dungeon floors, claiming choice pedestals in Treasure rooms, stacking wild spell synergies (including unmistakable Mega Man homages like *Sawblade Sigil*, *Bramble Ring*, *Sunfire Core*, *Storm Triplet*, *Chrono Pocket*, and *Cluster Ember*), and battling the **Iron Sentinel** boss to descend deeper.

## Build & Play (Windows)

```powershell
cargo test --release -p amber-engine
cargo build --release -p amber-app
.\play_ambermage.bat
```

## Controls

| Action | Keyboard | Controller |
|---|---|---|
| Move / Aim (8-way with Sawblade) | Arrows / WASD | D-Pad / Left Stick |
| Jump | Z / Space | Cross / A |
| Cast (Hold to charge Sunfire Core) | X / J | Square / X |
| Arcade Dash (i-frames) | Shift / K | R1 |
| Live Rewind (10s) | Backspace | L2 |
| Hitbox & Relic Stats | F8 | — |
| Stereo / Mono | F6 | — |
| Music Toggle | M | — |
| New Run | R | — |
