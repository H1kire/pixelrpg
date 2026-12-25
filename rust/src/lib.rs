use serde::Serialize;
use wasm_bindgen::prelude::*;

const ARENA_SIZE: f32 = 2048.0;
const MAX_ENEMIES: usize = 1000;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
enum PlayerClass { Mage, Warrior, Archer }

impl PlayerClass {
    fn from_name(name: &str) -> Self {
        match name { "warrior" => Self::Warrior, "archer" => Self::Archer, _ => Self::Mage }
    }
    fn stats(self) -> (f32, f32, f32, f32, f32) {
        match self {
            Self::Mage => (100.0, 12.0, 3.0, 1.0, 150.0),
            Self::Warrior => (140.0, 18.0, 8.0, 0.8, 24.0),
            Self::Archer => (90.0, 10.0, 2.0, 1.5, 190.0),
        }
    }
}

#[derive(Clone, Serialize)]
struct PlayerView {
    x: f32, y: f32, hp: f32, max_hp: f32, level: u32, xp: u32, xp_to_next: u32,
    attack: f32, defense: f32, attack_speed: f32, range: f32, class_name: PlayerClass,
}
#[derive(Clone, Serialize)]
struct EnemyView { x: f32, y: f32, hp: f32, max_hp: f32 }
#[derive(Serialize)]
struct Snapshot {
    player: PlayerView, enemies: Vec<EnemyView>, kills: u64, damage: u64,
    gold: u64, enemy_count: usize, mode: &'static str,
}
struct Enemy { x: f32, y: f32, hp: f32, attack_timer: f32 }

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
    spawn_seed: u32,
}

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Game {
        let class = PlayerClass::Mage;
        let (hp, attack, defense, speed, range) = class.stats();
        Game {
            player: PlayerView { x: ARENA_SIZE / 2.0, y: ARENA_SIZE / 2.0, hp, max_hp: hp, level: 1, xp: 0, xp_to_next: 30, attack, defense, attack_speed: speed, range, class_name: class },
            enemies: Vec::with_capacity(MAX_ENEMIES), kills: 0, damage: 0, gold: 0,
            manual: false, input_x: 0.0, input_y: 0.0, player_attack_timer: 0.0, spawn_seed: 0xA341316C,
        }
    }

    pub fn set_class(&mut self, name: &str) {
        let class = PlayerClass::from_name(name);
        let (hp, attack, defense, speed, range) = class.stats();
        self.player.class_name = class;
        self.player.max_hp = hp;
        self.player.hp = self.player.hp.min(hp);
        self.player.attack = attack + (self.player.level.saturating_sub(1) as f32 * 1.5);
        self.player.defense = defense;
        self.player.attack_speed = speed;
        self.player.range = range;
    }

    pub fn set_manual(&mut self, enabled: bool) { self.manual = enabled; }
    pub fn set_input(&mut self, x: f32, y: f32) {
        self.input_x = x.clamp(-1.0, 1.0);
        self.input_y = y.clamp(-1.0, 1.0);
    }

    pub fn set_enemy_count(&mut self, count: usize) {
        let target = count.clamp(0, MAX_ENEMIES);
        while self.enemies.len() < target {
            let (x, y) = self.random_position();
            self.enemies.push(Enemy { x, y, hp: 30.0, attack_timer: 0.0 });
        }
        self.enemies.truncate(target);
    }

    fn random_position(&mut self) -> (f32, f32) {
        let mut next = || {
            self.spawn_seed ^= self.spawn_seed << 13;
            self.spawn_seed ^= self.spawn_seed >> 17;
            self.spawn_seed ^= self.spawn_seed << 5;
            self.spawn_seed as f32 / u32::MAX as f32
        };
        (80.0 + next() * (ARENA_SIZE - 160.0), 80.0 + next() * (ARENA_SIZE - 160.0))
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        if dt == 0.0 { return; }
        let move_speed = if self.manual { 230.0 } else { 190.0 };
        if self.manual {
            let len = (self.input_x * self.input_x + self.input_y * self.input_y).sqrt().max(1.0);
            self.player.x += self.input_x / len * move_speed * dt;
            self.player.y += self.input_y / len * move_speed * dt;
        } else if let Some((tx, ty, distance)) = self.nearest_enemy() {
            let stop_distance = self.player.range * 0.82;
            if distance > stop_distance {
                let dx = tx - self.player.x;
                let dy = ty - self.player.y;
                let len = distance.max(0.001);
                self.player.x += dx / len * move_speed * dt;
                self.player.y += dy / len * move_speed * dt;
            }
        }
        self.player.x = self.player.x.clamp(12.0, ARENA_SIZE - 12.0);
        self.player.y = self.player.y.clamp(12.0, ARENA_SIZE - 12.0);

        for enemy in &mut self.enemies {
            let dx = self.player.x - enemy.x;
            let dy = self.player.y - enemy.y;
            let distance = (dx * dx + dy * dy).sqrt().max(0.001);
            if distance > 22.0 {
                enemy.x += dx / distance * 68.0 * dt;
                enemy.y += dy / distance * 68.0 * dt;
            } else {
                enemy.attack_timer -= dt;
                if enemy.attack_timer <= 0.0 {
                    self.player.hp = (self.player.hp - (5.0 - self.player.defense * 0.25).max(1.0)).max(0.0);
                    enemy.attack_timer = 1.0;
                }
            }
        }

        self.player_attack_timer -= dt;
        if self.player_attack_timer <= 0.0 {
            if let Some(index) = self.enemies.iter().enumerate()
                .filter_map(|(i, e)| {
                    let dx = e.x - self.player.x; let dy = e.y - self.player.y;
                    let d2 = dx * dx + dy * dy;
                    (d2 <= self.player.range * self.player.range).then_some((i, d2))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1)).map(|v| v.0)
            {
                let dealt = self.player.attack;
                self.enemies[index].hp -= dealt;
                self.damage += dealt as u64;
                self.player_attack_timer = 1.0 / self.player.attack_speed.max(0.1);
                if self.enemies[index].hp <= 0.0 {
                    self.enemies.swap_remove(index);
                    self.kills += 1;
                    self.gold += 2;
                    self.player.xp += 10;
                    while self.player.xp >= self.player.xp_to_next {
                        self.player.xp -= self.player.xp_to_next;
                        self.player.level += 1;
                        self.player.xp_to_next = (self.player.xp_to_next as f32 * 1.35).ceil() as u32;
                        self.player.max_hp += 8.0;
                        self.player.hp = (self.player.hp + 8.0).min(self.player.max_hp);
                        self.player.attack += 1.5;
                    }
                }
            }
        }
    }

    fn nearest_enemy(&self) -> Option<(f32, f32, f32)> {
        self.enemies.iter().map(|e| {
            let dx = e.x - self.player.x; let dy = e.y - self.player.y;
            (e.x, e.y, (dx * dx + dy * dy).sqrt())
        }).min_by(|a, b| a.2.total_cmp(&b.2))
    }

    pub fn snapshot(&self) -> JsValue {
        let view = Snapshot {
            player: self.player.clone(),
            enemies: self.enemies.iter().map(|e| EnemyView { x: e.x, y: e.y, hp: e.hp, max_hp: 30.0 }).collect(),
            kills: self.kills, damage: self.damage, gold: self.gold,
            enemy_count: self.enemies.len(), mode: if self.manual { "manual" } else { "auto" },
        };
        serde_wasm_bindgen::to_value(&view).unwrap_or(JsValue::NULL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_population_is_capped_at_one_thousand() {
        let mut game = Game::new();
        game.set_enemy_count(5000);
        assert_eq!(game.enemies.len(), 1000);
    }

    #[test]
    fn enemy_population_can_be_reduced() {
        let mut game = Game::new();
        game.set_enemy_count(1000);
        game.set_enemy_count(12);
        assert_eq!(game.enemies.len(), 12);
    }

    #[test]
    fn player_stays_inside_arena() {
        let mut game = Game::new();
        game.set_manual(true);
        game.set_input(1.0, 1.0);
        for _ in 0..5000 { game.step(1.0 / 60.0); }
        assert!(game.player.x <= ARENA_SIZE - 12.0);
        assert!(game.player.y <= ARENA_SIZE - 12.0);
    }
}
