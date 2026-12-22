//! Zero-dependency LDtk 1.5.3 JSON exporter & runtime hot-reload loader for THE CUBE.
//! - Open `levels/act1.ldtk` in the free LDtk editor (https://ldtk.io) to visually edit any of
//!   the 10 Act I rooms (paint Solid/Platform/Spike tiles and move Bells, Urns, Enemies, etc.).
//! - Press F5 in-game to hot-reload `levels/act1.ldtk` without recompiling!

use crate::items::ItemId;
use crate::rooms::{EnemyKind, EnemySpawn, Pedestal, PedestalKind, RoomTile, Urn};
use crate::types::{Bumper, GateLever, RimeBarrier};
use crate::world::{DoorLink, DoorSide, WorldRoom};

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

fn pedestal_kind_str(k: PedestalKind) -> &'static str {
    match k {
        PedestalKind::SoulOrb => "SoulOrb",
        PedestalKind::Relic(ItemId::RimeHeart) => "RimeHeart",
        PedestalKind::Relic(ItemId::QuicksilverGlaze) => "QuicksilverGlaze",
        PedestalKind::Relic(ItemId::IroncladRime) => "IroncladRime",
        PedestalKind::Relic(ItemId::BellClapper) => "BellClapper",
        PedestalKind::Relic(ItemId::GlacierCore) => "GlacierCore",
        PedestalKind::Relic(ItemId::MirrorShades) => "MirrorShades",
        PedestalKind::Relic(ItemId::GildedFrost) => "GildedFrost",
        PedestalKind::Relic(ItemId::SpireKeystone) => "SpireKeystone",
    }
}

fn parse_pedestal_kind(s: &str) -> PedestalKind {
    match s {
        "RimeHeart" => PedestalKind::Relic(ItemId::RimeHeart),
        "QuicksilverGlaze" => PedestalKind::Relic(ItemId::QuicksilverGlaze),
        "IroncladRime" => PedestalKind::Relic(ItemId::IroncladRime),
        "BellClapper" => PedestalKind::Relic(ItemId::BellClapper),
        "GlacierCore" => PedestalKind::Relic(ItemId::GlacierCore),
        "MirrorShades" => PedestalKind::Relic(ItemId::MirrorShades),
        "GildedFrost" => PedestalKind::Relic(ItemId::GildedFrost),
        "SpireKeystone" => PedestalKind::Relic(ItemId::SpireKeystone),
        _ => PedestalKind::SoulOrb,
    }
}

fn door_side_str(s: DoorSide) -> &'static str {
    match s {
        DoorSide::Left => "Left",
        DoorSide::Right => "Right",
        DoorSide::Up => "Up",
        DoorSide::Down => "Down",
    }
}

fn parse_door_side(s: &str) -> Option<DoorSide> {
    match s {
        "Left" => Some(DoorSide::Left),
        "Right" => Some(DoorSide::Right),
        "Up" => Some(DoorSide::Up),
        "Down" => Some(DoorSide::Down),
        _ => None,
    }
}

fn make_iid(seed: usize) -> String {
    format!("00000000-0000-4000-8000-{:012x}", seed + 1)
}

fn entity_def_json(
    ident: &str,
    uid: u32,
    w: u32,
    h: u32,
    color: &str,
    field_defs: &str,
) -> String {
    format!(
        "      {{ \"identifier\": \"{ident}\", \"uid\": {uid}, \"tags\": [], \"exportToToc\": false, \"allowOutOfBounds\": false, \"doc\": null, \"width\": {w}, \"height\": {h}, \"resizableX\": false, \"resizableY\": false, \"minWidth\": null, \"maxWidth\": null, \"minHeight\": null, \"maxHeight\": null, \"keepAspectRatio\": false, \"tileOpacity\": 1, \"fillOpacity\": 1, \"lineOpacity\": 1, \"hollow\": false, \"color\": \"{color}\", \"renderMode\": \"Rectangle\", \"showName\": true, \"tilesetId\": null, \"tileRenderMode\": \"FitInside\", \"tileRect\": null, \"uiTileRect\": null, \"nineSliceBorders\": [], \"maxCount\": 0, \"limitScope\": \"PerLevel\", \"limitBehavior\": \"MoveLastOne\", \"pivotX\": 0.5, \"pivotY\": 1, \"fieldDefs\": [{field_defs}] }}"
    )
}

/// Export all 10 Act I rooms into a schema-complete LDtk 1.5.3 project JSON file (`levels/act1.ldtk`).
pub fn export_act1_ldtk(rooms: &[WorldRoom]) -> String {
    let mut out = String::with_capacity(128 * 1024);
    out.push_str("{\n");
    out.push_str("  \"__header__\": { \"fileType\": \"LDtk Project JSON\", \"app\": \"LDtk\", \"doc\": \"https://ldtk.io/json\", \"schema\": \"https://ldtk.io/files/JSON_SCHEMA.json\", \"appAuthor\": \"Sebastien 'deepnight' Benard\", \"appVersion\": \"1.5.3\", \"url\": \"https://ldtk.io\" },\n");
    out.push_str("  \"iid\": \"11111111-1111-4111-8111-111111111111\",\n");
    out.push_str("  \"jsonVersion\": \"1.5.3\",\n");
    out.push_str("  \"appBuildId\": 473703,\n");
    out.push_str("  \"nextUid\": 500,\n");
    out.push_str("  \"identifierStyle\": \"Capitalize\",\n");
    out.push_str("  \"toc\": [],\n");
    out.push_str("  \"worldLayout\": \"Free\",\n");
    out.push_str("  \"worldGridWidth\": 480,\n");
    out.push_str("  \"worldGridHeight\": 272,\n");
    out.push_str("  \"defaultLevelWidth\": 480,\n");
    out.push_str("  \"defaultLevelHeight\": 272,\n");
    out.push_str("  \"defaultPivotX\": 0,\n");
    out.push_str("  \"defaultPivotY\": 0,\n");
    out.push_str("  \"defaultGridSize\": 16,\n");
    out.push_str("  \"defaultEntityWidth\": 16,\n");
    out.push_str("  \"defaultEntityHeight\": 16,\n");
    out.push_str("  \"bgColor\": \"#120E1D\",\n");
    out.push_str("  \"defaultLevelBgColor\": \"#1A152B\",\n");
    out.push_str("  \"minifyJson\": false,\n");
    out.push_str("  \"externalLevels\": false,\n");
    out.push_str("  \"exportTiled\": false,\n");
    out.push_str("  \"simplifiedExport\": false,\n");
    out.push_str("  \"imageExportMode\": \"None\",\n");
    out.push_str("  \"exportLevelBg\": true,\n");
    out.push_str("  \"pngCompressionLevel\": 3,\n");
    out.push_str("  \"backupOnSave\": false,\n");
    out.push_str("  \"backupLimit\": 10,\n");
    out.push_str("  \"backupRelPath\": null,\n");
    out.push_str("  \"levelNamePattern\": \"Room_%idx\",\n");
    out.push_str("  \"tutorialDesc\": null,\n");
    out.push_str("  \"customCommands\": [],\n");
    out.push_str("  \"flags\": [],\n");
    out.push_str("  \"defs\": {\n");
    out.push_str("    \"layers\": [\n");
    out.push_str("      {\n");
    out.push_str("        \"__type\": \"Entities\", \"identifier\": \"Entities\", \"type\": \"Entities\", \"uid\": 2, \"doc\": null, \"uiColor\": null, \"gridSize\": 16, \"guideGridWid\": 0, \"guideGridHei\": 0, \"displayOpacity\": 1, \"inactiveOpacity\": 0.6, \"hideInList\": false, \"hideFieldsWhenInactive\": true, \"canSelectWhenInactive\": true, \"renderInWorldView\": true, \"pxOffsetX\": 0, \"pxOffsetY\": 0, \"parallaxFactorX\": 0, \"parallaxFactorY\": 0, \"parallaxScaling\": true, \"requiredTags\": [], \"excludedTags\": [], \"autoTilesKilledByOtherLayerUid\": null, \"uiFilterTags\": [], \"useAsyncRender\": false, \"intGridValues\": [], \"intGridValuesGroups\": [], \"autoRuleGroups\": [], \"autoSourceLayerDefUid\": null, \"tilesetDefUid\": null, \"tilePivotX\": 0, \"tilePivotY\": 0, \"biomeFieldUid\": null\n");
    out.push_str("      },\n");
    out.push_str("      {\n");
    out.push_str("        \"__type\": \"IntGrid\", \"identifier\": \"Tiles\", \"type\": \"IntGrid\", \"uid\": 1, \"doc\": null, \"uiColor\": null, \"gridSize\": 16, \"guideGridWid\": 0, \"guideGridHei\": 0, \"displayOpacity\": 1, \"inactiveOpacity\": 1, \"hideInList\": false, \"hideFieldsWhenInactive\": false, \"canSelectWhenInactive\": true, \"renderInWorldView\": true, \"pxOffsetX\": 0, \"pxOffsetY\": 0, \"parallaxFactorX\": 0, \"parallaxFactorY\": 0, \"parallaxScaling\": true, \"requiredTags\": [], \"excludedTags\": [], \"autoTilesKilledByOtherLayerUid\": null, \"uiFilterTags\": [], \"useAsyncRender\": false,\n");
    out.push_str("        \"intGridValues\": [\n");
    out.push_str("          { \"value\": 1, \"identifier\": \"Solid\", \"color\": \"#4A4668\", \"tile\": null, \"groupUid\": 0 },\n");
    out.push_str("          { \"value\": 2, \"identifier\": \"Platform\", \"color\": \"#8A6D4F\", \"tile\": null, \"groupUid\": 0 },\n");
    out.push_str("          { \"value\": 3, \"identifier\": \"Spike\", \"color\": \"#D94B5C\", \"tile\": null, \"groupUid\": 0 },\n");
    out.push_str("          { \"value\": 4, \"identifier\": \"PrismSlash\", \"color\": \"#7CF3FF\", \"tile\": null, \"groupUid\": 0 },\n");
    out.push_str("          { \"value\": 5, \"identifier\": \"PrismBackslash\", \"color\": \"#5CEBFF\", \"tile\": null, \"groupUid\": 0 },\n");
    out.push_str("          { \"value\": 6, \"identifier\": \"KickerRight\", \"color\": \"#70FFDF\", \"tile\": null, \"groupUid\": 0 },\n");
    out.push_str("          { \"value\": 7, \"identifier\": \"KickerLeft\", \"color\": \"#57E37A\", \"tile\": null, \"groupUid\": 0 }\n");
    out.push_str("        ],\n");
    out.push_str("        \"intGridValuesGroups\": [], \"autoRuleGroups\": [], \"autoSourceLayerDefUid\": null, \"tilesetDefUid\": null, \"tilePivotX\": 0, \"tilePivotY\": 0, \"biomeFieldUid\": null\n");
    out.push_str("      }\n");
    out.push_str("    ],\n");
    let str_field = "{ \"identifier\": \"kind\", \"doc\": null, \"__type\": \"String\", \"uid\": 30, \"type\": \"F_String\", \"isArray\": false, \"canBeNull\": false, \"arrayMinLength\": null, \"arrayMaxLength\": null, \"editorDisplayMode\": \"ValueOnly\", \"editorDisplayScale\": 1, \"editorDisplayPos\": \"Above\", \"editorLinkStyle\": \"StraightArrow\", \"editorDisplayColor\": null, \"editorAlwaysShow\": false, \"editorShowInWorld\": true, \"editorCutLongValues\": true, \"editorTextSuffix\": null, \"editorTextPrefix\": null, \"useForSmartColor\": false, \"exportToToc\": false, \"searchable\": false, \"min\": null, \"max\": null, \"regex\": null, \"acceptFileTypes\": null, \"defaultOverride\": null, \"textLanguageMode\": null, \"symmetricalRef\": false, \"autoChainRef\": true, \"allowOutOfLevelRef\": true, \"allowedRefs\": \"OnlySame\", \"allowedRefsEntityUid\": null, \"allowedRefTags\": [], \"tilesetUid\": null }";
    let flag_field = "{ \"identifier\": \"flag_id\", \"doc\": null, \"__type\": \"Int\", \"uid\": 31, \"type\": \"F_Int\", \"isArray\": false, \"canBeNull\": false, \"arrayMinLength\": null, \"arrayMaxLength\": null, \"editorDisplayMode\": \"ValueOnly\", \"editorDisplayScale\": 1, \"editorDisplayPos\": \"Above\", \"editorLinkStyle\": \"StraightArrow\", \"editorDisplayColor\": null, \"editorAlwaysShow\": false, \"editorShowInWorld\": true, \"editorCutLongValues\": true, \"editorTextSuffix\": null, \"editorTextPrefix\": null, \"useForSmartColor\": false, \"exportToToc\": false, \"searchable\": false, \"min\": 0, \"max\": 7, \"regex\": null, \"acceptFileTypes\": null, \"defaultOverride\": null, \"textLanguageMode\": null, \"symmetricalRef\": false, \"autoChainRef\": true, \"allowOutOfLevelRef\": true, \"allowedRefs\": \"OnlySame\", \"allowedRefsEntityUid\": null, \"allowedRefTags\": [], \"tilesetUid\": null }";
    let bar_field = "{ \"identifier\": \"id\", \"doc\": null, \"__type\": \"Int\", \"uid\": 32, \"type\": \"F_Int\", \"isArray\": false, \"canBeNull\": false, \"arrayMinLength\": null, \"arrayMaxLength\": null, \"editorDisplayMode\": \"ValueOnly\", \"editorDisplayScale\": 1, \"editorDisplayPos\": \"Above\", \"editorLinkStyle\": \"StraightArrow\", \"editorDisplayColor\": null, \"editorAlwaysShow\": false, \"editorShowInWorld\": true, \"editorCutLongValues\": true, \"editorTextSuffix\": null, \"editorTextPrefix\": null, \"useForSmartColor\": false, \"exportToToc\": false, \"searchable\": false, \"min\": 0, \"max\": 31, \"regex\": null, \"acceptFileTypes\": null, \"defaultOverride\": null, \"textLanguageMode\": null, \"symmetricalRef\": false, \"autoChainRef\": true, \"allowOutOfLevelRef\": true, \"allowedRefs\": \"OnlySame\", \"allowedRefsEntityUid\": null, \"allowedRefTags\": [], \"tilesetUid\": null }";
    out.push_str("    \"entities\": [\n");
    let edefs = [
        entity_def_json("Enemy", 10, 16, 24, "#E05263", str_field),
        entity_def_json("Bell", 11, 24, 24, "#FFD23F", ""),
        entity_def_json("Urn", 12, 16, 16, "#C99A49", ""),
        entity_def_json("Lever", 13, 16, 24, "#7CF3FF", flag_field),
        entity_def_json("Barrier", 14, 20, 96, "#5CEBFF", bar_field),
        entity_def_json("Shrine", 15, 24, 32, "#57E37A", ""),
        entity_def_json("Ashton", 16, 16, 28, "#FF8C9E", ""),
        entity_def_json("Merchant", 17, 24, 32, "#FFE27A", ""),
        entity_def_json("Torch", 18, 8, 16, "#FF9F43", ""),
        entity_def_json("Pedestal", 19, 20, 28, "#70FFDF", ""),
        entity_def_json("Tablet", 20, 16, 24, "#9DEFFF", ""),
        entity_def_json("Door", 21, 16, 32, "#FFD166", ""),
    ];
    out.push_str(&edefs.join(",\n"));
    out.push_str("\n    ],\n");
    out.push_str("    \"tilesets\": [],\n");
    out.push_str("    \"enums\": [],\n");
    out.push_str("    \"externalEnums\": [],\n");
    out.push_str("    \"levelFields\": []\n");
    out.push_str("  },\n");
    out.push_str("  \"levels\": [\n");

    let mut iid_seq = 1000usize;
    for (idx, r) in rooms.iter().enumerate() {
        let ident = sanitize_ident(r.id, r.name);
        let wx = r.world_x;
        let wy = r.world_y;
        let px_w = r.w * 16;
        let px_h = r.h * 16;
        let lv_iid = make_iid(iid_seq);
        iid_seq += 1;
        let ent_layer_iid = make_iid(iid_seq);
        iid_seq += 1;
        let tile_layer_iid = make_iid(iid_seq);
        iid_seq += 1;
        let kind_str = match r.kind {
            crate::rooms::RoomKind::Start => "Start",
            crate::rooms::RoomKind::Combat => "Combat",
            crate::rooms::RoomKind::Treasure => "Treasure",
            crate::rooms::RoomKind::Shop => "Shop",
            crate::rooms::RoomKind::Boss => "Boss",
        };
        let bid = r.boss_id.map(|v| v as i32).unwrap_or(-1);
        let lv_fields = format!(
            "\n        {{ \"__identifier\": \"biome\", \"__type\": \"Int\", \"__value\": {}, \"__tile\": null, \"defUid\": 40, \"realEditorValues\": [] }},\n        {{ \"__identifier\": \"room_kind\", \"__type\": \"String\", \"__value\": \"{kind_str}\", \"__tile\": null, \"defUid\": 41, \"realEditorValues\": [] }},\n        {{ \"__identifier\": \"boss_id\", \"__type\": \"Int\", \"__value\": {bid}, \"__tile\": null, \"defUid\": 45, \"realEditorValues\": [] }}\n      ",
            r.biome
        );

        out.push_str("    {\n");
        out.push_str(&format!(
            "      \"identifier\": \"{ident}\", \"iid\": \"{lv_iid}\", \"uid\": {}, \"worldX\": {wx}, \"worldY\": {wy}, \"worldDepth\": 0, \"pxWid\": {px_w}, \"pxHei\": {px_h}, \"__bgColor\": \"#1A152B\", \"bgColor\": null, \"useAutoIdentifier\": false, \"bgRelPath\": null, \"bgPos\": null, \"bgPivotX\": 0.5, \"bgPivotY\": 0.5, \"__smartColor\": \"#5C4D7D\", \"__bgPos\": null, \"externalRelPath\": null, \"fieldInstances\": [{lv_fields}], \"__neighbours\": [],\n",
            100 + r.id
        ));
        out.push_str("      \"layerInstances\": [\n");

        // 1. Entities layer
        out.push_str(&format!(
            "        {{ \"__identifier\": \"Entities\", \"__type\": \"Entities\", \"__cWid\": {}, \"__cHei\": {}, \"__gridSize\": 16, \"__opacity\": 1, \"__pxTotalOffsetX\": 0, \"__pxTotalOffsetY\": 0, \"__tilesetDefUid\": null, \"__tilesetRelPath\": null, \"iid\": \"{ent_layer_iid}\", \"levelId\": {}, \"layerDefUid\": 2, \"pxOffsetX\": 0, \"pxOffsetY\": 0, \"visible\": true, \"optionalRules\": [], \"intGridCsv\": [], \"autoLayerTiles\": [], \"seed\": 0, \"overrideTilesetUid\": null, \"gridTiles\": [], \"entityInstances\": [\n",
            r.w, r.h, 100 + r.id
        ));
        let mut ents: Vec<String> = Vec::new();
        let mut push_ent = |eid: &str, def_uid: u32, x: i32, y: i32, w: i32, h: i32, fields: String| {
            let eiid = make_iid(iid_seq);
            iid_seq += 1;
            let gx = (x / 16).max(0);
            let gy = (y / 16).max(0);
            ents.push(format!(
                "          {{ \"__identifier\": \"{eid}\", \"__grid\": [{gx}, {gy}], \"__pivot\": [0.5, 1], \"__tags\": [], \"__tile\": null, \"__smartColor\": \"#FFFFFF\", \"iid\": \"{eiid}\", \"width\": {w}, \"height\": {h}, \"defUid\": {def_uid}, \"px\": [{x}, {y}], \"fieldInstances\": [{fields}], \"__worldX\": {}, \"__worldY\": {} }}",
                wx + x, wy + y
            ));
        };
        for e in &r.spawns {
            let k = enemy_kind_str(e.kind);
            let f = format!("{{ \"__identifier\": \"kind\", \"__type\": \"String\", \"__value\": \"{k}\", \"__tile\": null, \"defUid\": 30, \"realEditorValues\": [{{ \"id\": \"V_String\", \"params\": [\"{k}\"] }}] }}");
            push_ent("Enemy", 10, e.x.round() as i32, e.y.round() as i32, 16, 24, f);
        }
        for b in &r.bumpers {
            let d = (b.r * 2.0).round() as i32;
            push_ent("Bell", 11, b.x.round() as i32, b.y.round() as i32, d, d, String::new());
        }
        for u in &r.urns {
            push_ent("Urn", 12, u.x.round() as i32, u.y.round() as i32, 16, 16, String::new());
        }
        for lv in &r.levers {
            let f = format!("{{ \"__identifier\": \"flag_id\", \"__type\": \"Int\", \"__value\": {}, \"__tile\": null, \"defUid\": 31, \"realEditorValues\": [{{ \"id\": \"V_Int\", \"params\": [{}] }}] }}", lv.flag_id, lv.flag_id);
            push_ent("Lever", 13, lv.x.round() as i32, lv.y.round() as i32, 16, 24, f);
        }
        for bar in &r.barriers {
            let f = format!("{{ \"__identifier\": \"id\", \"__type\": \"Int\", \"__value\": {}, \"__tile\": null, \"defUid\": 32, \"realEditorValues\": [{{ \"id\": \"V_Int\", \"params\": [{}] }}] }}", bar.id, bar.id);
            push_ent("Barrier", 14, bar.x.round() as i32, bar.y.round() as i32, bar.w.round() as i32, bar.h.round() as i32, f);
        }
        if let Some((x, y)) = r.shrine {
            push_ent("Shrine", 15, x.round() as i32, y.round() as i32, 24, 32, String::new());
        }
        if let Some((x, y)) = r.ashton {
            push_ent("Ashton", 16, x.round() as i32, y.round() as i32, 16, 28, String::new());
        }
        if let Some((x, y)) = r.merchant {
            push_ent("Merchant", 17, x.round() as i32, y.round() as i32, 24, 32, String::new());
        }
        for &(tx, ty) in &r.torches {
            push_ent("Torch", 18, tx, ty, 8, 16, String::new());
        }
        for p in &r.pedestals {
            let k = pedestal_kind_str(p.kind);
            let sb = p.shop_bit.map(|v| v as i32).unwrap_or(-1);
            let f = format!(
                "{{ \"__identifier\": \"kind\", \"__type\": \"String\", \"__value\": \"{k}\", \"__tile\": null, \"defUid\": 33, \"realEditorValues\": [] }}, {{ \"__identifier\": \"price\", \"__type\": \"Int\", \"__value\": {}, \"__tile\": null, \"defUid\": 34, \"realEditorValues\": [] }}, {{ \"__identifier\": \"shop_bit\", \"__type\": \"Int\", \"__value\": {sb}, \"__tile\": null, \"defUid\": 35, \"realEditorValues\": [] }}",
                p.price
            );
            push_ent("Pedestal", 19, p.x.round() as i32, p.y.round() as i32, 20, 28, f);
        }
        for t in &r.tablets {
            let f = format!(
                "{{ \"__identifier\": \"flag_bit\", \"__type\": \"Int\", \"__value\": {}, \"__tile\": null, \"defUid\": 36, \"realEditorValues\": [] }}",
                t.flag_bit
            );
            push_ent("Tablet", 20, t.x.round() as i32, t.y.round() as i32, 16, 24, f);
        }
        for d in &r.doors {
            let side = door_side_str(d.side);
            let gf = d.gate_flag.map(|v| v as i32).unwrap_or(-1);
            let (dx, dy, dw, dh) = match d.side {
                DoorSide::Left => (8, ((d.pos + 2) * 16) as i32, 16, 80),
                DoorSide::Right => ((r.w * 16) as i32 - 8, ((d.pos + 2) * 16) as i32, 16, 80),
                DoorSide::Up => (((d.pos + 2) * 16) as i32, 8, 64, 16),
                DoorSide::Down => (((d.pos + 2) * 16) as i32, (r.h * 16) as i32 - 8, 64, 16),
            };
            let target_key = rooms.get(d.target_room).map(|tr| tr.key).unwrap_or("");
            let f = format!(
                "{{ \"__identifier\": \"side\", \"__type\": \"String\", \"__value\": \"{side}\", \"__tile\": null, \"defUid\": 37, \"realEditorValues\": [] }}, {{ \"__identifier\": \"pos\", \"__type\": \"Int\", \"__value\": {}, \"__tile\": null, \"defUid\": 38, \"realEditorValues\": [] }}, {{ \"__identifier\": \"target_key\", \"__type\": \"String\", \"__value\": \"{target_key}\", \"__tile\": null, \"defUid\": 46, \"realEditorValues\": [] }}, {{ \"__identifier\": \"target_room\", \"__type\": \"Int\", \"__value\": {}, \"__tile\": null, \"defUid\": 39, \"realEditorValues\": [] }}, {{ \"__identifier\": \"spawn_x\", \"__type\": \"Int\", \"__value\": {}, \"__tile\": null, \"defUid\": 42, \"realEditorValues\": [] }}, {{ \"__identifier\": \"spawn_y\", \"__type\": \"Int\", \"__value\": {}, \"__tile\": null, \"defUid\": 43, \"realEditorValues\": [] }}, {{ \"__identifier\": \"gate_flag\", \"__type\": \"Int\", \"__value\": {gf}, \"__tile\": null, \"defUid\": 44, \"realEditorValues\": [] }}",
                d.pos,
                d.target_room,
                d.spawn_x.round() as i32,
                d.spawn_y.round() as i32
            );
            push_ent("Door", 21, dx, dy, dw, dh, f);
        }
        out.push_str(&ents.join(",\n"));
        if !ents.is_empty() {
            out.push('\n');
        }
        out.push_str("        ] },\n");

        // 2. IntGrid Tiles layer
        out.push_str(&format!(
            "        {{ \"__identifier\": \"Tiles\", \"__type\": \"IntGrid\", \"__cWid\": {}, \"__cHei\": {}, \"__gridSize\": 16, \"__opacity\": 1, \"__pxTotalOffsetX\": 0, \"__pxTotalOffsetY\": 0, \"__tilesetDefUid\": null, \"__tilesetRelPath\": null, \"iid\": \"{tile_layer_iid}\", \"levelId\": {}, \"layerDefUid\": 1, \"pxOffsetX\": 0, \"pxOffsetY\": 0, \"visible\": true, \"optionalRules\": [], \"autoLayerTiles\": [], \"seed\": 0, \"overrideTilesetUid\": null, \"gridTiles\": [], \"entityInstances\": [], \"intGridCsv\": [",
            r.w, r.h, 100 + r.id
        ));
        for (ti, &t) in r.tiles.iter().enumerate() {
            if ti > 0 {
                out.push(',');
            }
            if ti % r.w == 0 {
                out.push_str("\n          ");
            }
            let v = match t {
                RoomTile::Air => '0',
                RoomTile::Solid => '1',
                RoomTile::Platform => '2',
                RoomTile::Spike => '3',
                RoomTile::PrismSlash => '4',
                RoomTile::PrismBackslash => '5',
                RoomTile::KickerRight => '6',
                RoomTile::KickerLeft => '7',
            };
            out.push(v);
        }
        out.push_str("\n        ] }\n");
        out.push_str("      ]\n");
        out.push_str(if idx + 1 < rooms.len() { "    },\n" } else { "    }\n" });
    }

    out.push_str("  ],\n");
    out.push_str("  \"worlds\": [],\n");
    out.push_str("  \"dummyWorldIid\": \"22222222-2222-4222-8222-222222222222\"\n");
    out.push_str("}\n");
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
fn entity_field_str<'a>(ent: &'a str, field_name: &str) -> Option<&'a str> {
    let arr = json_array_slice(ent, "fieldInstances")?;
    for fi in split_array_objects(arr) {
        if json_str_field(fi, "__identifier") == Some(field_name) {
            return json_str_field(fi, "__value");
        }
    }
    None
}

fn entity_field_int(ent: &str, field_name: &str) -> Option<i32> {
    let arr = json_array_slice(ent, "fieldInstances")?;
    for fi in split_array_objects(arr) {
        if json_str_field(fi, "__identifier") == Some(field_name) {
            return json_int_field(fi, "__value");
        }
    }
    None
}

pub fn apply_ldtk_overrides(rooms: &mut [WorldRoom], json: &str) -> Result<usize, String> {
    let levels_arr = json_array_slice(json, "levels")
        .ok_or_else(|| "LDtk JSON missing \"levels\" array".to_string())?;
    let level_objs = split_array_objects(levels_arr);
    let room_keys: Vec<(usize, &'static str)> = rooms.iter().enumerate().map(|(i, r)| (i, r.key)).collect();
    let mut updated = 0usize;

    for (fallback_idx, lv) in level_objs.iter().enumerate() {
        let room_idx = json_str_field(lv, "identifier")
            .and_then(parse_room_id)
            .unwrap_or(fallback_idx);
        let Some(room) = rooms.get_mut(room_idx) else {
            continue;
        };
        if let Some(wx) = json_int_field(lv, "worldX") {
            room.world_x = wx;
        }
        if let Some(wy) = json_int_field(lv, "worldY") {
            room.world_y = wy;
        }
        if let Some(fields_arr) = json_array_slice(lv, "fieldInstances") {
            for fi in split_array_objects(fields_arr) {
                match json_str_field(fi, "__identifier").unwrap_or("") {
                    "biome" => {
                        if let Some(b) = json_int_field(fi, "__value") {
                            room.biome = b.max(1) as u32;
                        }
                    }
                    "room_kind" => {
                        if let Some(k) = json_str_field(fi, "__value") {
                            room.kind = match k {
                                "Start" => crate::rooms::RoomKind::Start,
                                "Treasure" => crate::rooms::RoomKind::Treasure,
                                "Shop" => crate::rooms::RoomKind::Shop,
                                "Boss" => crate::rooms::RoomKind::Boss,
                                _ => crate::rooms::RoomKind::Combat,
                            };
                        }
                    }
                    "boss_id" => {
                        if let Some(b) = json_int_field(fi, "__value") {
                            room.boss_id = if b >= 0 { Some(b as u8) } else { None };
                        }
                    }
                    _ => {}
                }
            }
        }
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
                            4 => RoomTile::PrismSlash,
                            5 => RoomTile::PrismBackslash,
                            6 => RoomTile::KickerRight,
                            7 => RoomTile::KickerLeft,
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
                    let mut pedestals = Vec::new();
                    let mut doors = Vec::new();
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
                                let k = entity_field_str(ent, "kind")
                                    .or_else(|| json_str_field(ent, "__value"))
                                    .map(parse_enemy_kind)
                                    .unwrap_or(EnemyKind::AshHusk);
                                spawns.push(EnemySpawn { kind: k, x: ex, y: ey });
                            }
                            "Bell" => {
                                let w = json_int_field(ent, "width").unwrap_or(24) as f32;
                                bumpers.push(Bumper { x: ex, y: ey, r: (w * 0.5).max(8.0), hit_flash: 0 });
                            }
                            "Urn" => {
                                urns.push(Urn { x: ex, y: ey, broken: false });
                            }
                            "Lever" => {
                                let fid = entity_field_int(ent, "flag_id")
                                    .or_else(|| json_int_field(ent, "__value"))
                                    .unwrap_or(0)
                                    .clamp(0, 7) as u8;
                                levers.push(GateLever { x: ex, y: ey, flag_id: fid });
                            }
                            "Barrier" => {
                                let w = json_int_field(ent, "width").unwrap_or(20) as f32;
                                let h = json_int_field(ent, "height").unwrap_or(96) as f32;
                                let bid = entity_field_int(ent, "id")
                                    .or_else(|| json_int_field(ent, "__value"))
                                    .unwrap_or(0)
                                    .clamp(0, 31) as u8;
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
                            "Pedestal" => {
                                let k = entity_field_str(ent, "kind")
                                    .map(parse_pedestal_kind)
                                    .unwrap_or(PedestalKind::SoulOrb);
                                let price = entity_field_int(ent, "price").unwrap_or(0).max(0) as u32;
                                let shop_bit = entity_field_int(ent, "shop_bit")
                                    .and_then(|v| if v >= 0 { Some(v as u8) } else { None });
                                pedestals.push(Pedestal {
                                    x: ex,
                                    y: ey,
                                    kind: k,
                                    price,
                                    taken: false,
                                    shop_bit,
                                });
                            }
                            "Tablet" => {
                                let fb = entity_field_int(ent, "flag_bit").unwrap_or(-1);
                                if fb >= 0 {
                                    if let Some(t) = room.tablets.iter_mut().find(|t| t.flag_bit == fb as u8) {
                                        t.x = ex;
                                        t.y = ey;
                                    }
                                }
                            }
                            "Door" => {
                                if let Some(side) = entity_field_str(ent, "side").and_then(parse_door_side) {
                                    let pos = entity_field_int(ent, "pos").unwrap_or(0).max(0) as usize;
                                    let target_room = entity_field_str(ent, "target_key")
                                        .and_then(|k| room_keys.iter().find(|&&(_, rk)| rk == k).map(|&(i, _)| i))
                                        .or_else(|| entity_field_int(ent, "target_room").map(|v| v.max(0) as usize))
                                        .unwrap_or(0);
                                    let spawn_x = entity_field_int(ent, "spawn_x").unwrap_or(0) as f32;
                                    let spawn_y = entity_field_int(ent, "spawn_y").unwrap_or(0) as f32;
                                    let gate_flag = entity_field_int(ent, "gate_flag")
                                        .and_then(|v| if v >= 0 { Some(v as u8) } else { None });
                                    doors.push(DoorLink {
                                        side,
                                        pos,
                                        target_room,
                                        spawn_x,
                                        spawn_y,
                                        gate_flag,
                                    });
                                }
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
                    if !pedestals.is_empty() {
                        room.pedestals = pedestals;
                    }
                    if !doors.is_empty() {
                        room.doors = doors;
                    }
                }
            }
        }
        updated += 1;
    }

    Ok(updated)
}
