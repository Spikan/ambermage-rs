//! Persistent save data for THE CUBE — Act 1: The Ashen Belfry (`cube2` format).

use crate::items::ItemId;

/// Shared Act I completion percentage formula used by both `MetaSave` and live HUD/Map.
pub fn compute_completion_pct(
    visited_rooms: usize,
    total_rooms: usize,
    bosses_defeated: u8,
    spikes_unlocked: bool,
    gates_open: u8,
    items_count: usize,
) -> u32 {
    let vis = (visited_rooms as f32 / total_rooms.max(1) as f32).min(1.0);
    let bos = if (bosses_defeated & 1) != 0 { 1.0 } else { 0.0 };
    let sp = if spikes_unlocked { 1.0 } else { 0.0 };
    let gt = ((gates_open & 0b11).count_ones() as f32 / 2.0).min(1.0);
    let itm = (items_count as f32 / ItemId::ALL.len().max(1) as f32).min(1.0);
    ((vis * 45.0 + bos * 20.0 + sp * 15.0 + gt * 10.0 + itm * 10.0).min(100.0)).round() as u32
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MetaSave {
    pub has_save: bool,
    pub shrine_room: u32,
    pub visited_mask: u32,
    pub taken_rooms_mask: u32,
    pub broken_crystals_mask: u32,
    pub gates_open: u8,
    pub shop_bought: u8,
    pub spikes_unlocked: bool,
    pub bosses_defeated: u8,
    pub items_mask: u32,
    pub gold: u32,
    pub deaths: u32,
    pub wins: u32,
    pub run_ticks: u32,
    pub biomes_discovered: u8,
    pub seen_flags: u16,
    pub ashton_seen: u8,
    /// Extensible named flags for multi-act content beyond 8/32-bit masks (persisted in `cube3`).
    pub named_flags: std::collections::BTreeSet<String>,
}

impl MetaSave {
    /// Encode as legacy-compatible `cube2` CSV, or extensible `cube3` key=value format.
    pub fn encode(&self) -> String {
        format!(
            "cube2,{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            if self.has_save { 1 } else { 0 },
            self.shrine_room,
            self.visited_mask,
            self.taken_rooms_mask,
            self.broken_crystals_mask,
            self.gates_open,
            self.shop_bought,
            if self.spikes_unlocked { 1 } else { 0 },
            self.bosses_defeated,
            self.items_mask,
            self.gold,
            self.deaths,
            self.wins,
            self.run_ticks,
            self.biomes_discovered,
            self.seen_flags,
            self.ashton_seen,
        )
    }

    /// Extensible multi-act key=value save encoder (`cube3`) with unlimited named flags.
    pub fn encode_v3(&self) -> String {
        let flags = self.named_flags.iter().cloned().collect::<Vec<_>>().join("|");
        format!(
            "cube3;save={};shrine={};vis={};taken={};bar={};gates={};shop={};spikes={};boss={};items={};gold={};deaths={};wins={};ticks={};biomes={};seen={};ashton={};flags={}",
            if self.has_save { 1 } else { 0 },
            self.shrine_room,
            self.visited_mask,
            self.taken_rooms_mask,
            self.broken_crystals_mask,
            self.gates_open,
            self.shop_bought,
            if self.spikes_unlocked { 1 } else { 0 },
            self.bosses_defeated,
            self.items_mask,
            self.gold,
            self.deaths,
            self.wins,
            self.run_ticks,
            self.biomes_discovered,
            self.seen_flags,
            self.ashton_seen,
            flags,
        )
    }

    pub fn decode(s: &str) -> Self {
        let trimmed = s.trim();
        if let Some(rest) = trimmed.strip_prefix("cube3;") {
            let mut m = Self::default();
            for kv in rest.split(';') {
                let Some((k, v)) = kv.split_once('=') else {
                    continue;
                };
                match k {
                    "save" => m.has_save = v == "1",
                    "shrine" => m.shrine_room = v.parse().unwrap_or(0),
                    "vis" => m.visited_mask = v.parse().unwrap_or(1),
                    "taken" => m.taken_rooms_mask = v.parse().unwrap_or(0),
                    "bar" => m.broken_crystals_mask = v.parse().unwrap_or(0),
                    "gates" => m.gates_open = v.parse().unwrap_or(0),
                    "shop" => m.shop_bought = v.parse().unwrap_or(0),
                    "spikes" => m.spikes_unlocked = v == "1",
                    "boss" => m.bosses_defeated = v.parse().unwrap_or(0),
                    "items" => m.items_mask = v.parse().unwrap_or(0),
                    "gold" => m.gold = v.parse().unwrap_or(0),
                    "deaths" => m.deaths = v.parse().unwrap_or(0),
                    "wins" => m.wins = v.parse().unwrap_or(0),
                    "ticks" => m.run_ticks = v.parse().unwrap_or(0),
                    "biomes" => m.biomes_discovered = v.parse().unwrap_or(0),
                    "seen" => m.seen_flags = v.parse().unwrap_or(0),
                    "ashton" => m.ashton_seen = v.parse().unwrap_or(0),
                    "flags" if !v.is_empty() => {
                        for flag in v.split('|').filter(|f| !f.is_empty()) {
                            m.named_flags.insert(flag.to_string());
                        }
                    }
                    _ => {}
                }
            }
            return m;
        }
        let p: Vec<&str> = trimmed.split(',').collect();
        if p.first() == Some(&"cube2") && (p.len() == 17 || p.len() == 18) {
            return Self {
                has_save: p[1] == "1",
                shrine_room: p[2].parse().unwrap_or(0),
                visited_mask: p[3].parse().unwrap_or(1),
                taken_rooms_mask: p[4].parse().unwrap_or(0),
                broken_crystals_mask: p[5].parse().unwrap_or(0),
                gates_open: p[6].parse().unwrap_or(0),
                shop_bought: p[7].parse().unwrap_or(0),
                spikes_unlocked: p[8] == "1",
                bosses_defeated: p[9].parse().unwrap_or(0),
                items_mask: p[10].parse().unwrap_or(0),
                gold: p[11].parse().unwrap_or(0),
                deaths: p[12].parse().unwrap_or(0),
                wins: p[13].parse().unwrap_or(0),
                run_ticks: p[14].parse().unwrap_or(0),
                biomes_discovered: p[15].parse().unwrap_or(0),
                seen_flags: p[16].parse().unwrap_or(0),
                ashton_seen: p.get(17).and_then(|v| v.parse().ok()).unwrap_or(0),
                named_flags: std::collections::BTreeSet::new(),
            };
        }
        Self::default()
    }

    pub fn items_count(&self) -> u32 {
        self.items_mask.count_ones()
    }

    pub fn completion_pct(&self, total_rooms: usize) -> u32 {
        compute_completion_pct(
            self.visited_mask.count_ones() as usize,
            total_rooms,
            self.bosses_defeated,
            self.spikes_unlocked,
            self.gates_open,
            self.items_count() as usize,
        )
    }

    pub fn mark_item(&mut self, item: ItemId) {
        if let Some(idx) = ItemId::ALL.iter().position(|&x| x == item) {
            self.items_mask |= 1u32 << idx;
        }
    }

    pub fn items_vec(&self) -> Vec<ItemId> {
        ItemId::ALL
            .iter()
            .enumerate()
            .filter_map(|(i, &it)| if (self.items_mask & (1u32 << i)) != 0 { Some(it) } else { None })
            .collect()
    }
}
