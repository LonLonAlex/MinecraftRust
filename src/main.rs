use macroquad::prelude::*;
use std::{collections::HashMap, fs};

const WORLD_RADIUS: i32 = 42;
const DEFAULT_VIEW: i32 = 17;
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
const PLANKS: u8 = 7;
const TORCH: u8 = 8;
const ITEM_COUNT: usize = 9;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen { Menu, Playing, Paused, Inventory, Options }

#[derive(Clone, Copy, PartialEq, Eq)]
enum MobKind { Cow, Zombie, Skeleton, Slime }

struct Mob {
    kind: MobKind,
    pos: Vec3,
    direction: f32,
    animation: f32,
    health: f32,
    attack_cooldown: f32,
    wander_timer: f32,
}

struct World {
    blocks: HashMap<Pos, u8>,
    edits: HashMap<Pos, u8>,
}

fn config() -> Conf {
    Conf {
        window_title: "MinecraftRust".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4,
        ..Default::default()
    }
}

impl World {
    fn new() -> Self {
        let mut world = Self { blocks: HashMap::new(), edits: HashMap::new() };
        for x in -WORLD_RADIUS..=WORLD_RADIUS {
            for z in -WORLD_RADIUS..=WORLD_RADIUS {
                let height = terrain_height(x, z);
                for y in 0..=height {
                    let block = if y == height {
                        if height <= 3 { SAND } else { GRASS }
                    } else if y >= height - 3 { DIRT } else { STONE };
                    world.blocks.insert((x, y, z), block);
                }
            }
        }

        for x in (-WORLD_RADIUS + 2)..(WORLD_RADIUS - 1) {
            for z in (-WORLD_RADIUS + 2)..(WORLD_RADIUS - 1) {
                if hash(x, z) % 87 == 0 && terrain_height(x, z) > 3 {
                    let ground = terrain_height(x, z);
                    for y in (ground + 1)..=(ground + 4) {
                        world.blocks.insert((x, y, z), WOOD);
                    }
                    for dx in -2_i32..=2 {
                        for dz in -2_i32..=2 {
                            for dy in 2_i32..=5 {
                                if dx.abs() + dz.abs() + (dy - 3).abs() <= 4 {
                                    world.blocks.entry((x + dx, ground + dy, z + dz)).or_insert(LEAVES);
                                }
                            }
                        }
                    }
                }
            }
        }
        world.load();
        world
    }

    fn get(&self, pos: Pos) -> u8 {
        self.edits.get(&pos).copied()
            .unwrap_or_else(|| self.blocks.get(&pos).copied().unwrap_or(AIR))
    }

    fn set(&mut self, pos: Pos, id: u8) {
        self.edits.insert(pos, id);
    }

    fn top_y(&self, x: i32, z: i32) -> i32 {
        for y in (0..=35).rev() {
            if self.get((x, y, z)) != AIR { return y; }
        }
        0
    }

    fn save(&self) {
        let mut output = String::from("# x y z block_id; zero removes a block\n");
        for (&(x, y, z), &id) in &self.edits {
            output.push_str(&format!("{x} {y} {z} {id}\n"));
        }
        if let Err(error) = fs::write(SAVE_FILE, output) {
            eprintln!("Could not save world: {error}");
        }
    }

    fn load(&mut self) {
        let Ok(data) = fs::read_to_string(SAVE_FILE) else { return; };
        for line in data.lines() {
            let values: Vec<i32> = line.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            if values.len() == 4 && (0..ITEM_COUNT as i32).contains(&values[3]) {
                self.edits.insert((values[0], values[1], values[2]), values[3] as u8);
            }
        }
    }
}

fn terrain_height(x: i32, z: i32) -> i32 {
    let (x, z) = (x as f32, z as f32);
    (6.0 + (x * 0.17).sin() * 1.7 + (z * 0.14).cos() * 1.5
        + ((x + z) * 0.065).sin() * 1.3 + ((x - z) * 0.11).cos() * 0.8)
        .round().clamp(2.0, 11.0) as i32
}

fn hash(x: i32, z: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (z as u32).wrapping_mul(0xd816_3841) ^ 0xcb1a_b31f;
    n ^= n >> 13;
    n = n.wrapping_mul(0x85eb_ca6b);
    n ^ (n >> 16)
}

fn block_name(id: u8) -> &'static str {
    match id {
        GRASS => "Grass", DIRT => "Dirt", STONE => "Stone", SAND => "Sand",
        WOOD => "Wood", LEAVES => "Leaves", PLANKS => "Planks",
        TORCH => "Torch", _ => "Empty",
    }
}

fn base_color(id: u8) -> Color {
    match id {
        GRASS => Color::from_rgba(93, 159, 55, 255),
        DIRT => Color::from_rgba(133, 87, 52, 255),
        STONE => Color::from_rgba(126, 128, 132, 255),
        SAND => Color::from_rgba(220, 207, 146, 255),
        WOOD => Color::from_rgba(135, 94, 55, 255),
        LEAVES => Color::from_rgba(62, 137, 58, 255),
        PLANKS => Color::from_rgba(179, 137, 82, 255),
        TORCH => Color::from_rgba(255, 190, 65, 255),
        _ => MAGENTA,
    }
}

fn make_texture(id: u8) -> Texture2D {
    let base = base_color(id);
    let mut image = Image::gen_image_color(16, 16, base);
    for y in 0..16_u32 {
        for x in 0..16_u32 {
            let noise = hash(x as i32 + id as i32 * 23, y as i32 - id as i32 * 31);
            let variation = 0.76 + (noise % 48) as f32 / 100.0;
            let stripe = if id == WOOD || id == PLANKS {
                if (y / 4) % 2 == 0 { 0.88 } else { 1.0 }
            } else { 1.0 };
            let speck = if id == LEAVES && noise % 7 == 0 { 1.18 } else { 1.0 };
            let shade = variation * stripe * speck;
            let pixel = Color::new(
                (base.r * shade).clamp(0.0, 1.0),
                (base.g * shade).clamp(0.0, 1.0),
                (base.b * shade).clamp(0.0, 1.0),
                1.0
            );
            image.set_pixel(x, y, pixel);
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    texture
}

fn make_textures() -> Vec<Texture2D> {
    (0..ITEM_COUNT).map(|id| make_texture(id as u8)).collect()
}

fn raycast(world: &World, origin: Vec3, direction: Vec3) -> Option<(Pos, Pos)> {
    let mut previous = (origin.x.floor() as i32, origin.y.floor() as i32, origin.z.floor() as i32);
    for step in 1..=(REACH / 0.035) as usize {
        let point = origin + direction * (step as f32 * 0.035);
        let current = (point.x.floor() as i32, point.y.floor() as i32, point.z.floor() as i32);
        if current != previous && world.get(current) != AIR {
            return Some((current, previous));
        }
        previous = current;
    }
    None
}

fn draw_world(world: &World, player: Vec3, textures: &[Texture2D], view: i32, brightness: f32) {
    let cx = player.x.floor() as i32;
    let cz = player.z.floor() as i32;
    let min_x = (cx - view).max(-WORLD_RADIUS);
    let max_x = (cx + view).min(WORLD_RADIUS);
    let min_z = (cz - view).max(-WORLD_RADIUS);
    let max_z = (cz + view).min(WORLD_RADIUS);

    for x in min_x..=max_x {
        for z in min_z..=max_z {
            for y in 0..=world.top_y(x, z) + 10 {
                let pos = (x, y, z);
                let id = world.get(pos);
                if id == AIR { continue; }
                let visible = world.get((x + 1, y, z)) == AIR || world.get((x - 1, y, z)) == AIR
                    || world.get((x, y + 1, z)) == AIR || world.get((x, y - 1, z)) == AIR
                    || world.get((x, y, z + 1)) == AIR || world.get((x, y, z - 1)) == AIR;
                if visible {
                    if id == TORCH {
                        draw_cube(vec3(x as f32 + 0.5, y as f32 + 0.32, z as f32 + 0.5),
                            vec3(0.16, 0.65, 0.16), None, Color::from_rgba(255, 170, 45, 255));
                    } else {
                        let tint = Color::new(brightness, brightness, brightness, 1.0);
                        draw_cube(vec3(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5),
                            vec3(1.0, 1.0, 1.0), Some(&textures[id as usize]), tint);
                    }
                }
            }
        }
    }
}

fn spawn_mobs(world: &World) -> Vec<Mob> {
    let mut mobs = Vec::new();
    let spawns = [
        (MobKind::Cow, -8, 4), (MobKind::Cow, -4, -7), (MobKind::Cow, 7, 9),
        (MobKind::Zombie, 12, -9), (MobKind::Zombie, -14, -12),
        (MobKind::Skeleton, 14, 11), (MobKind::Slime, -12, 14),
    ];
    for (kind, x, z) in spawns {
        mobs.push(Mob {
            kind,
            pos: vec3(x as f32 + 0.5, world.top_y(x, z) as f32 + 1.0, z as f32 + 0.5),
            direction: (hash(x, z) % 628) as f32 / 100.0,
            animation: 0.0,
            health: if kind == MobKind::Cow { 5.0 } else { 7.0 },
            attack_cooldown: 0.0,
            wander_timer: 1.5,
        });
    }
    mobs
}

fn mob_target(mobs: &[Mob], origin: Vec3, direction: Vec3) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (index, mob) in mobs.iter().enumerate() {
        let center = mob.pos + vec3(0.0, 0.85, 0.0);
        let relative = center - origin;
        let along = relative.dot(direction);
        if along < 0.0 || along > REACH { continue; }
        let distance = (relative - direction * along).length();
        if distance < 0.72 && best.map_or(true, |(_, old)| along < old) {
            best = Some((index, along));
        }
    }
    best.map(|(index, _)| index)
}

fn update_mobs(mobs: &mut Vec<Mob>, world: &World, player: Vec3, dt: f32,
    health: &mut f32, damage_flash: &mut f32) -> u32 {
    let mut attacks = 0;
    for mob in mobs.iter_mut() {
        mob.animation += dt * 7.0;
        mob.attack_cooldown = (mob.attack_cooldown - dt).max(0.0);
        mob.wander_timer -= dt;
        let to_player = player - mob.pos;
        let distance = vec2(to_player.x, to_player.z).length();

        match mob.kind {
            MobKind::Zombie | MobKind::Skeleton => {
                if distance < 24.0 && distance > 1.15 {
                    mob.direction = to_player.z.atan2(to_player.x);
                    let speed = if mob.kind == MobKind::Zombie { 1.8 } else { 1.45 };
                    mob.pos.x += mob.direction.cos() * speed * dt;
                    mob.pos.z += mob.direction.sin() * speed * dt;
                }
                if distance < 1.6 && mob.attack_cooldown <= 0.0 {
                    *health = (*health - 1.0).max(0.0);
                    *damage_flash = 0.25;
                    mob.attack_cooldown = 1.15;
                    attacks += 1;
                }
            }
            MobKind::Cow | MobKind::Slime => {
                if mob.wander_timer <= 0.0 {
                    mob.direction += ((hash(mob.pos.x as i32, mob.pos.z as i32) % 100) as f32 / 100.0 - 0.5) * 2.4;
                    mob.wander_timer = 2.0 + (hash(mob.pos.z as i32, mob.pos.x as i32) % 30) as f32 / 10.0;
                }
                let speed = if mob.kind == MobKind::Slime { 1.15 } else { 0.7 };
                mob.pos.x += mob.direction.cos() * speed * dt;
                mob.pos.z += mob.direction.sin() * speed * dt;
            }
        }

        mob.pos.x = mob.pos.x.clamp(-(WORLD_RADIUS as f32 - 1.0), WORLD_RADIUS as f32 - 1.0);
        mob.pos.z = mob.pos.z.clamp(-(WORLD_RADIUS as f32 - 1.0), WORLD_RADIUS as f32 - 1.0);
        let bx = mob.pos.x.floor() as i32;
        let bz = mob.pos.z.floor() as i32;
        mob.pos.y = world.top_y(bx, bz) as f32 + 1.0;
    }
    attacks
}

fn draw_mobs(mobs: &[Mob]) {
    for mob in mobs {
        let swing = mob.animation.sin() * 0.12;
        match mob.kind {
            MobKind::Cow => {
                draw_cube(mob.pos + vec3(0.0, 0.65, 0.0), vec3(0.95, 0.8, 0.48), None, Color::from_rgba(232, 226, 205, 255));
                draw_cube(mob.pos + vec3(0.0, 1.05, 0.29), vec3(0.48, 0.48, 0.45), None, Color::from_rgba(232, 226, 205, 255));
                draw_cube(mob.pos + vec3(0.0, 0.94, 0.52), vec3(0.30, 0.16, 0.12), None, BROWN);
                for (i, dx) in [-0.29_f32, 0.29].iter().enumerate() {
                    let zoff = if i == 0 { swing } else { -swing };
                    draw_cube(mob.pos + vec3(*dx, 0.22, zoff), vec3(0.19, 0.45, 0.2), None, BROWN);
                }
                draw_cube(mob.pos + vec3(-0.49, 0.73, 0.02), vec3(0.12, 0.32, 0.28), None, WHITE);
                draw_cube(mob.pos + vec3(0.49, 0.73, -0.02), vec3(0.12, 0.32, 0.28), None, WHITE);
            }
            MobKind::Zombie => {
                draw_cube(mob.pos + vec3(0.0, 0.62, 0.0), vec3(0.5, 0.75, 0.28), None, Color::from_rgba(45, 125, 68, 255));
                draw_cube(mob.pos + vec3(0.0, 1.22, 0.0), vec3(0.48, 0.48, 0.42), None, Color::from_rgba(89, 160, 91, 255));
                draw_cube(mob.pos + vec3(-0.39, 0.82, 0.12 + swing), vec3(0.18, 0.65, 0.18), None, Color::from_rgba(89, 160, 91, 255));
                draw_cube(mob.pos + vec3(0.39, 0.82, 0.12 - swing), vec3(0.18, 0.65, 0.18), None, Color::from_rgba(89, 160, 91, 255));
                draw_cube(mob.pos + vec3(-0.13, 1.26, 0.22), vec3(0.07, 0.07, 0.035), None, WHITE);
                draw_cube(mob.pos + vec3(0.13, 1.26, 0.22), vec3(0.07, 0.07, 0.035), None, WHITE);
            }
            MobKind::Skeleton => {
                draw_cube(mob.pos + vec3(0.0, 0.64, 0.0), vec3(0.38, 0.72, 0.22), None, Color::from_rgba(210, 210, 194, 255));
                draw_cube(mob.pos + vec3(0.0, 1.22, 0.0), vec3(0.43, 0.43, 0.4), None, Color::from_rgba(222, 222, 207, 255));
                draw_cube(mob.pos + vec3(-0.3, 0.78, 0.05 + swing), vec3(0.12, 0.65, 0.12), None, LIGHTGRAY);
                draw_cube(mob.pos + vec3(0.3, 0.78, 0.05 - swing), vec3(0.12, 0.65, 0.12), None, LIGHTGRAY);
                draw_cube(mob.pos + vec3(-0.1, 1.24, 0.21), vec3(0.07, 0.08, 0.035), None, BLACK);
                draw_cube(mob.pos + vec3(0.1, 1.24, 0.21), vec3(0.07, 0.08, 0.035), None, BLACK);
            }
            MobKind::Slime => {
                let bounce = mob.animation.sin().abs() * 0.22;
                draw_cube(mob.pos + vec3(0.0, 0.43 + bounce, 0.0), vec3(0.82, 0.72, 0.82), None, Color::from_rgba(83, 205, 94, 210));
                draw_cube(mob.pos + vec3(-0.17, 0.48 + bounce, 0.42), vec3(0.09, 0.1, 0.035), None, DARKGREEN);
                draw_cube(mob.pos + vec3(0.17, 0.48 + bounce, 0.42), vec3(0.09, 0.1, 0.035), None, DARKGREEN);
            }
        }
    }
}

fn draw_bar(x: f32, y: f32, label: &str, value: f32, max: f32, fill: Color) {
    draw_text(label, x, y - 4.0, 16.0, WHITE);
    draw_rectangle(x + 62.0, y - 16.0, 120.0, 12.0, Color::new(0.04, 0.04, 0.04, 0.8));
    draw_rectangle(x + 62.0, y - 16.0, 120.0 * (value / max).clamp(0.0, 1.0), 12.0, fill);
}

fn draw_hud(selected: usize, hotbar: &[u8; 9], inventory: &[u32; ITEM_COUNT],
    health: f32, hunger: f32, food: u32, saved: bool, time: f32) {
    let (sw, sh) = (screen_width(), screen_height());
    draw_line(sw * 0.5 - 8.0, sh * 0.5, sw * 0.5 + 8.0, sh * 0.5, 2.0, WHITE);
    draw_line(sw * 0.5, sh * 0.5 - 8.0, sw * 0.5, sh * 0.5 + 8.0, 2.0, WHITE);

    let size = 48.0;
    let gap = 5.0;
    let left = (sw - (size * 9.0 + gap * 8.0)) * 0.5;
    let top = sh - size - 18.0;
    for (i, id) in hotbar.iter().enumerate() {
        let x = left + i as f32 * (size + gap);
        draw_rectangle(x, top, size, size, Color::new(0.035, 0.035, 0.045, 0.87));
        draw_rectangle_lines(x, top, size, size, if i == selected { 3.0 } else { 1.0 },
            if i == selected { YELLOW } else { GRAY });
        if *id == TORCH {
            draw_rectangle(x + 22.0, top + 9.0, 5.0, 29.0, GOLD);
        } else {
            draw_rectangle(x + 10.0, top + 9.0, 28.0, 28.0, base_color(*id));
        }
        draw_text(&(i + 1).to_string(), x + 3.0, top + 12.0, 13.0, WHITE);
        draw_text(&inventory[*id as usize].to_string(), x + 23.0, top + 44.0, 13.0, WHITE);
    }

    draw_bar(18.0, sh - 105.0, "HP", health, 20.0, RED);
    draw_bar(18.0, sh - 75.0, "Food", hunger, 20.0, ORANGE);
    draw_text(&format!("Meat: {food}"), 18.0, sh - 35.0, 17.0, WHITE);
    let hour = ((time / 240.0) * 24.0) as i32;
    draw_text(&format!("{:02}:00", hour), sw - 90.0, 28.0, 20.0, WHITE);
    if saved { draw_text("WORLD SAVED", sw - 180.0, 55.0, 17.0, GREEN); }
}

fn button(label: &str, rect: Rect) -> bool {
    let mouse = mouse_position();
    let hovered = rect.contains(vec2(mouse.0, mouse.1));
    draw_rectangle(rect.x, rect.y, rect.w, rect.h,
        if hovered { Color::from_rgba(105, 105, 105, 245) } else { Color::from_rgba(65, 65, 65, 235) });
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0,
        if hovered { WHITE } else { Color::from_rgba(20, 20, 20, 255) });
    let text_size = 27.0;
    let width = measure_text(label, None, text_size as u16, 1.0).width;
    draw_text(label, rect.x + (rect.w - width) * 0.5, rect.y + rect.h * 0.64, text_size, WHITE);
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn draw_panel(title: &str) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.68));
    draw_rectangle(sw * 0.5 - 255.0, sh * 0.5 - 235.0, 510.0, 470.0,
        Color::from_rgba(42, 42, 42, 250));
    draw_rectangle_lines(sw * 0.5 - 255.0, sh * 0.5 - 235.0, 510.0, 470.0, 3.0, BLACK);
    let width = measure_text(title, None, 34, 1.0).width;
    draw_text(title, (sw - width) * 0.5, sh * 0.5 - 185.0, 34.0, WHITE);
}

fn draw_menu_background(textures: &[Texture2D], elapsed: f32) {
    clear_background(Color::from_rgba(104, 158, 207, 255));
    let angle = elapsed * 0.12;
    set_camera(&Camera3D {
        position: vec3(9.0 * angle.cos(), 5.0, 9.0 * angle.sin()),
        target: vec3(0.0, 1.0, 0.0),
        up: vec3(0.0, 1.0, 0.0),
        fovy: 55.0,
        ..Default::default()
    });
    for x in -5..=5 {
        for z in -5..=5 {
            let h = terrain_height(x, z).min(7);
            for y in 0..=h {
                let id = if y == h { GRASS } else if y >= h - 2 { DIRT } else { STONE };
                draw_cube(vec3(x as f32, y as f32, z as f32),
                    vec3(1.0, 1.0, 1.0), Some(&textures[id as usize]), WHITE);
            }
        }
    }
    set_default_camera();
}

fn draw_inventory(inventory: &[u32; ITEM_COUNT], selected: usize, hotbar: &[u8; 9],
    food: u32) -> (bool, bool, bool) {
    draw_panel("Inventory");
    let sw = screen_width();
    let sh = screen_height();
    draw_text("Blocks and items", sw * 0.5 - 205.0, sh * 0.5 - 130.0, 21.0, LIGHTGRAY);
    let start_x = sw * 0.5 - 205.0;
    let start_y = sh * 0.5 - 105.0;
    let slot = 63.0;
    for id in 1..ITEM_COUNT {
        let col = (id - 1) % 3;
        let row = (id - 1) / 3;
        let x = start_x + col as f32 * 70.0;
        let y = start_y + row as f32 * 70.0;
        draw_rectangle(x, y, 58.0, 58.0, Color::from_rgba(22, 22, 22, 255));
        draw_rectangle_lines(x, y, 58.0, 58.0, 1.0, GRAY);
        if id == TORCH as usize {
            draw_rectangle(x + 27.0, y + 8.0, 5.0, 36.0, GOLD);
        } else {
            draw_rectangle(x + 12.0, y + 10.0, 34.0, 34.0, base_color(id as u8));
        }
        draw_text(block_name(id as u8), x + 3.0, y + 54.0, 11.0, WHITE);
        draw_text(&inventory[id].to_string(), x + 39.0, y + 17.0, 14.0, YELLOW);
    }
    let right_x = sw * 0.5 + 30.0;
    draw_text("Crafting", right_x, sh * 0.5 - 130.0, 21.0, LIGHTGRAY);
    draw_text("1 Wood -> 4 Planks", right_x, sh * 0.5 - 90.0, 15.0, WHITE);
    let craft_planks = button("Craft planks", Rect::new(right_x, sh * 0.5 - 76.0, 185.0, 38.0));
    draw_text("1 Plank + 1 Stone -> 4 Torches", right_x, sh * 0.5 - 18.0, 14.0, WHITE);
    let craft_torches = button("Craft torches", Rect::new(right_x, sh * 0.5 - 4.0, 185.0, 38.0));
    draw_text(&format!("Raw meat: {food}  (press F in game)"), right_x, sh * 0.5 + 62.0, 14.0, WHITE);
    draw_text(&format!("Selected: {}", block_name(hotbar[selected])), sw * 0.5 - 205.0,
        sh * 0.5 + 150.0, 17.0, YELLOW);
    draw_text("E or ESC to close", sw * 0.5 - 85.0, sh * 0.5 + 202.0, 16.0, LIGHTGRAY);
    (craft_planks, craft_torches, button("Close", Rect::new(sw * 0.5 + 30.0, sh * 0.5 + 120.0, 185.0, 42.0)))
}

fn draw_pause() -> (bool, bool, bool) {
    draw_panel("Game paused");
    let sw = screen_width();
    let sh = screen_height();
    let x = sw * 0.5 - 125.0;
    let resume = button("Back to game", Rect::new(x, sh * 0.5 - 115.0, 250.0, 48.0));
    let options = button("Options", Rect::new(x, sh * 0.5 - 52.0, 250.0, 48.0));
    let menu = button("Save and title", Rect::new(x, sh * 0.5 + 11.0, 250.0, 48.0));
    (resume, options, menu)
}

fn draw_options(view: &mut i32, sensitivity: &mut f32) -> bool {
    let sw = screen_width();
    let sh = screen_height();
    draw_panel("Options");
    draw_text(&format!("Render distance: {} blocks", *view), sw * 0.5 - 175.0, sh * 0.5 - 85.0, 20.0, WHITE);
    if button("-", Rect::new(sw * 0.5 + 85.0, sh * 0.5 - 115.0, 45.0, 42.0)) {
        *view = (*view - 1).max(8);
    }
    if button("+", Rect::new(sw * 0.5 + 140.0, sh * 0.5 - 115.0, 45.0, 42.0)) {
        *view = (*view + 1).min(28);
    }
    draw_text(&format!("Mouse sensitivity: {:.1}", *sensitivity), sw * 0.5 - 175.0, sh * 0.5 - 10.0, 20.0, WHITE);
    if button("-", Rect::new(sw * 0.5 + 85.0, sh * 0.5 - 40.0, 45.0, 42.0)) {
        *sensitivity = (*sensitivity - 0.1).max(0.3);
    }
    if button("+", Rect::new(sw * 0.5 + 140.0, sh * 0.5 - 40.0, 45.0, 42.0)) {
        *sensitivity = (*sensitivity + 0.1).min(2.5);
    }
    button("Done", Rect::new(sw * 0.5 - 110.0, sh * 0.5 + 95.0, 220.0, 46.0))
}

#[macroquad::main(config)]
async fn main() {
    let mut world = World::new();
    let textures = make_textures();
    let hotbar = [GRASS, DIRT, STONE, SAND, WOOD, LEAVES, PLANKS, TORCH, STONE];
    let mut inventory = [0_u32; ITEM_COUNT];
    inventory[GRASS as usize] = 24;
    inventory[DIRT as usize] = 24;
    inventory[STONE as usize] = 32;
    inventory[SAND as usize] = 12;
    inventory[WOOD as usize] = 12;
    inventory[LEAVES as usize] = 8;
    inventory[PLANKS as usize] = 4;

    let mut mobs = spawn_mobs(&world);
    let mut player = vec3(0.5, world.top_y(0, 0) as f32 + 1.0, 0.5);
    let mut velocity_y = 0.0_f32;
    let (mut yaw, mut pitch) = (0.7_f32, -0.12_f32);
    let mut selected = 0_usize;
    let mut screen = Screen::Menu;
    let mut options_return = Screen::Menu;
    let mut render_distance = DEFAULT_VIEW;
    let mut sensitivity = 1.0_f32;
    let mut health = 20.0_f32;
    let mut hunger = 20.0_f32;
    let mut raw_meat = 0_u32;
    let mut world_time = 40.0_f32;
    let mut saved_timer = 0.0_f32;
    let mut damage_flash = 0.0_f32;
    let mut autosave_timer = 0.0_f32;
    let mut menu_elapsed = 0.0_f32;

    set_cursor_grab(false);
    show_mouse(true);

    loop {
        let dt = get_frame_time().min(0.05);
        menu_elapsed += dt;
        saved_timer = (saved_timer - dt).max(0.0);
        damage_flash = (damage_flash - dt).max(0.0);

        if screen == Screen::Menu {
            draw_menu_background(&textures, menu_elapsed);
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.24));
            draw_text("MINECRAFT", screen_width() * 0.5 - 190.0, 125.0, 58.0, WHITE);
            draw_text("R U S T   E D I T I O N", screen_width() * 0.5 - 115.0, 158.0, 18.0, YELLOW);
            let x = screen_width() * 0.5 - 145.0;
            let y = screen_height() * 0.5 - 20.0;
            if button("Singleplayer", Rect::new(x, y, 290.0, 54.0)) {
                screen = Screen::Playing;
                set_cursor_grab(true);
                show_mouse(false);
            }
            if button("Options", Rect::new(x, y + 68.0, 290.0, 48.0)) {
                options_return = Screen::Menu;
                screen = Screen::Options;
            }
            if button("Quit", Rect::new(x, y + 128.0, 290.0, 48.0)) {
                break;
            }
            draw_text("Original voxel sandbox built with Rust", 20.0, screen_height() - 24.0, 16.0, WHITE);
            next_frame().await;
            continue;
        }

        if screen == Screen::Options {
            if draw_options(&mut render_distance, &mut sensitivity) {
                screen = options_return;
                if screen == Screen::Playing {
                    set_cursor_grab(true);
                    show_mouse(false);
                }
            }
            next_frame().await;
            continue;
        }

        let active = screen == Screen::Playing;
        if active {
            if is_key_pressed(KeyCode::Escape) {
                screen = Screen::Paused;
                set_cursor_grab(false);
                show_mouse(true);
            } else if is_key_pressed(KeyCode::E) {
                screen = Screen::Inventory;
                set_cursor_grab(false);
                show_mouse(true);
            }
        } else if screen == Screen::Inventory {
            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::E) {
                screen = Screen::Playing;
                set_cursor_grab(true);
                show_mouse(false);
            }
        }

        if screen == Screen::Playing {
            world_time = (world_time + dt * 2.0) % 240.0;
            autosave_timer += dt;
            if autosave_timer > 90.0 {
                world.save();
                autosave_timer = 0.0;
            }

            if is_key_pressed(KeyCode::F5) {
                world.save();
                saved_timer = 1.6;
            }
            if is_key_pressed(KeyCode::Key1) { selected = 0; }
            if is_key_pressed(KeyCode::Key2) { selected = 1; }
            if is_key_pressed(KeyCode::Key3) { selected = 2; }
            if is_key_pressed(KeyCode::Key4) { selected = 3; }
            if is_key_pressed(KeyCode::Key5) { selected = 4; }
            if is_key_pressed(KeyCode::Key6) { selected = 5; }
            if is_key_pressed(KeyCode::Key7) { selected = 6; }
            if is_key_pressed(KeyCode::Key8) { selected = 7; }
            if is_key_pressed(KeyCode::Key9) { selected = 8; }
            let wheel = mouse_wheel().1;
            if wheel > 0.0 { selected = (selected + 8) % 9; }
            if wheel < 0.0 { selected = (selected + 1) % 9; }

            let delta = mouse_delta_position();
            yaw -= delta.x * 2.8 * sensitivity;
            pitch = (pitch + delta.y * 2.2 * sensitivity).clamp(-1.48, 1.48);

            let forward = vec3(yaw.cos(), 0.0, yaw.sin());
            let right = vec3(-yaw.sin(), 0.0, yaw.cos());
            let mut movement = Vec3::ZERO;
            if is_key_down(KeyCode::W) { movement += forward; }
            if is_key_down(KeyCode::S) { movement -= forward; }
            if is_key_down(KeyCode::D) { movement += right; }
            if is_key_down(KeyCode::A) { movement -= right; }
            let moving = movement.length_squared() > 0.0;
            if moving {
                movement = movement.normalize();
                let speed = if is_key_down(KeyCode::LeftShift) { 7.5 } else { 4.8 };
                player.x += movement.x * speed * dt;
                player.z += movement.z * speed * dt;
                hunger = (hunger - dt * 0.003).max(0.0);
            }
            player.x = player.x.clamp(-(WORLD_RADIUS as f32 - 1.0), WORLD_RADIUS as f32 - 1.0);
            player.z = player.z.clamp(-(WORLD_RADIUS as f32 - 1.0), WORLD_RADIUS as f32 - 1.0);

            let ground = world.top_y(player.x.floor() as i32, player.z.floor() as i32) as f32 + 1.0;
            if player.y <= ground {
                player.y = ground;
                velocity_y = 0.0;
                if is_key_pressed(KeyCode::Space) { velocity_y = 7.0; }
            } else {
                velocity_y -= 19.0 * dt;
                player.y += velocity_y * dt;
            }

            if is_key_pressed(KeyCode::F) && raw_meat > 0 && hunger < 20.0 {
                raw_meat -= 1;
                hunger = (hunger + 5.0).min(20.0);
            }
            if hunger >= 18.0 && health < 20.0 {
                health = (health + dt * 0.35).min(20.0);
            } else if hunger <= 0.0 && get_time() % 3.0 < dt as f64 {
                health = (health - 1.0).max(1.0);
            }

            update_mobs(&mut mobs, &world, player, dt, &mut health, &mut damage_flash);

            let camera_pos = player + vec3(0.0, PLAYER_HEIGHT - 0.12, 0.0);
            let direction = vec3(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos()).normalize();
            let block_hit = raycast(&world, camera_pos, direction);
            let mob_hit = mob_target(&mobs, camera_pos, direction);

            if is_mouse_button_pressed(MouseButton::Left) {
                if let Some(index) = mob_hit {
                    mobs[index].health -= 2.0;
                    if mobs[index].health <= 0.0 {
                        if mobs[index].kind == MobKind::Cow { raw_meat += 2; }
                    }
                    mobs.retain(|mob| mob.health > 0.0);
                } else if let Some((block, _)) = block_hit {
                    let id = world.get(block);
                    world.set(block, AIR);
                    if id > AIR && id < ITEM_COUNT as u8 {
                        inventory[id as usize] = inventory[id as usize].saturating_add(1);
                    }
                }
            }

            if is_mouse_button_pressed(MouseButton::Right) {
                if let Some((_, place)) = block_hit {
                    let id = hotbar[selected];
                    let center = vec3(place.0 as f32 + 0.5, place.1 as f32 + 0.5, place.2 as f32 + 0.5);
                    let body = player + vec3(0.0, PLAYER_HEIGHT * 0.5, 0.0);
                    let overlaps = (center.x - body.x).abs() < 0.78
                        && (center.y - body.y).abs() < 1.4
                        && (center.z - body.z).abs() < 0.78;
                    if !overlaps && world.get(place) == AIR && inventory[id as usize] > 0 {
                        world.set(place, id);
                        inventory[id as usize] -= 1;
                    }
                }
            }
        }

        let camera_pos = player + vec3(0.0, PLAYER_HEIGHT - 0.12, 0.0);
        let direction = vec3(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos()).normalize();
        let daylight = ((world_time / 240.0) * std::f32::consts::TAU - 1.4).sin() * 0.5 + 0.5;
        let brightness = 0.35 + daylight * 0.65;
        let sky = Color::new(0.035 + daylight * 0.45, 0.055 + daylight * 0.63, 0.13 + daylight * 0.78, 1.0);
        clear_background(sky);
        set_camera(&Camera3D {
            position: camera_pos,
            target: camera_pos + direction,
            up: vec3(0.0, 1.0, 0.0),
            fovy: 70.0,
            ..Default::default()
        });
        draw_world(&world, player, &textures, render_distance, brightness);
        draw_mobs(&mobs);
        let sun_x = world_time / 240.0 * std::f32::consts::TAU;
        draw_cube(player + vec3(sun_x.cos() * 30.0, 18.0 + sun_x.sin() * 13.0, sun_x.sin() * 30.0),
            vec3(2.0, 2.0, 2.0), None, Color::from_rgba(255, 226, 112, 255));
        if let Some((block, _)) = raycast(&world, camera_pos, direction) {
            draw_cube_wires(vec3(block.0 as f32 + 0.5, block.1 as f32 + 0.5, block.2 as f32 + 0.5),
                vec3(1.015, 1.015, 1.015), WHITE);
        }
        set_default_camera();

        if damage_flash > 0.0 {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
                Color::new(0.7, 0.0, 0.0, damage_flash * 0.35));
        }
        draw_hud(selected, &hotbar, &inventory, health, hunger, raw_meat, saved_timer > 0.0, world_time);

        match screen {
            Screen::Paused => {
                let (resume, options, menu) = draw_pause();
                if resume {
                    screen = Screen::Playing;
                    set_cursor_grab(true);
                    show_mouse(false);
                } else if options {
                    options_return = Screen::Paused;
                    screen = Screen::Options;
                } else if menu {
                    world.save();
                    screen = Screen::Menu;
                    set_cursor_grab(false);
                    show_mouse(true);
                }
            }
            Screen::Inventory => {
                let (craft_planks, craft_torches, close) = draw_inventory(&inventory, selected, &hotbar, raw_meat);
                if craft_planks && inventory[WOOD as usize] > 0 {
                    inventory[WOOD as usize] -= 1;
                    inventory[PLANKS as usize] += 4;
                }
                if craft_torches && inventory[PLANKS as usize] > 0 && inventory[STONE as usize] > 0 {
                    inventory[PLANKS as usize] -= 1;
                    inventory[STONE as usize] -= 1;
                    inventory[TORCH as usize] += 4;
                }
                if close {
                    screen = Screen::Playing;
                    set_cursor_grab(true);
                    show_mouse(false);
                }
            }
            _ => {}
        }

        next_frame().await;
    }
    world.save();
}