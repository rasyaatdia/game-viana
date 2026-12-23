mod world;

use macroquad::prelude::*;
use world::{WorldMap, MAP_H, MAP_W, TILE};

#[derive(Clone)]
struct Firefly {
    home: Vec2,
    phase: f32,
    speed: f32,
    blink: f32,
}

fn sky_tint(hour: f32) -> Color {
    if hour >= 8.0 && hour <= 16.0 {
        WHITE
    } else if hour > 16.0 && hour < 18.8 {
        let t = (hour - 16.0) / 2.8;
        Color::new(1.0, 1.0 - t * 0.25, 1.0 - t * 0.42, 1.0)
    } else if hour >= 5.0 && hour < 8.0 {
        let t = (hour - 5.0) / 3.0;
        Color::new(0.55 + t * 0.45, 0.60 + t * 0.40, 0.84 + t * 0.16, 1.0)
    } else {
        Color::new(0.52, 0.58, 0.82, 1.0)
    }
}

#[macroquad::main("Viana Farm Rust")]
async fn main() {
    let map_raw = load_string("map.json")
        .await
        .expect("Gagal membaca assets/map.json");
    let map = WorldMap::from_json(&map_raw);

    let trees_tex = load_texture("art/trees_hd.png").await.ok();
    let houses_tex = load_texture("art/houses_hd.png").await.ok();
    let player_tex = load_texture("art/p0.png").await.ok();
    if let Some(t) = &trees_tex { t.set_filter(FilterMode::Nearest); }
    if let Some(t) = &houses_tex { t.set_filter(FilterMode::Nearest); }
    if let Some(t) = &player_tex { t.set_filter(FilterMode::Nearest); }

    let mut player_pos = vec2(map.spawn.0 * TILE, map.spawn.1 * TILE);
    let mut cam_pos = player_pos;
    let mut game_hour = 7.5f32;
    let mut time_acc = 0.0f32;

    let mut fireflies = Vec::with_capacity(40);
    for i in 0..40 {
        let fi = i as f32;
        fireflies.push(Firefly {
            home: player_pos + vec2(((fi * 73.1).sin()) * 220.0, ((fi * 41.7).cos()) * 140.0),
            phase: fi * 0.9,
            speed: 0.7 + (fi % 5.0) * 0.15,
            blink: 1.8 + (fi % 4.0) * 0.35,
        });
    }

    loop {
        let dt = get_frame_time().min(0.05);
        time_acc += dt;
        game_hour = (game_hour + dt * 0.02) % 24.0;

        // Movement (keyboard + simple on-screen D-pad)
        let mut dir = vec2(0.0, 0.0);
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { dir.y -= 1.0; }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { dir.y += 1.0; }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { dir.x -= 1.0; }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { dir.x += 1.0; }

        let sw = screen_width();
        let sh = screen_height();
        let pad_center = vec2(74.0, sh - 74.0);
        for t in touches() {
            if t.position.distance(pad_center) < 72.0 {
                let d = t.position - pad_center;
                if d.length() > 10.0 {
                    dir = d.normalize();
                }
            }
        }
        if dir.length_squared() > 0.0 {
            let step = dir.normalize() * 92.0 * dt;
            let nx = player_pos.x + step.x;
            let ny = player_pos.y + step.y;
            let tx = ((nx + 8.0) / TILE).floor() as i32;
            let ty = ((ny + 12.0) / TILE).floor() as i32;
            if map.is_walkable(tx, ty) {
                player_pos = vec2(nx, ny);
            }
        }

        // Smooth camera follow (zero gedet-gedet!)
        cam_pos = cam_pos.lerp(player_pos + vec2(8.0, 8.0), (dt * 12.0).clamp(0.0, 1.0));
        let zoom = 2.0f32;
        set_camera(&Camera2D {
            target: cam_pos,
            zoom: vec2(2.0 * zoom / sw, 2.0 * zoom / sh),
            ..Default::default()
        });

        let tint = sky_tint(game_hour);
        clear_background(Color::new(0.18 * tint.r, 0.28 * tint.g, 0.16 * tint.b, 1.0));

        let view_w = sw / zoom;
        let view_h = sh / zoom;
        let x0 = (((cam_pos.x - view_w * 0.5) / TILE).floor() as i32 - 2).max(0);
        let y0 = (((cam_pos.y - view_h * 0.5) / TILE).floor() as i32 - 2).max(0);
        let x1 = (((cam_pos.x + view_w * 0.5) / TILE).ceil() as i32 + 2).min(MAP_W);
        let y1 = (((cam_pos.y + view_h * 0.5) / TILE).ceil() as i32 + 2).min(MAP_H);

        // 1. Ground tiles (viewport culled)
        for y in y0..y1 {
            for x in x0..x1 {
                let col = if map.bridge.contains(&(x, y)) {
                    Color::from_rgba(154, 106, 64, 255)
                } else if map.water.contains(&(x, y)) || WorldMap::in_rect(map.pond, x, y) {
                    Color::from_rgba(61, 143, 209, 255)
                } else if map.sand.contains(&(x, y)) {
                    Color::from_rgba(236, 215, 156, 255)
                } else if map.road.contains(&(x, y)) {
                    Color::from_rgba(208, 178, 128, 255)
                } else if WorldMap::in_rect(map.farm, x, y) {
                    Color::from_rgba(168, 112, 74, 255)
                } else if (x + y) % 2 == 0 {
                    Color::from_rgba(104, 174, 88, 255)
                } else {
                    Color::from_rgba(96, 166, 82, 255)
                };
                let c = Color::new(col.r * tint.r, col.g * tint.g, col.b * tint.b, 1.0);
                draw_rectangle(x as f32 * TILE, y as f32 * TILE, TILE + 0.2, TILE + 0.2, c);
            }
        }

        // 2. Houses (culled)
        for h in &map.houses {
            if h.x + h.w < x0 - 4 || h.x > x1 + 4 || h.y + h.h < y0 - 4 || h.y > y1 + 4 { continue; }
            let px = h.x as f32 * TILE - 8.0;
            let py = (h.y + h.h) as f32 * TILE - 58.0;
            if let Some(tex) = &houses_tex {
                let col_i = (h.id % 20) as f32;
                let row_i = (h.id / 20) as f32;
                let cw = (tex.width() / 20.0).min(64.0);
                let ch = cw;
                draw_texture_ex(
                    tex, px, py, tint,
                    DrawTextureParams {
                        source: Some(Rect::new(col_i * cw, row_i * ch, cw, ch)),
                        dest_size: Some(vec2(64.0, 64.0)),
                        ..Default::default()
                    },
                );
            } else {
                draw_rectangle(px + 8.0, py + 18.0, 48.0, 38.0, Color::from_rgba(214, 102, 76, 255));
            }
        }

        // 3. Trees (culled)
        for t in &map.trees {
            if t.x < x0 - 3 || t.x > x1 + 3 || t.y < y0 - 3 || t.y > y1 + 3 { continue; }
            let px = t.x as f32 * TILE;
            let py = t.y as f32 * TILE;
            draw_circle(px + 8.0, py + 14.0, 9.0 * t.scale, Color::new(0.05, 0.08, 0.04, 0.25));
            if let Some(tex) = &trees_tex {
                let cols = 30.0f32;
                let cw = tex.width() / cols;
                let ch = tex.height() / 20.0;
                let sx = (t.id % 30) as f32 * cw;
                let sy = ((t.id / 30) % 20) as f32 * ch;
                draw_texture_ex(
                    tex,
                    px + 8.0 - 24.0 * t.scale,
                    py + 16.0 - 50.0 * t.scale,
                    tint,
                    DrawTextureParams {
                        source: Some(Rect::new(sx, sy, cw, ch)),
                        dest_size: Some(vec2(48.0 * t.scale, 56.0 * t.scale)),
                        ..Default::default()
                    },
                );
            }
        }

        // 4. Player sprite + contact shadow
        draw_circle(player_pos.x + 8.0, player_pos.y + 14.0, 5.5, Color::new(0.05, 0.08, 0.04, 0.3));
        if let Some(pt) = &player_tex {
            draw_texture_ex(
                pt,
                player_pos.x,
                player_pos.y - 9.0,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(0.0, 24.0, 16.0, 24.0)),
                    dest_size: Some(vec2(16.0, 24.0)),
                    ..Default::default()
                },
            );
        } else {
            draw_rectangle(player_pos.x + 2.0, player_pos.y - 4.0, 12.0, 18.0, Color::from_rgba(255, 130, 168, 255));
        }

        // 5. Night fireflies (kunang-kunang)
        if game_hour >= 17.5 || game_hour < 5.5 {
            for f in &fireflies {
                let fp = f.home + vec2((time_acc * f.speed + f.phase).sin() * 18.0, (time_acc * f.speed * 0.7 + f.phase).cos() * 12.0);
                let pulse = ((time_acc * f.blink + f.phase).sin() * 0.5 + 0.5).powi(2);
                if pulse > 0.1 {
                    draw_circle(fp.x, fp.y, 4.5, Color::new(0.76, 1.0, 0.36, pulse * 0.2));
                    draw_circle(fp.x, fp.y, 1.4, Color::new(1.0, 1.0, 0.78, pulse));
                }
            }
        }

        // 6. Crisp Screen HUD
        set_default_camera();
        let hh = game_hour.floor() as i32;
        let mm = ((game_hour.fract()) * 60.0) as i32;
        draw_rectangle(12.0, 12.0, 220.0, 34.0, Color::new(0.14, 0.09, 0.06, 0.78));
        draw_text(&format!("Viana Rust  {:02}:{:02}  {} FPS", hh, mm, get_fps()), 22.0, 34.0, 20.0, Color::from_rgba(255, 244, 214, 255));

        // On-screen touch joystick circle
        draw_circle_lines(pad_center.x, pad_center.y, 48.0, 2.0, Color::new(1.0, 0.96, 0.88, 0.45));
        draw_circle(pad_center.x + dir.x * 20.0, pad_center.y + dir.y * 20.0, 16.0, Color::new(1.0, 0.96, 0.88, 0.4));

        next_frame().await;
    }
}
