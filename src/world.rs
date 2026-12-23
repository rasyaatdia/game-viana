use serde_json::Value;
use std::collections::HashSet;

pub const TILE: f32 = 16.0;
pub const MAP_W: i32 = 400;
pub const MAP_H: i32 = 360;

#[derive(Clone)]
pub struct TreeEnt {
    pub x: i32,
    pub y: i32,
    pub id: usize,
    pub scale: f32,
}

#[derive(Clone)]
pub struct HouseEnt {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub id: usize,
}

pub struct WorldMap {
    pub water: HashSet<(i32, i32)>,
    pub sand: HashSet<(i32, i32)>,
    pub road: HashSet<(i32, i32)>,
    pub bridge: HashSet<(i32, i32)>,
    pub blocked: HashSet<(i32, i32)>,
    pub farm: (i32, i32, i32, i32),
    pub pond: (i32, i32, i32, i32),
    pub houses: Vec<HouseEnt>,
    pub trees: Vec<TreeEnt>,
    pub spawn: (f32, f32),
}

impl WorldMap {
    pub fn from_json(raw: &str) -> Self {
        let v: Value = serde_json::from_str(raw).expect("map.json tidak valid");
        let load_set = |k: &str| -> HashSet<(i32, i32)> {
            let mut s = HashSet::new();
            if let Some(arr) = v[k].as_array() {
                for c in arr {
                    if let (Some(x), Some(y)) = (c[0].as_i64(), c[1].as_i64()) {
                        s.insert((x as i32, y as i32));
                    }
                }
            }
            s
        };
        let rect4 = |k: &str| -> (i32, i32, i32, i32) {
            let a = v[k].as_array().unwrap();
            (
                a[0].as_i64().unwrap_or(0) as i32,
                a[1].as_i64().unwrap_or(0) as i32,
                a[2].as_i64().unwrap_or(1) as i32,
                a[3].as_i64().unwrap_or(1) as i32,
            )
        };
        let mut houses = Vec::new();
        if let Some(arr) = v["houses"].as_array() {
            for (i, r) in arr.iter().enumerate() {
                let x = r[0].as_i64().unwrap_or(0) as i32;
                let y = r[1].as_i64().unwrap_or(0) as i32;
                let w = r[2].as_i64().unwrap_or(3) as i32;
                let h = r[3].as_i64().unwrap_or(2) as i32;
                houses.push(HouseEnt { x, y, w, h, id: i });
            }
        }
        let mut trees = Vec::new();
        if let Some(arr) = v["trees"].as_array() {
            for (i, t) in arr.iter().enumerate() {
                let x = t[0].as_i64().unwrap_or(0) as i32;
                let y = t[1].as_i64().unwrap_or(0) as i32;
                let s_id = t[2].as_str().unwrap_or("t0");
                let tid = s_id
                    .strip_prefix('t')
                    .and_then(|n| n.parse::<usize>().ok())
                    .unwrap_or(i % 590);
                let scale = t[3].as_f64().unwrap_or(1.0) as f32;
                trees.push(TreeEnt { x, y, id: tid, scale });
            }
        }
        let sp = v["spawn"]
            .as_array()
            .and_then(|a| a.first())
            .map(|c| (c[0].as_f64().unwrap_or(28.0) as f32, c[1].as_f64().unwrap_or(202.0) as f32))
            .unwrap_or((28.0, 202.0));

        Self {
            water: load_set("water"),
            sand: load_set("sand"),
            road: load_set("road"),
            bridge: load_set("bridge"),
            blocked: load_set("blocked"),
            farm: rect4("farm"),
            pond: rect4("pond"),
            houses,
            trees,
            spawn: sp,
        }
    }

    pub fn in_rect(r: (i32, i32, i32, i32), x: i32, y: i32) -> bool {
        x >= r.0 && y >= r.1 && x < r.0 + r.2 && y < r.1 + r.3
    }

    pub fn is_walkable(&self, tx: i32, ty: i32) -> bool {
        tx >= 1 && ty >= 1 && tx < MAP_W - 1 && ty < MAP_H - 1 && !self.blocked.contains(&(tx, ty))
    }
}
