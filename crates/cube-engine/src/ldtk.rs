//! Zero-dependency LDtk 1.5.3 JSON exporter & runtime hot-reload loader for THE CUBE.
//! - Open `levels/act1.ldtk` in the free LDtk editor (https://ldtk.io) to visually edit any of
//!   the 25 Act I rooms (paint Solid/Platform/Spike tiles and move Bells, Urns, Enemies, etc.).
//! - Press F5 in-game to hot-reload `levels/act1.ldtk` without recompiling!

use crate::rooms::{EnemyKind, EnemySpawn, RoomTile, Urn};
use crate::types::{Bumper, GateLever, RimeBarrier};
use crate::world::WorldRoom;

fn sanitize_ident(id: usize, name: &str) -> String {
    let mut s = format!("Room_{id:02}_");
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            s.push(ch);
        } else if ch == ' ' || ch == '-' {
            s.push('_');
        }
    }
    s
}

fn enemy_kind_str(k: EnemyKind) -> &'static str {
    match k {
        EnemyKind::AshHusk => "AshHusk",
        EnemyKind::CenserWisp => "CenserWisp",
        EnemyKind::ShieldAcolyte => "ShieldAcolyte",
        EnemyKind::KilnBrute => "KilnBrute",
        EnemyKind::KilnWarden => "KilnWarden",
    }
}

fn parse_enemy_kind(s: &str) -> EnemyKind {
    match s {
        "CenserWisp" => EnemyKind::CenserWisp,
        "ShieldAcolyte" => EnemyKind::ShieldAcolyte,
        "KilnBrute" => EnemyKind::KilnBrute,
        "KilnWarden" => EnemyKind::KilnWarden,
        _ => EnemyKind::AshHusk,
    }
}

/// Export all 25 Act I rooms into a valid LDtk 1.5.3 project JSON file (`levels/act1.ldtk`).
pub fn export_act1_ldtk(rooms: &[WorldRoom]) -> String {
    let mut out = String::with_capacity(64 * 1024);
    out.push_str("{\n");
    out.push_str("  \"__header__\": { \"fileType\": \"LDtk Project JSON\", \"app\": \"LDtk\", \"appVersion\": \"1.5.3\" },\n");
    out.push_str("  \"jsonVersion\": \"1.5.3\",\n");
    out.push_str("  \"worldLayout\": \"Free\",\n");
    out.push_str("  \"worldGridWidth\": 480,\n");
    out.push_str("  \"worldGridHeight\": 272,\n");
    out.push_str("  \"defaultGridSize\": 16,\n");
    out.push_str("  \"bgColor\": \"#120E1D\",\n");
    out.push_str("  \"defaultLevelBgColor\": \"#1A152B\",\n");
    out.push_str("  \"defs\": {\n");
    out.push_str("    \"layers\": [\n");
    out.push_str("      {\n");
    out.push_str("        \"__type\": \"IntGrid\", \"identifier\": \"Tiles\", \"type\": \"IntGrid\", \"uid\": 1, \"gridSize\": 16,\n");
    out.push_str("        \"intGridValues\": [\n");
    out.push_str("          { \"value\": 1, \"identifier\": \"Solid\", \"color\": \"#4A4668\" },\n");
    out.push_str("          { \"value\": 2, \"identifier\": \"Platform\", \"color\": \"#8A6D4F\" },\n");
    out.push_str("          { \"value\": 3, \"identifier\": \"Spike\", \"color\": \"#D94B5C\" }\n");
    out.push_str("        ]\n");
    out.push_str("      },\n");
    out.push_str("      { \"__type\": \"Entities\", \"identifier\": \"Entities\", \"type\": \"Entities\", \"uid\": 2, \"gridSize\": 16 }\n");
    out.push_str("    ],\n");
    out.push_str("    \"entities\": [\n");
    out.push_str("      { \"identifier\": \"Enemy\", \"uid\": 10, \"width\": 16, \"height\": 24, \"color\": \"#E05263\" },\n");
    out.push_str("      { \"identifier\": \"Bell\", \"uid\": 11, \"width\": 24, \"height\": 24, \"color\": \"#FFD23F\" },\n");
    out.push_str("      { \"identifier\": \"Urn\", \"uid\": 12, \"width\": 16, \"height\": 16, \"color\": \"#C99A49\" },\n");
    out.push_str("      { \"identifier\": \"Lever\", \"uid\": 13, \"width\": 16, \"height\": 24, \"color\": \"#7CF3FF\" },\n");
    out.push_str("      { \"identifier\": \"Barrier\", \"uid\": 14, \"width\": 20, \"height\": 96, \"color\": \"#5CEBFF\" },\n");
    out.push_str("      { \"identifier\": \"Shrine\", \"uid\": 15, \"width\": 24, \"height\": 32, \"color\": \"#57E37A\" },\n");
    out.push_str("      { \"identifier\": \"Ashton\", \"uid\": 16, \"width\": 16, \"height\": 28, \"color\": \"#FF8C9E\" },\n");
    out.push_str("      { \"identifier\": \"Merchant\", \"uid\": 17, \"width\": 24, \"height\": 32, \"color\": \"#FFE27A\" },\n");
    out.push_str("      { \"identifier\": \"Torch\", \"uid\": 18, \"width\": 8, \"height\": 16, \"color\": \"#FF9F43\" }\n");
    out.push_str("    ]\n");
    out.push_str("  },\n");
    out.push_str("  \"levels\": [\n");

    for (idx, r) in rooms.iter().enumerate() {
        let ident = sanitize_ident(r.id, r.name);
        let wx = (r.gx + 3) * 512;
        let wy = (r.gy + 2) * 304;
        let px_w = r.w * 16;
        let px_h = r.h * 16;

        out.push_str("    {\n");
        out.push_str(&format!(
            "      \"identifier\": \"{ident}\", \"uid\": {}, \"worldX\": {wx}, \"worldY\": {wy}, \"pxWid\": {px_w}, \"pxHei\": {px_h},\n",
            100 + r.id
        ));
        out.push_str("      \"layerInstances\": [\n");

        // 1. Entities layer
        out.push_str(&format!(
            "        {{ \"__identifier\": \"Entities\", \"__type\": \"Entities\", \"__cWid\": {}, \"__cHei\": {}, \"__gridSize\": 16, \"entityInstances\": [\n",
            r.w, r.h
        ));
        let mut ents: Vec<String> = Vec::new();
        for e in &r.spawns {
            ents.push(format!(
                "          {{ \"__identifier\": \"Enemy\", \"px\": [{}, {}], \"width\": 16, \"height\": 24, \"fieldInstances\": [{{ \"__identifier\": \"kind\", \"__value\": \"{}\" }}] }}",
                e.x.round() as i32, e.y.round() as i32, enemy_kind_str(e.kind)
            ));
        }
        for b in &r.bumpers {
            ents.push(format!(
                "          {{ \"__identifier\": \"Bell\", \"px\": [{}, {}], \"width\": {}, \"height\": {}, \"fieldInstances\": [] }}",
                b.x.round() as i32, b.y.round() as i32, (b.r * 2.0).round() as i32, (b.r * 2.0).round() as i32
            ));
        }
        for u in &r.urns {
            ents.push(format!(
                "          {{ \"__identifier\": \"Urn\", \"px\": [{}, {}], \"width\": 16, \"height\": 16, \"fieldInstances\": [] }}",
                u.x.round() as i32, u.y.round() as i32
            ));
        }
        for lv in &r.levers {
            ents.push(format!(
                "          {{ \"__identifier\": \"Lever\", \"px\": [{}, {}], \"width\": 16, \"height\": 24, \"fieldInstances\": [{{ \"__identifier\": \"flag_id\", \"__value\": {} }}] }}",
                lv.x.round() as i32, lv.y.round() as i32, lv.flag_id
            ));
        }
        for bar in &r.barriers {
            ents.push(format!(
                "          {{ \"__identifier\": \"Barrier\", \"px\": [{}, {}], \"width\": {}, \"height\": {}, \"fieldInstances\": [{{ \"__identifier\": \"id\", \"__value\": {} }}] }}",
                bar.x.round() as i32, bar.y.round() as i32, bar.w.round() as i32, bar.h.round() as i32, bar.id
            ));
        }
        if let Some((x, y)) = r.shrine {
            ents.push(format!(
                "          {{ \"__identifier\": \"Shrine\", \"px\": [{}, {}], \"width\": 24, \"height\": 32, \"fieldInstances\": [] }}",
                x.round() as i32, y.round() as i32
            ));
        }
        if let Some((x, y)) = r.ashton {
            ents.push(format!(
                "          {{ \"__identifier\": \"Ashton\", \"px\": [{}, {}], \"width\": 16, \"height\": 28, \"fieldInstances\": [] }}",
                x.round() as i32, y.round() as i32
            ));
        }
        if let Some((x, y)) = r.merchant {
            ents.push(format!(
                "          {{ \"__identifier\": \"Merchant\", \"px\": [{}, {}], \"width\": 24, \"height\": 32, \"fieldInstances\": [] }}",
                x.round() as i32, y.round() as i32
            ));
        }
        for &(tx, ty) in &r.torches {
            ents.push(format!(
                "          {{ \"__identifier\": \"Torch\", \"px\": [{tx}, {ty}], \"width\": 8, \"height\": 16, \"fieldInstances\": [] }}"
            ));
        }
        out.push_str(&ents.join(",\n"));
        if !ents.is_empty() {
            out.push('\n');
        }
        out.push_str("        ] },\n");

        // 2. IntGrid Tiles layer
        out.push_str(&format!(
            "        {{ \"__identifier\": \"Tiles\", \"__type\": \"IntGrid\", \"__cWid\": {}, \"__cHei\": {}, \"__gridSize\": 16, \"intGridCsv\": [",
            r.w, r.h
        ));
        for (ti, &t) in r.tiles.iter().enumerate() {
            if ti > 0 {
                out.push(',');
            }
            let v = match t {
                RoomTile::Air => '0',
                RoomTile::Solid => '1',
                RoomTile::Platform => '2',
                RoomTile::Spike => '3',
            };
            out.push(v);
        }
        out.push_str("] }\n");
        out.push_str("      ]\n");
        out.push_str(if idx + 1 < rooms.len() { "    },\n" } else { "    }\n" });
    }

    out.push_str("  ]\n}\n");
    out
}

// --- Tiny zero-dependency JSON scanner tailored for LDtk level/layer/entity blocks ---

fn find_matching(bytes: &[u8], open_idx: usize, open_ch: u8, close_ch: u8) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    for i in open_idx..bytes.len() {
        let b = bytes[i];
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        if b == b'"' {
            in_str = true;
        } else if b == open_ch {
            depth += 1;
        } else if b == close_ch {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

fn split_array_objects(arr_slice: &str) -> Vec<&str> {
    let b = arr_slice.as_bytes();
    let mut res = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'{' {
            if let Some(end) = find_matching(b, i, b'{', b'}') {
                res.push(&arr_slice[i..=end]);
                i = end + 1;
                continue;
            }
        }
        i += 1;
    }
    res
}

fn json_str_field<'a>(obj: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{key}\"");
    let start = obj.find(&pat)? + pat.len();
    let rest = &obj[start..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let body = &after[1..];
    let end = body.find('"')?;
    Some(&body[..end])
}

fn json_int_field(obj: &str, key: &str) -> Option<i32> {
    let pat = format!("\"{key}\"");
    let start = obj.find(&pat)? + pat.len();
    let rest = &obj[start..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let end = after
        .find(|c: char| !c.is_ascii_digit() && c != '-')
        .unwrap_or(after.len());
    after[..end].parse::<i32>().ok()
}

fn json_array_slice<'a>(obj: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{key}\"");
    let start = obj.find(&pat)? + pat.len();
    let rest = &obj[start..];
    let lb = rest.find('[')?;
    let rb = find_matching(rest.as_bytes(), lb, b'[', b']')?;
    Some(&rest[lb + 1..rb])
}

fn parse_room_id(ident: &str) -> Option<usize> {
    let rest = ident.strip_prefix("Room_")?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<usize>().ok()
}

/// Apply tile & entity overrides from an LDtk JSON string onto the live `rooms` array.
/// Returns the number of rooms updated.
pub fn apply_ldtk_overrides(rooms: &mut [WorldRoom], json: &str) -> Result<usize, String> {
    let levels_arr = json_array_slice(json, "levels")
        .ok_or_else(|| "LDtk JSON missing \"levels\" array".to_string())?;
    let level_objs = split_array_objects(levels_arr);
    let mut updated = 0usize;

    for (fallback_idx, lv) in level_objs.iter().enumerate() {
        let room_idx = json_str_field(lv, "identifier")
            .and_then(parse_room_id)
            .unwrap_or(fallback_idx);
        let Some(room) = rooms.get_mut(room_idx) else {
            continue;
        };
        let Some(layers_arr) = json_array_slice(lv, "layerInstances") else {
            continue;
        };

        for layer in split_array_objects(layers_arr) {
            let ltype = json_str_field(layer, "__type").unwrap_or("");
            if ltype == "IntGrid" {
                if let Some(csv) = json_array_slice(layer, "intGridCsv") {
                    let cw = json_int_field(layer, "__cWid").unwrap_or(room.w as i32).max(1) as usize;
                    let ch = json_int_field(layer, "__cHei").unwrap_or(room.h as i32).max(1) as usize;
                    let parsed: Vec<RoomTile> = csv
                        .split(',')
                        .filter_map(|s| s.trim().parse::<u8>().ok())
                        .map(|v| match v {
                            1 => RoomTile::Solid,
                            2 => RoomTile::Platform,
                            3 => RoomTile::Spike,
                            _ => RoomTile::Air,
                        })
                        .collect();
                    if parsed.len() == cw * ch {
                        room.w = cw;
                        room.h = ch;
                        room.tiles = parsed;
                    }
                }
            } else if ltype == "Entities" {
                if let Some(ents_arr) = json_array_slice(layer, "entityInstances") {
                    let mut spawns = Vec::new();
                    let mut bumpers = Vec::new();
                    let mut urns = Vec::new();
                    let mut levers = Vec::new();
                    let mut barriers = Vec::new();
                    let mut torches = Vec::new();
                    let mut shrine = None;
                    let mut ashton = None;
                    let mut merchant = None;

                    for ent in split_array_objects(ents_arr) {
                        let eid = json_str_field(ent, "__identifier").unwrap_or("");
                        let Some(px_slice) = json_array_slice(ent, "px") else {
                            continue;
                        };
                        let coords: Vec<f32> = px_slice
                            .split(',')
                            .filter_map(|s| s.trim().parse::<f32>().ok())
                            .collect();
                        if coords.len() < 2 {
                            continue;
                        }
                        let (ex, ey) = (coords[0], coords[1]);
                        match eid {
                            "Enemy" => {
                                let k = json_str_field(ent, "__value")
                                    .map(parse_enemy_kind)
                                    .unwrap_or(EnemyKind::AshHusk);
                                spawns.push(EnemySpawn { kind: k, x: ex, y: ey, is_elite: false });
                            }
                            "Bell" => {
                                let w = json_int_field(ent, "width").unwrap_or(24) as f32;
                                bumpers.push(Bumper { x: ex, y: ey, r: (w * 0.5).max(8.0), hit_flash: 0 });
                            }
                            "Urn" => {
                                urns.push(Urn { x: ex, y: ey, broken: false });
                            }
                            "Lever" => {
                                let fid = json_int_field(ent, "__value").unwrap_or(0) as u8;
                                levers.push(GateLever { x: ex, y: ey, flag_id: fid });
                            }
                            "Barrier" => {
                                let w = json_int_field(ent, "width").unwrap_or(20) as f32;
                                let h = json_int_field(ent, "height").unwrap_or(96) as f32;
                                let bid = json_int_field(ent, "__value").unwrap_or(0) as u8;
                                barriers.push(RimeBarrier {
                                    id: bid,
                                    x: ex,
                                    y: ey,
                                    w,
                                    h,
                                    broken: false,
                                    shake: 0,
                                });
                            }
                            "Shrine" => shrine = Some((ex, ey)),
                            "Ashton" => ashton = Some((ex, ey)),
                            "Merchant" => merchant = Some((ex, ey)),
                            "Torch" => torches.push((ex.round() as i32, ey.round() as i32)),
                            _ => {}
                        }
                    }

                    room.spawns = spawns;
                    room.bumpers = bumpers;
                    room.urns = urns;
                    room.levers = levers;
                    room.barriers = barriers;
                    room.torches = torches;
                    room.shrine = shrine;
                    room.ashton = ashton;
                    room.merchant = merchant;
                }
            }
        }
        updated += 1;
    }

    Ok(updated)
}
