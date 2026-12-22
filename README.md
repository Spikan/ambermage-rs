# THE CUBE — Act I: The Ashen Belfry

A native Rust pure-collision dark-gothic Metroidvania (`480×270` moody twilight pixel art, Windows desktop + WebAssembly/mobile).

Beneath the sunken cathedral, the **Three Kilns** have reignited—sending hot ash skyward and melting the snowlands. Enter **The Cube**: a glossy block of ice in jet-black sunglasses who speaks strictly in the third person, thinks he's starring in a canceled revival of *Prank'd* hosted by his ash-cloaked rival **Ashton**, and uses pure physical momentum, double-tap ice-skating, 360° aimed launches, and directional **Frost Spikes** to descend into **The First Kiln**.

## Build & Play (Windows)

```powershell
cargo test --release -p cube-engine
cargo build --release -p cube-app
.\play_the_cube.bat
```

## Controls

| Action | Keyboard / Mouse | Controller (DualSense / Xbox) |
|---|---|---|
| Move & Double-Tap **Ice-Skate** | Arrows / WASD (Double-Tap `L/R`) | D-Pad / Left Stick (Double-Tap `L/R`) |
| Jump / Momentum Long-Jump / Wall-Kick | `Z` / `Space` | `Cross` / `A` |
| Quick-Tap **Ice Tackle** (`1 dmg`) | Tap `X` / `Shift` / `Left-Click` | Tap `Square` / `R1` |
| Hold **360° Bullet-Time Aimed Launch** (`2 dmg`) | Hold `X` / `Left-Click` → Release | Hold `Square` / `R1` → Release |
| Hold **Directional Frost Spikes** (1 side) | Hold `C` / `Q` / `Right-Click` | Hold `Triangle` / `L1` |
| Interact / Read Stele / Rest at Font | `Up` / `W` | `D-Pad Up` |
| World Map / Pause Menu | `Tab` (`P`) / `Enter` | `Create` / `Options` |
