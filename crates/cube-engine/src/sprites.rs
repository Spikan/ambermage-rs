//! `960×540` Illustrated Ink-Silhouette Gothic sprites for THE CUBE — Act I: The Ashen Belfry:
//! - THE CUBE: translucent hand-shaded glacial block (`44×46` px) with dynamic stone floor
//!   reflection, forward **Ice-Skate lean**, wraparound jet-black sunglasses, and razor-sharp
//!   two-facet FILLED TRIANGULAR Frost Spikes emerging ONLY from `spike_face`!
//! - Illustrated gothic props: Cryo Font, Tarnished Cathedral Bell, Iron-Rime Barrier,
//!   Wrought-Iron Lever, Reliquary Ash Coffer, Pointed Memorial Stele, Candle-Lit Pilgrim Merchant.
//! - Illustrated gothic bestiary (zero boxy shapes!): Segmented Ash Husk, Filigree Censer Wisp,
//!   Draped Shield Acolyte, Horned Furnace Kiln Brute, and towering Boss `THE KILN WARDEN`!

use crate::font::{draw_text_centered, fill_rect, SCREEN_H};
use crate::gfx::{
    blend_color, draw_line, draw_ring, fill_circle, fill_circle_alpha, fill_ellipse_alpha,
    fill_rounded_rect, fill_triangle, radial_glow,
};
use crate::items::draw_item_icon;
use crate::rooms::{PedestalKind, RoomKind};
use crate::types::SpikeFace;

const INK: u32 = 0x07060D;
const GOLD: u32 = 0xE6C068;

/// Draw a two-facet illustrated triangular icicle spike with dark ink silhouette & razor gleam!
fn draw_icicle_wedge_hi(
    fb: &mut [u32],
    bx0: i32,
    by0: i32,
    bx1: i32,
    by1: i32,
    tx: i32,
    ty: i32,
) {
    let mx = (bx0 + bx1) / 2;
    let my = (by0 + by1) / 2;
    let dx = (tx - mx).signum();
    let dy = (ty - my).signum();
    let px = (bx1 - bx0).signum();
    let py = (by1 - by0).signum();
    // 2px dark ink outline behind wedge
    fill_triangle(
        fb,
        bx0 - px * 2,
        by0 - py * 2,
        bx1 + px * 2,
        by1 + py * 2,
        tx + dx * 2,
        ty + dy * 2,
        0x091624,
    );
    // Upper/left specular ice facet + lower/right deep glacial facet
    fill_triangle(fb, bx0, by0, mx, my, tx, ty, 0xD4FCFF);
    fill_triangle(fb, mx, my, bx1, by1, tx, ty, 0x46B8E6);
    draw_line(fb, bx0, by0, tx, ty, 1, 0xFFFFFF);
    fill_circle(fb, tx, ty, 1, 0xFFFFFF);
}

/// Draw THE CUBE at `960×540` (`cx, by` in high-res pixels!):
/// Translucent glacial refraction, dynamic ground reflection, Ice-Skate forward lean,
/// jet-black sunglasses, and 3 chunky triangular Frost Spikes ONLY on `spike_face`!
#[allow(clippy::too_many_arguments)]
pub fn draw_the_cube(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    facing_right: bool,
    on_ground: bool,
    skating: bool,
    sliding: bool,
    heavy: bool,
    spikes_out: bool,
    spike_face: SpikeFace,
    hurt_flash: bool,
    squash: f32,
    shade_glint: u8,
    tick: u32,
) {
    let dir = if facing_right { 1 } else { -1 };
    let sq = squash.clamp(-0.42, 0.42);
    let hw = (22.0 * (1.0 - sq * 0.48)).round() as i32;
    let h = (46.0 * (1.0 + sq * 0.48)).round() as i32;
    let cy = by - h / 2;
    let y0 = by - h;
    let lean_max = if sliding {
        dir * 5
    } else if skating {
        dir * 4
    } else {
        0
    };

    // Dynamic cold caustic reflection on the stone floor + contact shadow!
    if on_ground {
        radial_glow(fb, cx, by + 2, hw + 18, 0x4CE3FF, 44);
        fill_ellipse_alpha(fb, cx, by + 2, hw + 8, 4, 0x8CEFFF, 62);
        fill_ellipse_alpha(fb, cx, by - 1, hw + 4, 5, 0x030308, 175);
    }

    // Aura & Ice-Skate wind streaks
    if sliding {
        let acol = if heavy { 0xB0F6FF } else { 0x4CE3FF };
        radial_glow(
            fb,
            cx,
            cy,
            if heavy { 56 } else { 42 },
            acol,
            if heavy { 84 } else { 56 },
        );
        if heavy {
            draw_ring(
                fb,
                cx,
                cy,
                hw + 9 + ((tick / 2) % 5) as i32,
                2,
                0xD8FCFF,
                160,
            );
        }
    } else {
        radial_glow(fb, cx, cy, 38, 0x5CEBFF, if skating { 52 } else { 36 });
        if skating {
            for k in 0..3i32 {
                let wy = by - 8 - k * 12;
                let wx = cx - dir * (hw + 6 + ((tick as i32 * 3 + k * 7) % 14));
                draw_line(fb, wx, wy, wx - dir * 12, wy, 1, 0xB8F8FF);
            }
        }
    }

    // --- 3 Chunky Two-Facet Triangular Frost Spikes ONLY on `spike_face`! ---
    if spikes_out {
        let tip = if sliding { 22 } else { 18 };
        let mid_lean = lean_max / 2;
        match spike_face {
            SpikeFace::Right => {
                let rx = cx + hw - 2 + mid_lean;
                for &off in &[-14, 0, 14] {
                    draw_icicle_wedge_hi(
                        fb,
                        rx,
                        cy + off - 6,
                        rx,
                        cy + off + 6,
                        rx + tip,
                        cy + off,
                    );
                }
            }
            SpikeFace::Left => {
                let lx = cx - hw + 2 + mid_lean;
                for &off in &[-14, 0, 14] {
                    draw_icicle_wedge_hi(
                        fb,
                        lx,
                        cy + off - 6,
                        lx,
                        cy + off + 6,
                        lx - tip,
                        cy + off,
                    );
                }
            }
            SpikeFace::Up => {
                let uy = y0 + 2;
                let ux = cx + lean_max;
                for &off in &[-12, 0, 12] {
                    draw_icicle_wedge_hi(
                        fb,
                        ux + off - 6,
                        uy,
                        ux + off + 6,
                        uy,
                        ux + off,
                        uy - tip,
                    );
                }
            }
            SpikeFace::Down => {
                let dy = by - 2;
                for &off in &[-12, 0, 12] {
                    draw_icicle_wedge_hi(
                        fb,
                        cx + off - 6,
                        dy,
                        cx + off + 6,
                        dy,
                        cx + off,
                        dy + tip,
                    );
                }
            }
        }
    }

    let (edge, top_c, mid_c, deep_c) = if hurt_flash {
        (0x4A0E17, 0xFFFFFF, 0xFF9EA8, 0xD93B4E)
    } else {
        (0x0B1929, 0xECFDFF, 0x70E2FF, 0x227FB8)
    };

    // Row-by-row skewed translucent glacial body (smooth rounded corners + skate lean!)
    let rad = 7i32.min(hw / 2);
    for r in 0..h {
        let py = y0 + r;
        if !(0..SCREEN_H as i32).contains(&py) {
            continue;
        }
        let skew = (lean_max * (h - 1 - r)) / h.max(1);
        let inset = if r < rad {
            let dy = rad - r;
            rad - ((rad * rad - dy * dy).max(0) as f32).sqrt().round() as i32
        } else if r >= h - rad {
            let dy = r - (h - 1 - rad);
            rad - ((rad * rad - dy * dy).max(0) as f32).sqrt().round() as i32
        } else {
            0
        };
        let rx0 = cx - hw + inset + skew;
        let rx1 = cx + hw - inset + skew;
        if rx1 <= rx0 {
            continue;
        }
        // 2px dark ink outer silhouette
        fill_rect(fb, rx0, py, rx1 - rx0, 1, edge);
        if r >= 2 && r < h - 2 && rx1 - rx0 > 4 {
            let v_t = ((r as u32) * 256) / (h.max(1) as u32);
            let row_base = if v_t < 90 {
                blend_color(top_c, mid_c, (v_t * 256) / 90)
            } else {
                blend_color(mid_c, deep_c, ((v_t - 90) * 256) / 166)
            };
            fill_rect(fb, rx0 + 2, py, rx1 - rx0 - 4, 1, row_base);
            // Crisp top & leading rim highlights + trailing deep cobalt refraction!
            if r < 6 {
                fill_rect(fb, rx0 + 3, py, (rx1 - rx0 - 6).max(1), 1, top_c);
            } else {
                fill_rect(fb, rx0 + 2, py, 3, 1, 0xD8FCFF);
                fill_rect(fb, rx1 - 5, py, 3, 1, deep_c);
            }
        }
    }

    // Internal diagonal crystalline caustic shimmer
    draw_line(
        fb,
        cx - hw + 8,
        by - 10,
        cx + hw - 10 + lean_max,
        y0 + 8,
        2,
        0xC8FAFF,
    );
    fill_circle(fb, cx - hw + 7 + lean_max, y0 + 7, 2, 0xFFFFFF);

    // --- Iconic Wraparound Jet-Black Sunglasses ---
    let sy = y0 + (h * 34) / 100;
    let gx = cx + dir * 5 + (lean_max * 2) / 3;
    // Temple strap
    fill_rect(fb, cx - hw + 3 + (lean_max * 2) / 3, sy + 1, hw * 2 - 6, 3, 0x07060D);
    // Left & Right sculpted lenses
    fill_rounded_rect(fb, gx - 17, sy - 2, 15, 10, 2, 0x06050B);
    fill_rounded_rect(fb, gx + 2, sy - 2, 15, 10, 2, 0x06050B);
    fill_rect(fb, gx - 15, sy + 6, 11, 1, 0x28243D);
    fill_rect(fb, gx + 4, sy + 6, 11, 1, 0x28243D);
    // Diagonal lens reflection slashes
    let glint_col = if shade_glint > 0 || (tick / 28) % 7 == 0 {
        0xFFFFFF
    } else {
        0x8CEFFF
    };
    draw_line(fb, gx - 14, sy + 3, gx - 10, sy, 2, glint_col);
    draw_line(fb, gx + 5, sy + 3, gx + 9, sy, 2, glint_col);
    if shade_glint > 0 {
        let f = (shade_glint as i32 * 2) / 3;
        draw_line(fb, gx + 9 - f, sy - 1, gx + 9 + f, sy - 1, 1, 0xFFFFFF);
        draw_line(fb, gx + 9, sy - 1 - f, gx + 9, sy - 1 + f, 1, 0xFFFFFF);
    }
}

pub fn draw_cube_portrait(fb: &mut [u32], x: i32, y: i32, rising: bool) {
    fill_rounded_rect(fb, x, y, 58, 58, 8, INK);
    fill_rounded_rect(fb, x + 2, y + 2, 54, 54, 6, 0x151B2E);
    draw_ring(fb, x + 29, y + 29, 26, 1, 0x4C7FA8, 120);
    draw_the_cube(
        fb,
        x + 29,
        y + 51,
        true,
        false,
        false,
        false,
        false,
        false,
        SpikeFace::Right,
        false,
        0.0,
        if rising { 8 } else { 0 },
        0,
    );
}

/// Cryo Font (Save Sanctuary): carved fluted gothic chalice altar exhaling cold mist!
pub fn draw_cryo_font(fb: &mut [u32], cx: i32, by: i32, tick: u32) {
    radial_glow(fb, cx, by - 44, 96, 0x62D8FF, 64);
    fill_ellipse_alpha(fb, cx, by - 1, 38, 6, 0x030308, 175);
    // Stepped gothic plinth & fluted column
    fill_rounded_rect(fb, cx - 32, by - 10, 64, 10, 3, INK);
    fill_rounded_rect(fb, cx - 29, by - 8, 58, 6, 2, 0x2D384D);
    fill_rect(fb, cx - 16, by - 30, 32, 22, INK);
    fill_rect(fb, cx - 13, by - 28, 26, 18, 0x3B4963);
    fill_rect(fb, cx - 5, by - 28, 4, 18, 0x232C3D);
    fill_rect(fb, cx + 2, by - 28, 4, 18, 0x232C3D);
    // Carved gothic basin bowl + luminous frost pool
    fill_rounded_rect(fb, cx - 36, by - 42, 72, 14, 5, INK);
    fill_rounded_rect(fb, cx - 33, by - 40, 66, 10, 4, 0x4E6385);
    fill_ellipse_alpha(fb, cx, by - 40, 29, 4, 0xA8F4FF, 245);
    fill_ellipse_alpha(fb, cx, by - 40, 18, 2, 0xFFFFFF, 220);
    // Rising cold mist wisps
    for m in 0..5i32 {
        let lift = (tick as i32 / 2 + m * 14) % 48;
        let sway = (((tick as f32 * 0.07) + m as f32 * 1.6).sin() * 9.0) as i32;
        let a = (175 - lift * 3).max(16) as u32;
        fill_circle_alpha(fb, cx - 14 + m * 7 + sway, by - 46 - lift, 6 - lift / 14, 0xD4FCFF, a);
    }
}

/// Hanging Tarnished Cathedral Bell (`960×540`): rings & refreshes mid-air Aimed Launch!
pub fn draw_tarnished_bell(fb: &mut [u32], cx: i32, cy: i32, r: i32, flash: u8, tick: u32) {
    let sway = if flash > 0 {
        (((tick as i32) * 5) % 9) - 4
    } else {
        0
    };
    let bx = cx + sway;
    for ly in (cy - 72..cy - r).step_by(11) {
        draw_ring(fb, cx, ly, 4, 2, 0x4A485E, 230);
    }
    let glow_c = if flash > 0 { 0xFFF2A6 } else { 0x7CF3FF };
    radial_glow(
        fb,
        bx,
        cy,
        r + 28,
        glow_c,
        if flash > 0 { 112 } else { 46 },
    );
    let body = if flash > 0 { 0xFFF2B2 } else { 0x9E7E47 };
    let hi = if flash > 0 { 0xFFFFFF } else { 0xD4B272 };
    let shade = if flash > 0 { 0xFFD266 } else { 0x574222 };

    // Bell dome + flared gothic skirt
    fill_circle(fb, bx, cy - 4, r, INK);
    fill_circle(fb, bx, cy - 4, r - 3, body);
    fill_circle(fb, bx - r / 3, cy - r / 3, r / 3, hi);
    fill_rounded_rect(fb, bx - r - 4, cy + 3, (r + 4) * 2, 12, 4, INK);
    fill_rounded_rect(fb, bx - r - 1, cy + 5, (r + 1) * 2, 8, 3, body);
    fill_rect(fb, bx + 4, cy - 8, r - 6, 18, shade);
    // Glowing cyan crystal clapper underneath
    fill_circle(fb, bx, cy + 17, 6, INK);
    fill_circle(
        fb,
        bx,
        cy + 17,
        4,
        if flash > 0 { 0xFFFFFF } else { 0x7CF3FF },
    );
    if flash > 0 {
        draw_ring(fb, bx, cy + 2, r + 11, 2, 0xFFF2A6, 205);
    }
}

/// Heavy jagged Iron-Rime Barrier (`960×540`).
pub fn draw_rime_barrier(fb: &mut [u32], cx: i32, by: i32, w: i32, h: i32, shake: u8, tick: u32) {
    let sx = if shake > 0 {
        ((tick as i32 * 7) % 9) - 4
    } else {
        0
    };
    let x0 = cx - w / 2 + sx;
    let y0 = by - h;
    radial_glow(fb, cx + sx, by - h / 2, h / 2 + 16, 0x5CEBFF, 34);
    fill_rounded_rect(fb, x0, y0, w, h, 4, INK);
    fill_rect(fb, x0 + 3, y0 + 3, w - 6, h - 6, 0x22384F);
    fill_rect(fb, x0 + 5, y0 + 4, 7, h - 8, 0x72BCE0);
    // Jagged ice crystal thorns protruding from barrier + riveted iron bands
    for ry in (y0 + 22..by - 16).step_by(34) {
        fill_triangle(fb, x0, ry - 5, x0, ry + 5, x0 - 7, ry, 0x8CE8FF);
        fill_triangle(fb, x0 + w, ry - 5, x0 + w, ry + 5, x0 + w + 7, ry, 0x58B4D9);
        fill_rect(fb, x0, ry + 8, w, 6, 0x151421);
        fill_circle(fb, x0 + 6, ry + 11, 2, 0x8F96B2);
        fill_circle(fb, x0 + w - 7, ry + 11, 2, 0x8F96B2);
    }
    draw_line(fb, x0 + 7, y0 + 14, x0 + w - 7, y0 + h / 2, 2, 0xD8FCFF);
    draw_line(fb, x0 + w - 7, y0 + h / 2, x0 + 9, by - 18, 2, 0xD8FCFF);
}

pub fn draw_gate_lever(fb: &mut [u32], cx: i32, by: i32, pulled: bool) {
    fill_ellipse_alpha(fb, cx, by - 1, 20, 4, 0x030308, 155);
    let tip_x = if pulled { cx + 18 } else { cx - 18 };
    draw_line(fb, cx, by - 10, tip_x, by - 40, 5, INK);
    draw_line(
        fb,
        cx,
        by - 10,
        tip_x,
        by - 40,
        3,
        if pulled { 0xFFE27A } else { 0x9C8970 },
    );
    let orb = if pulled { 0x57E37A } else { 0xE05A47 };
    radial_glow(fb, tip_x, by - 42, 28, orb, 68);
    fill_circle(fb, tip_x, by - 42, 6, INK);
    fill_circle(fb, tip_x, by - 42, 4, orb);
    fill_rounded_rect(fb, cx - 16, by - 14, 32, 14, 4, INK);
    fill_rounded_rect(fb, cx - 13, by - 11, 26, 9, 3, 0x423F59);
}

pub fn draw_ash_coffer(fb: &mut [u32], cx: i32, by: i32) {
    fill_ellipse_alpha(fb, cx, by - 1, 18, 4, 0x030308, 150);
    fill_rounded_rect(fb, cx - 16, by - 26, 32, 26, 4, INK);
    fill_rounded_rect(fb, cx - 13, by - 23, 26, 20, 3, 0x52392B);
    fill_rect(fb, cx - 13, by - 23, 26, 4, 0x8F6344);
    fill_rect(fb, cx - 14, by - 14, 28, 4, 0x1E1B2B);
    fill_rounded_rect(fb, cx - 3, by - 16, 6, 8, 2, GOLD);
}

pub fn draw_rune_tablet(fb: &mut [u32], cx: i32, by: i32, near: bool, tick: u32) {
    fill_ellipse_alpha(fb, cx, by - 1, 24, 5, 0x030308, 155);
    if near {
        radial_glow(fb, cx, by - 36, 56, 0x9DEFFF, 56);
    }
    // Pointed gothic memorial stele silhouette
    fill_rect(fb, cx - 18, by - 46, 36, 46, INK);
    fill_circle(fb, cx, by - 46, 18, INK);
    fill_triangle(fb, cx - 18, by - 46, cx + 18, by - 46, cx, by - 68, INK);
    fill_rect(fb, cx - 15, by - 45, 30, 42, 0x322F47);
    fill_circle(fb, cx, by - 46, 15, 0x45405E);
    fill_triangle(fb, cx - 15, by - 46, cx + 15, by - 46, cx, by - 63, 0x45405E);

    let rc = if near || (tick / 20) % 2 == 0 {
        0xD0E4FF
    } else {
        0x686387
    };
    draw_ring(fb, cx, by - 47, 6, 1, rc, 220);
    for (i, w) in [20, 16, 18, 12].iter().enumerate() {
        fill_rect(fb, cx - w / 2, by - 35 + (i as i32) * 7, *w, 2, rc);
    }
    if near {
        draw_text_centered(fb, cx, by - 88, "Up: Read Stele", 0x9DEFFF, 2);
    }
}

/// Illustrated Candle-Nook Pilgrim Merchant (`960×540` draped gothic silhouette + wax candles).
pub fn draw_merchant(fb: &mut [u32], cx: i32, by: i32, tick: u32) {
    let bob = ((tick / 28) % 2) as i32 * 2;
    // Velvet display carpet
    fill_rounded_rect(fb, cx - 36, by - 6, 260, 7, 2, 0x4D192B);
    fill_rect(fb, cx - 32, by - 4, 252, 2, GOLD);
    // Flickering wax candles
    for &(ox, h) in &[(-46, 18), (-36, 12), (212, 16), (222, 11)] {
        let fl = ((tick as i32 / 5 + ox) % 3).abs();
        fill_rounded_rect(fb, cx + ox - 3, by - h, 7, h, 2, 0xEDE3CE);
        radial_glow(fb, cx + ox, by - h - 4, 38, 0xFFB042, 48);
        fill_circle(fb, cx + ox, by - h - 4 - fl, 3, 0xFFF7B8);
    }

    radial_glow(fb, cx, by - 38, 68, 0xFFB042, 44);
    fill_ellipse_alpha(fb, cx, by - 1, 24, 5, 0x030308, 165);

    // Flowing layered gothic cloak & pointed cowl
    fill_triangle(fb, cx - 24, by - 2, cx + 24, by - 2, cx - 2, by - 58 + bob, INK);
    fill_triangle(fb, cx - 21, by - 4, cx + 21, by - 4, cx - 2, by - 54 + bob, 0x3D2859);
    fill_triangle(fb, cx - 18, by - 5, cx + 4, by - 5, cx - 4, by - 52 + bob, 0x5C3E82);
    // Crimson shawl + void cowl + twin golden lantern eyes
    fill_rounded_rect(fb, cx - 14, by - 38 + bob, 28, 10, 4, 0x8F2D38);
    fill_circle(fb, cx + 2, by - 45 + bob, 9, INK);
    fill_circle(fb, cx, by - 45 + bob, 2, GOLD);
    fill_circle(fb, cx + 6, by - 45 + bob, 2, GOLD);
    // Pilgrim lantern staff
    draw_line(fb, cx + 20, by - 2, cx + 24, by - 56 + bob, 3, INK);
    fill_circle(fb, cx + 26, by - 48 + bob, 5, GOLD);
}

// =============================================================================
// ILLUSTRATED 960×540 INK-SILHOUETTE GOTHIC BESTIARY (ZERO BOXY MONITOR SHAPES!)
// =============================================================================

/// 1. Ash Husk: segmented curved obsidian-chitin beetle with ember rib-slits & scythe legs (`38×26` px).
pub fn draw_ash_husk(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    facing_right: bool,
    hurt: bool,
    tick: u32,
) {
    let dir = if facing_right { 1 } else { -1 };
    let step = ((tick / 5) % 2) as i32 * 2;
    fill_ellipse_alpha(fb, cx, by - 1, 20, 4, 0x030308, 165);
    radial_glow(fb, cx, by - 12, 28, 0xFF7B29, 32);

    // 4 articulated tapered chitin scythe-legs
    for (i, &lx) in [-13, -5, 4, 12].iter().enumerate() {
        let lift = if (i as i32 + step / 2) % 2 == 0 { 0 } else { 3 };
        let knee_x = cx + lx + dir * 2;
        let knee_y = by - 13 - lift;
        draw_line(fb, cx + lx, by - 9, knee_x, knee_y, 3, INK);
        draw_line(fb, knee_x, knee_y, cx + lx + dir * 5, by - 1 - lift, 2, INK);
    }

    let shell = if hurt { 0xFFFFFF } else { 0x2F2B3D };
    let shell_hi = if hurt { 0xFFFFFF } else { 0x564F6E };
    // 3 overlapping curved carapace plates
    for &(ox, oy, r) in &[(-dir * 8, -11, 10), (-dir * 1, -13, 12), (dir * 7, -10, 9)] {
        fill_circle(fb, cx + ox, by + oy, r + 2, INK);
        fill_circle(fb, cx + ox, by + oy, r, shell);
        fill_circle(fb, cx + ox - dir * 2, by + oy - 3, r / 2, shell_hi);
    }
    // Glowing molten ember rib seams between plates + twin eyes
    draw_line(fb, cx - dir * 3, by - 19, cx - dir * 5, by - 8, 2, 0xFF8838);
    draw_line(fb, cx + dir * 3, by - 17, cx + dir * 1, by - 8, 2, 0xFF8838);
    fill_circle(fb, cx + dir * 11, by - 11, 3, 0xFF6B2B);
    fill_circle(fb, cx + dir * 12, by - 11, 1, 0xFFF7B8);
}

/// 2. Censer Wisp: ornate pointed-spire gothic cathedral thurible leaking soul-fire (`32×44` px).
pub fn draw_censer_wisp(fb: &mut [u32], cx: i32, cy: i32, hurt: bool, tick: u32) {
    let bob = ((tick as f32 * 0.11).sin() * 6.0) as i32;
    let y = cy + bob;
    radial_glow(fb, cx, y, 48, 0xFF9F43, 66);

    // Swinging iron chain + S-curve ghostly incense smoke
    for ly in (y - 36..y - 16).step_by(8) {
        draw_ring(fb, cx, ly, 3, 1, 0x706A87, 220);
    }
    for s in 0..3i32 {
        let drift = ((tick as f32 * 0.12 + s as f32).cos() * (5 + s * 3) as f32) as i32;
        fill_circle_alpha(fb, cx - drift, y - 22 - s * 9, 5 - s, 0xB0A8CC, 95 - s as u32 * 24);
    }

    let brass = if hurt { 0xFFFFFF } else { 0x9C753E };
    let brass_hi = if hurt { 0xFFFFFF } else { 0xE8C46E };
    // Pointed gothic censer spire + diamond vessel + lower finial
    fill_triangle(fb, cx - 12, y - 2, cx + 12, y - 2, cx, y - 22, INK);
    fill_triangle(fb, cx - 12, y + 2, cx + 12, y + 2, cx, y + 18, INK);
    fill_circle(fb, cx, y, 13, INK);
    fill_triangle(fb, cx - 9, y - 2, cx + 9, y - 2, cx, y - 18, brass);
    fill_triangle(fb, cx - 9, y + 2, cx + 9, y + 2, cx, y + 14, brass);
    fill_circle(fb, cx, y, 10, brass);
    fill_rounded_rect(fb, cx - 13, y - 3, 26, 6, 2, brass_hi);
    // Pierced soul-fire slots
    fill_circle(fb, cx, y, 5, 0xFF7426);
    fill_circle(fb, cx, y, 2, 0xFFF9C4);
}

/// 3. Shield Acolyte: tall mourning cathedral sentinel (`42×58` px) with curved gothic tower-shield!
pub fn draw_shield_acolyte(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    facing_right: bool,
    hurt: bool,
    telegraph: bool,
    tick: u32,
) {
    let dir = if facing_right { 1 } else { -1 };
    let bob = ((tick / 16) % 2) as i32 * 2;
    fill_ellipse_alpha(fb, cx, by - 1, 22, 5, 0x030308, 170);
    if telegraph {
        radial_glow(fb, cx + dir * 10, by - 32, 46, 0xFF8838, 68);
    }

    let robe = if hurt { 0xFFFFFF } else { 0x31243D };
    let robe_hi = if hurt { 0xFFFFFF } else { 0x564169 };
    // Flowing bell-shaped mourning vestments + tall pointed penitent hood
    fill_triangle(fb, cx - 18, by - 2, cx + 16, by - 2, cx - dir * 4, by - 58 + bob, INK);
    fill_triangle(fb, cx - 15, by - 4, cx + 13, by - 4, cx - dir * 4, by - 54 + bob, robe);
    fill_triangle(fb, cx - 14, by - 4, cx, by - 4, cx - dir * 5, by - 50 + bob, robe_hi);
    // Shadowed iron face-cowl + burning eye
    fill_circle(fb, cx + dir * 3, by - 38 + bob, 6, INK);
    fill_circle(
        fb,
        cx + dir * 6,
        by - 38 + bob,
        2,
        if telegraph { 0xFFFFFF } else { 0xFF7B29 },
    );

    // Tall Sculpted Gothic Tower-Shield held on FRONT face!
    let sx = cx + dir * 16 + if telegraph { dir * 4 } else { 0 };
    fill_rounded_rect(fb, sx - 8, by - 50, 16, 49, 5, INK);
    fill_rounded_rect(
        fb,
        sx - 5,
        by - 47,
        10,
        43,
        3,
        if hurt { 0xFFFFFF } else { 0x5E6882 },
    );
    // Embossed silver cathedral cross & rivets on shield face
    fill_rect(fb, sx - 1, by - 43, 3, 34, 0xB8C6E0);
    fill_rect(fb, sx - 4, by - 34, 9, 3, 0xB8C6E0);
    fill_circle(fb, sx, by - 45, 1, GOLD);
    fill_circle(fb, sx, by - 8, 1, GOLD);
}

/// 4. Kiln Brute: hulking horned basalt-and-iron furnace colossus (`64×62` px — organic & menacing!).
pub fn draw_kiln_brute(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    hurt: bool,
    telegraph: bool,
    tick: u32,
) {
    let lift = if telegraph {
        -6
    } else {
        ((tick / 18) % 2) as i32 * 2
    };
    fill_ellipse_alpha(fb, cx, by - 1, 34, 6, 0x030308, 185);
    radial_glow(
        fb,
        cx,
        by - 32 + lift,
        if telegraph { 72 } else { 48 },
        0xFF6B2B,
        if telegraph { 96 } else { 52 },
    );

    let basalt = if hurt { 0xFFFFFF } else { 0x2B2836 };
    let basalt_hi = if hurt { 0xFFFFFF } else { 0x4D485C };
    let fire = if telegraph { 0xFFF2A6 } else { 0xFF7426 };

    // Pillar legs
    fill_rounded_rect(fb, cx - 22, by - 20, 16, 20, 5, INK);
    fill_rounded_rect(fb, cx + 6, by - 20, 16, 20, 5, INK);
    fill_rounded_rect(fb, cx - 19, by - 18, 10, 16, 3, basalt);
    fill_rounded_rect(fb, cx + 9, by - 18, 10, 16, 3, basalt);

    // Massive hunched rounded boulder torso + sloped spiked pauldrons
    fill_circle(fb, cx, by - 36 + lift, 25, INK);
    fill_circle(fb, cx - 17, by - 38 + lift, 15, INK);
    fill_circle(fb, cx + 17, by - 38 + lift, 15, INK);
    fill_circle(fb, cx, by - 36 + lift, 22, basalt);
    fill_circle(fb, cx - 16, by - 38 + lift, 12, basalt_hi);
    fill_circle(fb, cx + 16, by - 38 + lift, 12, basalt);
    // Iron shoulder horns
    fill_triangle(fb, cx - 26, by - 44 + lift, cx - 18, by - 48 + lift, cx - 32, by - 58 + lift, INK);
    fill_triangle(fb, cx + 26, by - 44 + lift, cx + 18, by - 48 + lift, cx + 32, by - 58 + lift, INK);

    // Recessed glowing iron furnace ribcage grate!
    fill_rounded_rect(fb, cx - 13, by - 42 + lift, 26, 18, 5, 0x12070A);
    fill_rounded_rect(fb, cx - 10, by - 39 + lift, 20, 12, 4, fire);
    for gx in (cx - 7..=cx + 7).step_by(5) {
        fill_rect(fb, gx, by - 41 + lift, 2, 16, 0x17090E);
    }

    // Recessed iron helm visor + burning eyes
    fill_rounded_rect(fb, cx - 10, by - 55 + lift, 20, 11, 4, INK);
    fill_circle(fb, cx - 4, by - 50 + lift, 2, 0xFFF7B8);
    fill_circle(fb, cx + 4, by - 50 + lift, 2, 0xFFF7B8);

    // Heavy gorilla-like stone smash arms & iron wrist shackles
    let arm_y = if telegraph { by - 50 } else { by - 22 };
    for sgn in [-1, 1] {
        draw_line(fb, cx + sgn * 20, by - 38 + lift, cx + sgn * 27, arm_y, 9, INK);
        draw_line(fb, cx + sgn * 20, by - 38 + lift, cx + sgn * 27, arm_y, 6, basalt_hi);
        fill_circle(fb, cx + sgn * 28, arm_y + 3, 8, INK);
        fill_circle(fb, cx + sgn * 28, arm_y + 3, 5, basalt);
    }
}

/// 5. Act I Boss: THE KILN WARDEN (`92×86` px tragic towering chained cathedral knight!).
pub fn draw_kiln_warden(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    hurt: bool,
    telegraph: bool,
    tick: u32,
) {
    let squash = if telegraph {
        7
    } else {
        ((tick / 16) % 2) as i32 * 2
    };
    fill_ellipse_alpha(fb, cx, by - 1, 46, 7, 0x030308, 195);
    radial_glow(
        fb,
        cx,
        by - 44 + squash,
        if telegraph { 96 } else { 72 },
        0xFF6B2B,
        if telegraph { 98 } else { 56 },
    );

    // Billowing tattered crimson-ash cathedral mantle
    let sway = ((tick as f32 * 0.10).sin() * 6.0) as i32;
    fill_triangle(
        fb,
        cx - 38 + sway,
        by - 3,
        cx + 38 + sway,
        by - 3,
        cx,
        by - 66 + squash,
        0x1A0B12,
    );
    fill_triangle(
        fb,
        cx - 32 + sway,
        by - 5,
        cx + 32 + sway,
        by - 5,
        cx,
        by - 62 + squash,
        0x3D1522,
    );

    // Colossal Chained Crescent Cathedral Poleaxe
    let hx = cx + 38;
    let tilt = if telegraph { -14 } else { 2 };
    draw_line(fb, hx - 4, by - 3, hx + tilt, by - 96 + squash, 5, INK);
    draw_line(fb, hx - 4, by - 3, hx + tilt, by - 96 + squash, 3, 0x8F8AA6);
    // Crescent halberd axe-head + top spike
    fill_triangle(
        fb,
        hx + tilt,
        by - 92 + squash,
        hx + tilt,
        by - 62 + squash,
        hx + tilt + 22,
        by - 77 + squash,
        INK,
    );
    fill_triangle(
        fb,
        hx + tilt + 2,
        by - 89 + squash,
        hx + tilt + 2,
        by - 65 + squash,
        hx + tilt + 19,
        by - 77 + squash,
        0xD0D8EB,
    );
    fill_triangle(
        fb,
        hx + tilt - 3,
        by - 94 + squash,
        hx + tilt + 3,
        by - 94 + squash,
        hx + tilt,
        by - 110 + squash,
        0xE6EEF8,
    );

    let armor = if hurt { 0xFFFFFF } else { 0x3D394D };
    let armor_hi = if hurt { 0xFFFFFF } else { 0x6D6785 };
    let trim = if telegraph { 0xFFF2A6 } else { GOLD };
    let fire = if telegraph || (tick / 6) % 2 == 0 {
        0xFF8838
    } else {
        0xD94B26
    };

    // Armored greaves
    fill_rounded_rect(fb, cx - 22, by - 26, 15, 26, 4, INK);
    fill_rounded_rect(fb, cx + 7, by - 26, 15, 26, 4, INK);
    fill_rounded_rect(fb, cx - 19, by - 24, 9, 22, 3, armor);
    fill_rounded_rect(fb, cx + 10, by - 24, 9, 22, 3, armor);

    // Armored cuirass + glowing furnace core + gothic pauldrons
    fill_rounded_rect(fb, cx - 24, by - 62 + squash, 48, 38, 8, INK);
    fill_rounded_rect(fb, cx - 21, by - 59 + squash, 42, 32, 6, armor);
    fill_circle(fb, cx - 24, by - 54 + squash, 13, INK);
    fill_circle(fb, cx + 24, by - 54 + squash, 13, INK);
    fill_circle(fb, cx - 23, by - 54 + squash, 10, armor_hi);
    fill_circle(fb, cx + 23, by - 54 + squash, 10, armor);
    // Glowing kiln heart behind iron ribs
    fill_circle(fb, cx, by - 44 + squash, 10, INK);
    fill_circle(fb, cx, by - 44 + squash, 7, fire);
    fill_circle(fb, cx, by - 44 + squash, 3, 0xFFF7C2);
    draw_ring(fb, cx, by - 44 + squash, 10, 2, trim, 230);

    // Crowned Gothic Great-Helm + burning visor slit!
    fill_rounded_rect(fb, cx - 13, by - 80 + squash, 26, 22, 6, INK);
    fill_rounded_rect(fb, cx - 10, by - 77 + squash, 20, 16, 4, armor_hi);
    for &ox in &[-9, 0, 9] {
        fill_triangle(
            fb,
            cx + ox - 3,
            by - 79 + squash,
            cx + ox + 3,
            by - 79 + squash,
            cx + ox,
            by - 91 + squash,
            trim,
        );
    }
    fill_rect(fb, cx - 7, by - 70 + squash, 14, 4, fire);
    fill_rect(fb, cx - 4, by - 69 + squash, 8, 2, 0xFFF7C2);
}

pub fn draw_soul_orb_icon(fb: &mut [u32], x: i32, y: i32) {
    radial_glow(fb, x + 10, y + 10, 16, 0x38D1FF, 84);
    fill_circle(fb, x + 10, y + 10, 8, INK);
    fill_circle(fb, x + 10, y + 10, 6, 0x2CB6F2);
    fill_circle(fb, x + 8, y + 8, 2, 0xFFFFFF);
}

pub fn draw_heart_potion_icon(fb: &mut [u32], x: i32, y: i32) {
    fill_circle(fb, x + 10, y + 12, 8, INK);
    fill_circle(fb, x + 10, y + 12, 6, 0xFF477E);
    fill_rect(fb, x + 7, y + 2, 6, 4, 0xD4B07A);
    fill_circle(fb, x + 8, y + 9, 2, 0xFFD2E2);
}

pub fn draw_door_emblem(fb: &mut [u32], ex: i32, ey: i32, dest_kind: RoomKind, glow_c: u32) {
    match dest_kind {
        RoomKind::Boss => {
            radial_glow(fb, ex, ey, 26, 0xFF2E4C, 68);
            fill_circle(fb, ex, ey - 2, 11, INK);
            fill_circle(fb, ex, ey - 2, 9, 0xE8E0D5);
            fill_rounded_rect(fb, ex - 6, ey + 5, 12, 6, 2, 0xE8E0D5);
            fill_circle(fb, ex - 4, ey - 3, 2, glow_c);
            fill_circle(fb, ex + 4, ey - 3, 2, glow_c);
        }
        RoomKind::Treasure => {
            radial_glow(fb, ex, ey, 24, 0xFFD23F, 56);
            fill_rounded_rect(fb, ex - 11, ey - 6, 22, 14, 3, INK);
            fill_rounded_rect(fb, ex - 9, ey - 4, 18, 10, 2, GOLD);
            fill_circle(fb, ex, ey - 1, 2, 0xFFF7B8);
        }
        _ => {}
    }
}

pub fn draw_pedestal(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    kind: PedestalKind,
    price: u32,
    gold: u32,
    tick: u32,
) {
    fill_ellipse_alpha(fb, cx, by - 1, 22, 4, 0x030308, 155);
    fill_rounded_rect(fb, cx - 18, by - 22, 36, 22, 3, INK);
    fill_rounded_rect(fb, cx - 15, by - 19, 30, 17, 2, 0x322E47);
    fill_rounded_rect(fb, cx - 21, by - 25, 42, 6, 2, 0x6E678A);

    let bob = ((tick as f32 * 0.09).sin() * 5.0) as i32;
    let iy = by - 56 + bob;
    let glow = match kind {
        PedestalKind::Relic(it) => it.color(),
        PedestalKind::HeartPotion => 0xFF5A8A,
        PedestalKind::SoulOrb => 0x5CEBFF,
    };
    radial_glow(fb, cx, iy + 10, 42, glow, 78);
    match kind {
        PedestalKind::Relic(it) => draw_item_icon(fb, cx - 10, iy, it),
        PedestalKind::HeartPotion => draw_heart_potion_icon(fb, cx - 10, iy),
        PedestalKind::SoulOrb => draw_soul_orb_icon(fb, cx - 10, iy),
    }

    if price > 0 {
        let pcol = if gold >= price { GOLD } else { 0xFF6B6B };
        draw_text_centered(fb, cx, by - 82, &format!("{price}G"), pcol, 2);
    }
}
