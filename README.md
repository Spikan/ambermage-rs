# THE CUBE — Act I: The Ashen Belfry

A 100% original, ROM-free native Rust pure-collision dark-gothic Metroidvania (`960×540` illustrated ink-silhouette canvas, Windows desktop + WebAssembly/mobile).

Beneath the sunken cathedral, the **Three Kilns** have reignited—sending hot ash skyward and melting the snowlands. Enter **The Cube**: a glossy block of ice in jet-black sunglasses who speaks strictly in the third person (`"Um... are you a boy or a girl? The Cube can't really tell sometimes, uh, yeah?"`) and uses pure physical momentum, ricochet bank-shots, double-tap ice-skating, and single-face triangular **Frost Spikes** to descend into **The First Kiln**.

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
