use macroquad::prelude::*;
use std::{collections::HashMap, fs};

const RADIUS: i32 = 30;
const VIEW: i32 = 18;
const REACH: f32 = 6.0;
const PLAYER_HEIGHT: f32 = 1.8;
const SAVE_FILE: &str = "world_save.txt";

type Pos = (i32, i32, i32);
const AIR: u8 = 0;
const GRASS: u8 = 1;
const DIRT: u8 = 2;
const STONE: u8 = 3;
const SAND: u8 = 4;
const WOOD: u8 = 5;
const LEAVES: u8 = 6;

fn config() -> Conf {
    Conf {
        window_title: "MinecraftRust - Voxel Sandbox".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4,
        ..Default::default()
    }
}

struct World {
    blocks: HashMap<Pos, u8>,
    edits: HashMap<Pos, u8>,
}

impl World {
    fn new() -> Self {
        let mut w = Self { blocks: HashMap::new(), edits: HashMap::new() };
        for x in -RADIUS..=RADIUS {
            for z in -RADIUS..=RADIUS {
                let h = height_at(x, z);
                for y in 0..=h {
                    let id = if y == h {
                        if h <= 3 { SAND } else { GRASS }
                    } else if y >= h - 3 { DIRT } else { STONE };
                    w.blocks.insert((x, y, z), id);
                }
            }
        }

        // Deterministic trees keep the same layout on every launch.
        for x in (-RADIUS + 2)..(RADIUS - 1) {
            for z in (-RADIUS + 2)..(RADIUS - 1) {
                if hash(x, z) % 103 == 0 && height_at(x, z) > 3 {
                    let g = height_at(x, z);
                    for y in (g + 1)..=(g + 4) {
                        w.blocks.insert((x, y, z), WOOD);
                    }
                    for dx in -2_i32..=2 {
                        for dz in -2_i32..=2 {
                            for dy in 2_i32..=5 {
                                if dx.abs() + dz.abs() + (dy - 3).abs() <= 4 {
                                    w.blocks.entry((x + dx, g + dy, z + dz)).or_insert(LEAVES);
                                }
                            }
                        }
                    }
                }
            }
        }
        w.load();
        w
    }

    fn get(&self, p: Pos) -> u8 {
        self.edits.get(&p).copied().unwrap_or_else(|| self.blocks.get(&p).copied().unwrap_or(AIR))
    }

    fn set(&mut self, p: Pos, id: u8) {
        self.edits.insert(p, id);
    }

    fn save(&self) {
        let mut out = String::from("# x y z block_id; zero removes a block\n");
        for (&(x, y, z), &id) in &self.edits {
            out.push_str(&format!("{x} {y} {z} {id}\n"));
        }
        if let Err(e) = fs::write(SAVE_FILE, out) {
            eprintln!("Save failed: {e}");
        }
    }

    fn load(&mut self) {
        let Ok(data) = fs::read_to_string(SAVE_FILE) else { return; };
        for line in data.lines() {
            let v: Vec<i32> = line.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            if v.len() == 4 && (0..=LEAVES as i32).contains(&v[3]) {
                self.edits.insert((v[0], v[1], v[2]), v[3] as u8);
            }
        }
    }
}

fn height_at(x: i32, z: i32) -> i32 {
    let (x, z) = (x as f32, z as f32);
    (5.0 + (x * 0.19).sin() * 1.5 + (z * 0.16).cos() * 1.3
        + ((x + z) * 0.075).sin() * 1.1).round().clamp(2.0, 9.0) as i32
}

fn hash(x: i32, z: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (z as u32).wrapping_mul(0xd816_3841) ^ 0xcb1a_b31f;
    n ^= n >> 13;
    n = n.wrapping_mul(0x85eb_ca6b);
    n ^ (n >> 16)
}

fn color(id: u8) -> Color {
    match id {
        GRASS => Color::from_rgba(95, 159, 53, 255),
        DIRT => Color::from_rgba(129, 87, 52, 255),
        STONE => Color::from_rgba(125, 127, 130, 255),
        SAND => Color::from_rgba(218, 204, 139, 255),
        WOOD => Color::from_rgba(119, 83, 48, 255),
        LEAVES => Color::from_rgba(55, 126, 54, 255),
        _ => MAGENTA,
    }
}

fn block_name(id: u8) -> &'static str {
    match id {
        GRASS => "Grass", DIRT => "Dirt", STONE => "Stone",
        SAND => "Sand", WOOD => "Wood", LEAVES => "Leaves", _ => "Empty",
    }
}

fn raycast(w: &World, origin: Vec3, dir: Vec3) -> Option<(Pos, Pos)> {
    let mut previous = (origin.x.floor() as i32, origin.y.floor() as i32, origin.z.floor() as i32);
    for i in 1..=(REACH / 0.04) as usize {
        let p = origin + dir * (i as f32 * 0.04);
        let current = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        if current != previous && w.get(current) != AIR {
            return Some((current, previous));
        }
        previous = current;
    }
    None
}

fn draw_world(w: &World, player: Vec3) {
    let cx = player.x.floor() as i32;
    let cz = player.z.floor() as i32;
    for x in (cx - VIEW).max(-RADIUS)..=(cx + VIEW).min(RADIUS) {
        for z in (cz - VIEW).max(-RADIUS)..=(cz + VIEW).min(RADIUS) {
            let top = height_at(x, z) + 7;
            for y in 0..=top {
                let p = (x, y, z);
                let id = w.get(p);
                if id == AIR { continue; }
                let visible = w.get((x + 1, y, z)) == AIR || w.get((x - 1, y, z)) == AIR
                    || w.get((x, y + 1, z)) == AIR || w.get((x, y - 1, z)) == AIR
                    || w.get((x, y, z + 1)) == AIR || w.get((x, y, z - 1)) == AIR;
                if visible {
                    draw_cube(vec3(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5),
                        vec3(1.0, 1.0, 1.0), None, color(id));
                }
            }
        }
    }
}

fn draw_hud(selected: usize, hotbar: &[u8; 5], saved: bool) {
    let (sw, sh) = (screen_width(), screen_height());
    draw_line(sw * 0.5 - 8.0, sh * 0.5, sw * 0.5 + 8.0, sh * 0.5, 2.0, WHITE);
    draw_line(sw * 0.5, sh * 0.5 - 8.0, sw * 0.5, sh * 0.5 + 8.0, 2.0, WHITE);

    let size = 56.0;
    let gap = 6.0;
    let left = (sw - (size * 5.0 + gap * 4.0)) * 0.5;
    let top = sh - size - 22.0;
    for (i, id) in hotbar.iter().enumerate() {
        let x = left + i as f32 * (size + gap);
        draw_rectangle(x, top, size, size, Color::new(0.05, 0.05, 0.07, 0.82));
        draw_rectangle_lines(x, top, size, size, if i == selected { 3.0 } else { 1.0 },
            if i == selected { YELLOW } else { GRAY });
        draw_rectangle(x + 13.0, top + 12.0, 30.0, 30.0, color(*id));
        draw_text(&(i + 1).to_string(), x + 4.0, top + 13.0, 15.0, WHITE);
    }

    draw_rectangle(12.0, 12.0, 330.0, 112.0, Color::new(0.02, 0.03, 0.04, 0.76));
    draw_text("MINECRAFTRUST  |  VOXEL SANDBOX", 22.0, 35.0, 19.0, WHITE);
    draw_text("WASD move  SPACE jump  SHIFT sprint", 22.0, 60.0, 16.0, LIGHTGRAY);
    draw_text("LMB mine  RMB place  1-5 select", 22.0, 83.0, 16.0, LIGHTGRAY);
    draw_text("ESC mouse  F5 save world", 22.0, 105.0, 16.0, LIGHTGRAY);
    if saved { draw_text("WORLD SAVED", sw - 150.0, 28.0, 18.0, GREEN); }
}

#[macroquad::main(config)]
async fn main() {
    let mut world = World::new();
    let mut player = vec3(0.5, height_at(0, 0) as f32 + 1.0, 0.5);
    let mut velocity_y = 0.0_f32;
    let (mut yaw, mut pitch) = (0.7_f32, -0.15_f32);
    let hotbar = [GRASS, DIRT, STONE, WOOD, LEAVES];
    let mut selected = 0_usize;
    let mut mouse_locked = true;
    let mut saved_timer = 0.0_f32;

    set_cursor_grab(true);
    show_mouse(false);

    loop {
        let dt = get_frame_time().min(0.05);
        saved_timer = (saved_timer - dt).max(0.0);

        if is_key_pressed(KeyCode::Escape) {
            mouse_locked = !mouse_locked;
            set_cursor_grab(mouse_locked);
            show_mouse(!mouse_locked);
        }
        if is_key_pressed(KeyCode::F5) {
            world.save();
            saved_timer = 1.5;
        }

        if is_key_pressed(KeyCode::Key1) { selected = 0; }
        if is_key_pressed(KeyCode::Key2) { selected = 1; }
        if is_key_pressed(KeyCode::Key3) { selected = 2; }
        if is_key_pressed(KeyCode::Key4) { selected = 3; }
        if is_key_pressed(KeyCode::Key5) { selected = 4; }
        let wheel = mouse_wheel().1;
        if wheel > 0.0 { selected = (selected + 4) % 5; }
        if wheel < 0.0 { selected = (selected + 1) % 5; }

        if mouse_locked {
            let delta = mouse_delta_position();
            yaw -= delta.x * 2.8;
            pitch = (pitch + delta.y * 2.2).clamp(-1.45, 1.45);
        }

        let forward = vec3(yaw.cos(), 0.0, yaw.sin());
        let right = vec3(-yaw.sin(), 0.0, yaw.cos());
        let mut movement = Vec3::ZERO;
        if is_key_down(KeyCode::W) { movement += forward; }
        if is_key_down(KeyCode::S) { movement -= forward; }
        if is_key_down(KeyCode::D) { movement += right; }
        if is_key_down(KeyCode::A) { movement -= right; }
        if movement.length_squared() > 0.0 {
            movement = movement.normalize();
            let speed = if is_key_down(KeyCode::LeftShift) { 8.0 } else { 5.0 };
            player.x += movement.x * speed * dt;
            player.z += movement.z * speed * dt;
        }

        let ground = height_at(player.x.floor() as i32, player.z.floor() as i32) as f32 + 1.0;
        if player.y <= ground {
            player.y = ground;
            velocity_y = 0.0;
            if is_key_pressed(KeyCode::Space) { velocity_y = 7.0; }
        } else {
            velocity_y -= 19.0 * dt;
            player.y += velocity_y * dt;
        }

        let camera_pos = player + vec3(0.0, PLAYER_HEIGHT - 0.12, 0.0);
        let direction = vec3(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos()).normalize();
        let hit = raycast(&world, camera_pos, direction);

        if mouse_locked {
            if is_mouse_button_pressed(MouseButton::Left) {
                if let Some((block, _)) = hit { world.set(block, AIR); }
            }
            if is_mouse_button_pressed(MouseButton::Right) {
                if let Some((_, place)) = hit {
                    let center = vec3(place.0 as f32 + 0.5, place.1 as f32 + 0.5, place.2 as f32 + 0.5);
                    let body = player + vec3(0.0, PLAYER_HEIGHT * 0.5, 0.0);
                    let overlaps = (center.x - body.x).abs() < 0.78
                        && (center.y - body.y).abs() < 1.4
                        && (center.z - body.z).abs() < 0.78;
                    if !overlaps && world.get(place) == AIR { world.set(place, hotbar[selected]); }
                }
            }
        }

        clear_background(Color::from_rgba(130, 190, 235, 255));
        set_camera(&Camera3D {
            position: camera_pos,
            target: camera_pos + direction,
            up: vec3(0.0, 1.0, 0.0),
            fovy: 70.0,
            ..Default::default()
        });
        draw_world(&world, player);
        set_default_camera();
        draw_hud(selected, &hotbar, saved_timer > 0.0);

        if !mouse_locked {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.25));
            draw_text("PAUSED - click the window to resume", screen_width() * 0.5 - 190.0,
                screen_height() * 0.5, 24.0, WHITE);
            if is_mouse_button_pressed(MouseButton::Left) {
                mouse_locked = true;
                set_cursor_grab(true);
                show_mouse(false);
            }
        }
        next_frame().await;
    }
}
