use serde::Serialize;
use wasm_bindgen::prelude::*;

const ARENA_SIZE: f32 = 2048.0;
const PLAYER_RADIUS: f32 = 12.0;
const ENEMY_RADIUS: f32 = 10.0;
const MAX_ENEMIES: usize = 1000;
const ENEMY_RESPAWN_INTERVAL: f32 = 0.35;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
enum PlayerClass {
    Mage,
    Warrior,
    Archer,
}

impl PlayerClass {
    fn from_name(name: &str) -> Self {
        match name {
            "warrior" => Self::Warrior,
            "archer" => Self::Archer,
            _ => Self::Mage,
        }
    }

    fn stats(self) -> (f32, f32, f32, f32, f32, f32) {
        match self {
            Self::Mage => (100.0, 12.0, 3.0, 190.0, 1.0, 150.0),
            Self::Warrior => (140.0, 18.0, 8.0, 170.0, 0.8, 24.0),
            Self::Archer => (90.0, 10.0, 2.0, 205.0, 1.5, 190.0),
        }
    }
}

#[derive(Clone, Serialize)]
struct PlayerView {
    x: f32,
    y: f32,
    hp: f32,
    max_hp: f32,
    level: u32,
    xp: u32,
    xp_to_next: u32,
    attack: f32,
    defense: f32,
    move_speed: f32,
    attack_speed: f32,
    range: f32,
    class_name: PlayerClass,
}

#[derive(Clone, Serialize)]
struct EnemyView {
    x: f32,
    y: f32,
    hp: f32,
    max_hp: f32,
}

#[derive(Serialize)]
struct Snapshot {
    player: PlayerView,
    enemies: Vec<EnemyView>,
    kills: u64,
    damage: u64,
    gold: u64,
    enemy_count: usize,
    target_enemy_count: usize,
    mode: &'static str,
    is_alive: bool,
}

struct Enemy {
    x: f32,
    y: f32,
    hp: f32,
    attack_timer: f32,
    slot_id: u32,
}

#[wasm_bindgen]
pub struct Game {
    player: PlayerView,
    enemies: Vec<Enemy>,
    kills: u64,
    damage: u64,
    gold: u64,
    manual: bool,
    input_x: f32,
    input_y: f32,
    player_attack_timer: f32,
    spawn_timer: f32,
    spawn_seed: u32,
    next_enemy_slot: u32,
    target_enemy_count: usize,
    is_alive: bool,
}

impl Game {
    fn random_unit(&mut self) -> f32 {
        self.spawn_seed ^= self.spawn_seed << 13;
        self.spawn_seed ^= self.spawn_seed >> 17;
        self.spawn_seed ^= self.spawn_seed << 5;
        self.spawn_seed as f32 / u32::MAX as f32
    }

    fn random_position(&mut self) -> (f32, f32) {
        for _ in 0..12 {
            let x = 40.0 + self.random_unit() * (ARENA_SIZE - 80.0);
            let y = 40.0 + self.random_unit() * (ARENA_SIZE - 80.0);
            let dx = x - self.player.x;
            let dy = y - self.player.y;
            if dx * dx + dy * dy > 300.0 * 300.0 {
                return (x, y);
            }
        }

        let angle = self.random_unit() * std::f32::consts::TAU;
        let distance = 450.0 + self.random_unit() * 350.0;
        let x = (self.player.x + angle.cos() * distance).clamp(40.0, ARENA_SIZE - 40.0);
        let y = (self.player.y + angle.sin() * distance).clamp(40.0, ARENA_SIZE - 40.0);
        (x, y)
    }

    fn spawn_enemy(&mut self) {
        let (x, y) = self.random_position();
        let slot_id = self.next_enemy_slot;
        self.next_enemy_slot = (self.next_enemy_slot + 1) % MAX_ENEMIES as u32;
        self.enemies.push(Enemy {
            x,
            y,
            hp: 30.0,
            attack_timer: 0.5,
            slot_id,
        });
    }

    fn nearest_enemy(&self) -> Option<(f32, f32, f32)> {
        self.enemies
            .iter()
            .map(|enemy| {
                let dx = enemy.x - self.player.x;
                let dy = enemy.y - self.player.y;
                (enemy.x, enemy.y, dx * dx + dy * dy)
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(x, y, distance_squared)| (x, y, distance_squared.sqrt()))
    }

    fn award_kill(&mut self) {
        self.kills += 1;
        self.gold += 2;
        self.player.xp += 10;

        while self.player.xp >= self.player.xp_to_next {
            self.player.xp -= self.player.xp_to_next;
            self.player.level += 1;
            self.player.xp_to_next =
                (self.player.xp_to_next as f32 * 1.35).ceil() as u32;
            self.player.max_hp += 8.0;
            self.player.hp = (self.player.hp + 8.0).min(self.player.max_hp);
            self.player.attack += 1.5;
            self.player.defense += 0.25;
        }
    }

    fn apply_class(&mut self, class: PlayerClass, restore_health: bool) {
        let (hp, attack, defense, move_speed, attack_speed, range) = class.stats();
        self.player.class_name = class;
        self.player.max_hp = hp + self.player.level.saturating_sub(1) as f32 * 8.0;
        self.player.attack = attack + self.player.level.saturating_sub(1) as f32 * 1.5;
        self.player.defense = defense + self.player.level.saturating_sub(1) as f32 * 0.25;
        self.player.move_speed = move_speed;
        self.player.attack_speed = attack_speed;
        self.player.range = range;

        if restore_health {
            self.player.hp = self.player.max_hp;
        } else {
            self.player.hp = self.player.hp.min(self.player.max_hp);
        }
    }
}

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Game {
        let class = PlayerClass::Mage;
        let (hp, attack, defense, move_speed, attack_speed, range) = class.stats();

        Game {
            player: PlayerView {
                x: ARENA_SIZE / 2.0,
                y: ARENA_SIZE / 2.0,
                hp,
                max_hp: hp,
                level: 1,
                xp: 0,
                xp_to_next: 30,
                attack,
                defense,
                move_speed,
                attack_speed,
                range,
                class_name: class,
            },
            enemies: Vec::with_capacity(MAX_ENEMIES),
            kills: 0,
            damage: 0,
            gold: 0,
            manual: false,
            input_x: 0.0,
            input_y: 0.0,
            player_attack_timer: 0.0,
            spawn_timer: ENEMY_RESPAWN_INTERVAL,
            spawn_seed: 0xA341_316C,
            next_enemy_slot: 0,
            target_enemy_count: 250,
            is_alive: true,
        }
    }

    pub fn set_class(&mut self, name: &str) {
        self.apply_class(PlayerClass::from_name(name), true);
    }

    pub fn set_manual(&mut self, enabled: bool) {
        self.manual = enabled;
        self.input_x = 0.0;
        self.input_y = 0.0;
    }

    pub fn set_input(&mut self, x: f32, y: f32) {
        self.input_x = x.clamp(-1.0, 1.0);
        self.input_y = y.clamp(-1.0, 1.0);
    }

    pub fn set_enemy_count(&mut self, count: usize) {
        self.target_enemy_count = count.min(MAX_ENEMIES);
        self.enemies.truncate(self.target_enemy_count);

        while self.enemies.len() < self.target_enemy_count {
            self.spawn_enemy();
        }
    }

    pub fn restart(&mut self) {
        let class = self.player.class_name;
        self.player.x = ARENA_SIZE / 2.0;
        self.player.y = ARENA_SIZE / 2.0;
        self.player.level = 1;
        self.player.xp = 0;
        self.player.xp_to_next = 30;
        self.apply_class(class, true);

        self.enemies.clear();
        self.kills = 0;
        self.damage = 0;
        self.gold = 0;
        self.player_attack_timer = 0.0;
        self.spawn_timer = ENEMY_RESPAWN_INTERVAL;
        self.next_enemy_slot = 0;
        self.is_alive = true;
        self.input_x = 0.0;
        self.input_y = 0.0;

        while self.enemies.len() < self.target_enemy_count {
            self.spawn_enemy();
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        if dt == 0.0 || !self.is_alive {
            return;
        }

        if self.manual {
            let input_length = (self.input_x * self.input_x + self.input_y * self.input_y)
                .sqrt()
                .max(1.0);
            self.player.x += self.input_x / input_length * self.player.move_speed * dt;
            self.player.y += self.input_y / input_length * self.player.move_speed * dt;
        } else if let Some((target_x, target_y, distance)) = self.nearest_enemy() {
            let stop_distance = (self.player.range * 0.78).max(8.0);
            if distance > stop_distance {
                let dx = target_x - self.player.x;
                let dy = target_y - self.player.y;
                self.player.x += dx / distance.max(0.001) * self.player.move_speed * dt;
                self.player.y += dy / distance.max(0.001) * self.player.move_speed * dt;
            }
        }

        self.player.x = self
            .player
            .x
            .clamp(PLAYER_RADIUS, ARENA_SIZE - PLAYER_RADIUS);
        self.player.y = self
            .player
            .y
            .clamp(PLAYER_RADIUS, ARENA_SIZE - PLAYER_RADIUS);

        let mut incoming_damage = 0.0;
        for enemy in &mut self.enemies {
            // Assign each enemy a stable point in a compact spiral around the player.
            // This prevents the entire population from collapsing into one coordinate.
            let slot = enemy.slot_id as f32;
            let angle = slot * 2.399_963_1;
            let desired_radius = 20.0 + slot.sqrt() * 4.8;
            let target_x = self.player.x + angle.cos() * desired_radius;
            let target_y = self.player.y + angle.sin() * desired_radius;
            let dx = target_x - enemy.x;
            let dy = target_y - enemy.y;
            let distance_squared = dx * dx + dy * dy;

            if distance_squared > 4.0 {
                let distance = distance_squared.sqrt().max(0.001);
                let travel = (68.0 * dt).min(distance);
                enemy.x += dx / distance * travel;
                enemy.y += dy / distance * travel;
            }

            enemy.x = enemy.x.clamp(ENEMY_RADIUS, ARENA_SIZE - ENEMY_RADIUS);
            enemy.y = enemy.y.clamp(ENEMY_RADIUS, ARENA_SIZE - ENEMY_RADIUS);

            let player_dx = self.player.x - enemy.x;
            let player_dy = self.player.y - enemy.y;
            let player_distance_squared = player_dx * player_dx + player_dy * player_dy;
            let attack_distance = PLAYER_RADIUS + ENEMY_RADIUS + 5.0;

            if player_distance_squared <= attack_distance * attack_distance {
                enemy.attack_timer -= dt;
                if enemy.attack_timer <= 0.0 {
                    incoming_damage += (5.0 - self.player.defense * 0.25).max(1.0);
                    enemy.attack_timer = 1.0;
                }
            }
        }

        self.player.hp = (self.player.hp - incoming_damage).max(0.0);
        if self.player.hp <= 0.0 {
            self.is_alive = false;
            return;
        }

        self.player_attack_timer -= dt;
        if self.player_attack_timer <= 0.0 {
            let attack_range_squared = self.player.range * self.player.range;
            let target = self
                .enemies
                .iter()
                .enumerate()
                .filter_map(|(index, enemy)| {
                    let dx = enemy.x - self.player.x;
                    let dy = enemy.y - self.player.y;
                    let distance_squared = dx * dx + dy * dy;
                    (distance_squared <= attack_range_squared)
                        .then_some((index, distance_squared))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(index, _)| index);

            if let Some(index) = target {
                let dealt = self.player.attack;
                self.enemies[index].hp -= dealt;
                self.damage += dealt.max(0.0) as u64;
                self.player_attack_timer = 1.0 / self.player.attack_speed.max(0.1);

                if self.enemies[index].hp <= 0.0 {
                    self.enemies.swap_remove(index);
                    self.award_kill();
                }
            }
        }

        if self.enemies.len() < self.target_enemy_count {
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0.0 {
                let missing = self.target_enemy_count - self.enemies.len();
                let batch_size = missing.min(4);
                for _ in 0..batch_size {
                    self.spawn_enemy();
                }
                self.spawn_timer = ENEMY_RESPAWN_INTERVAL;
            }
        } else {
            self.spawn_timer = ENEMY_RESPAWN_INTERVAL;
        }
    }

    pub fn snapshot(&self) -> JsValue {
        let view = Snapshot {
            player: self.player.clone(),
            enemies: self
                .enemies
                .iter()
                .map(|enemy| EnemyView {
                    x: enemy.x,
                    y: enemy.y,
                    hp: enemy.hp,
                    max_hp: 30.0,
                })
                .collect(),
            kills: self.kills,
            damage: self.damage,
            gold: self.gold,
            enemy_count: self.enemies.len(),
            target_enemy_count: self.target_enemy_count,
            mode: if self.manual { "manual" } else { "auto" },
            is_alive: self.is_alive,
        };

        serde_wasm_bindgen::to_value(&view).unwrap_or(JsValue::NULL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn population_is_capped_at_one_thousand() {
        let mut game = Game::new();
        game.set_enemy_count(5_000);
        assert_eq!(game.enemies.len(), MAX_ENEMIES);
        assert_eq!(game.target_enemy_count, MAX_ENEMIES);
    }

    #[test]
    fn population_setting_can_be_reduced() {
        let mut game = Game::new();
        game.set_enemy_count(1_000);
        game.set_enemy_count(12);
        assert_eq!(game.enemies.len(), 12);
        assert_eq!(game.target_enemy_count, 12);
    }

    #[test]
    fn defeated_enemies_are_replenished() {
        let mut game = Game::new();
        game.set_enemy_count(1);
        game.enemies[0].x = game.player.x + 10.0;
        game.enemies[0].y = game.player.y;
        game.enemies[0].hp = 1.0;
        game.player_attack_timer = 0.0;

        game.step(1.0 / 60.0);
        for _ in 0..30 {
            game.step(1.0 / 60.0);
        }

        assert_eq!(game.kills, 1);
        assert_eq!(game.enemies.len(), 1);
    }

    #[test]
    fn enemy_slots_spread_population_around_player() {
        let mut game = Game::new();
        game.set_enemy_count(100);
        for _ in 0..600 {
            game.step(1.0 / 60.0);
        }

        let min_x = game.enemies.iter().map(|enemy| enemy.x).fold(f32::INFINITY, f32::min);
        let max_x = game.enemies.iter().map(|enemy| enemy.x).fold(f32::NEG_INFINITY, f32::max);
        let min_y = game.enemies.iter().map(|enemy| enemy.y).fold(f32::INFINITY, f32::min);
        let max_y = game.enemies.iter().map(|enemy| enemy.y).fold(f32::NEG_INFINITY, f32::max);

        assert!(max_x - min_x > 80.0);
        assert!(max_y - min_y > 80.0);
    }

    #[test]
    fn enemy_slot_ids_stay_within_population_capacity() {
        let mut game = Game::new();
        game.set_enemy_count(MAX_ENEMIES);
        assert!(game.enemies.iter().all(|enemy| enemy.slot_id < MAX_ENEMIES as u32));
    }

    #[test]
    fn player_remains_inside_arena() {
        let mut game = Game::new();
        game.set_manual(true);
        game.set_input(1.0, 1.0);

        for _ in 0..5_000 {
            game.step(1.0 / 60.0);
        }

        assert!(game.player.x <= ARENA_SIZE - PLAYER_RADIUS);
        assert!(game.player.y <= ARENA_SIZE - PLAYER_RADIUS);
        assert!(game.player.x >= PLAYER_RADIUS);
        assert!(game.player.y >= PLAYER_RADIUS);
    }

    #[test]
    fn player_can_die_and_restart() {
        let mut game = Game::new();
        game.set_enemy_count(1);
        game.player.hp = 1.0;
        game.enemies[0].x = game.player.x + 10.0;
        game.enemies[0].y = game.player.y;
        game.enemies[0].attack_timer = 0.0;

        game.step(1.0 / 60.0);
        assert!(!game.is_alive);

        game.restart();
        assert!(game.is_alive);
        assert_eq!(game.player.hp, game.player.max_hp);
        assert_eq!(game.kills, 0);
    }

    #[test]
    fn classes_have_distinct_combat_profiles() {
        let mut game = Game::new();
        let mage_range = game.player.range;

        game.set_class("warrior");
        assert!(game.player.range < mage_range);
        assert!(game.player.defense > 3.0);

        game.set_class("archer");
        assert!(game.player.range > mage_range);
        assert!(game.player.move_speed > 190.0);
    }
}
