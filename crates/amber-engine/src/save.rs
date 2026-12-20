//! Persistent Metroidvania save data (`mv2` format; backwards-tolerant with `mv1`).

use crate::items::ItemId;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MetaSave {
    pub has_save: bool,
    pub shrine_room: u32,
    pub visited_mask: u32,
    pub taken_rooms_mask: u32,
    pub shop_bought: u8,
    pub gates_open: u8,
    pub seals: u8,
    pub bosses_defeated: u8,
    pub items_mask: u32,
    pub gold: u32,
    pub deaths: u32,
    pub wins: u32,
    pub run_ticks: u32,
    pub biomes_discovered: u8,
}

impl MetaSave {
    pub fn encode(&self) -> String {
        format!(
            "mv2,{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            if self.has_save { 1 } else { 0 },
            self.shrine_room,
            self.visited_mask,
            self.taken_rooms_mask,
            self.shop_bought,
            self.gates_open,
            self.seals,
            self.bosses_defeated,
            self.items_mask,
            self.gold,
            self.deaths,
            self.wins,
            self.run_ticks,
            self.biomes_discovered,
        )
    }

    pub fn decode(s: &str) -> Self {
        let p: Vec<&str> = s.trim().split(',').collect();
        if p.first() == Some(&"mv2") && p.len() == 15 {
            return Self {
                has_save: p[1] == "1",
                shrine_room: p[2].parse().unwrap_or(0),
                visited_mask: p[3].parse().unwrap_or(1),
                taken_rooms_mask: p[4].parse().unwrap_or(0),
                shop_bought: p[5].parse().unwrap_or(0),
                gates_open: p[6].parse().unwrap_or(0),
                seals: p[7].parse().unwrap_or(0),
                bosses_defeated: p[8].parse().unwrap_or(0),
                items_mask: p[9].parse().unwrap_or(0),
                gold: p[10].parse().unwrap_or(0),
                deaths: p[11].parse().unwrap_or(0),
                wins: p[12].parse().unwrap_or(0),
                run_ticks: p[13].parse().unwrap_or(0),
                biomes_discovered: p[14].parse().unwrap_or(0),
            };
        }
        // Tolerate legacy mv1 saves
        if p.first() == Some(&"mv1") && (p.len() == 13 || p.len() == 14) {
            return Self {
                has_save: p[1] == "1",
                shrine_room: p[2].parse().unwrap_or(0),
                visited_mask: p[3].parse().unwrap_or(1),
                taken_rooms_mask: p[4].parse().unwrap_or(0),
                shop_bought: 0,
                gates_open: p[5].parse().unwrap_or(0),
                seals: p[6].parse().unwrap_or(0),
                bosses_defeated: p[7].parse().unwrap_or(0),
                items_mask: p[8].parse().unwrap_or(0),
                gold: p[9].parse().unwrap_or(0),
                deaths: p[10].parse().unwrap_or(0),
                wins: p[11].parse().unwrap_or(0),
                run_ticks: p[12].parse().unwrap_or(0),
                biomes_discovered: p.get(13).and_then(|v| v.parse().ok()).unwrap_or(0),
            };
        }
        Self::default()
    }

    pub fn seals_count(&self) -> u32 {
        (self.seals & 0b111).count_ones()
    }

    pub fn items_count(&self) -> u32 {
        self.items_mask.count_ones()
    }

    pub fn completion_pct(&self, total_rooms: usize) -> u32 {
        let vis = self.visited_mask.count_ones() as f32 / total_rooms.max(1) as f32;
        let sls = self.seals_count() as f32 / 3.0;
        let bos = (self.bosses_defeated & 0b11111).count_ones() as f32 / 5.0;
        let itm = self.items_count() as f32 / 9.0;
        ((vis * 35.0 + sls * 25.0 + bos * 20.0 + itm * 20.0).min(100.0)).round() as u32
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
