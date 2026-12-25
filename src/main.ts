type ClassName = "mage" | "warrior" | "archer";
type Snapshot = {
  player: { x: number; y: number; hp: number; max_hp: number; level: number; xp: number; xp_to_next: number; attack: number; defense: number; attack_speed: number; range: number; class_name: ClassName };
  enemies: { x: number; y: number; hp: number; max_hp: number }[];
  kills: number; damage: number; gold: number; enemy_count: number; mode: string;
};
type GameApi = {
  default: () => Promise<void>;
  Game: new () => {
    step(dt: number): void;
    snapshot(): Snapshot;
    set_manual(enabled: boolean): void;
    set_input(x: number, y: number): void;
    set_class(className: string): void;
    set_enemy_count(count: number): void;
  };
};

const canvas = document.querySelector<HTMLCanvasElement>("#arena")!;
const ctx = canvas.getContext("2d", { alpha: false })!;
const loading = document.querySelector<HTMLDivElement>("#loading")!;
const status = document.querySelector<HTMLElement>("#simulation-status")!;
const modeButton = document.querySelector<HTMLButtonElement>("#mode-toggle")!;
const enemySlider = document.querySelector<HTMLInputElement>("#enemy-slider")!;
const keys = new Set<string>();
const WORLD_SIZE = 2048;
const FIXED_STEP = 1 / 60;
let game: InstanceType<GameApi["Game"]>;
let latest: Snapshot | null = null;
let manual = false;
let lastFrame = 0;
let accumulator = 0;
let frames = 0;
let fpsTime = 0;

function resizeCanvas(): void {
  const rect = canvas.getBoundingClientRect();
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  canvas.width = Math.max(1, Math.floor(rect.width * dpr));
  canvas.height = Math.max(1, Math.floor(rect.height * dpr));
}

function draw(snapshot: Snapshot): void {
  const width = canvas.width;
  const height = canvas.height;
  const scale = Math.min(width, height) / WORLD_SIZE;
  const mapSize = WORLD_SIZE * scale;
  const offsetX = (width - mapSize) / 2;
  const offsetY = (height - mapSize) / 2;
  ctx.fillStyle = "#08090b";
  ctx.fillRect(0, 0, width, height);
  ctx.fillStyle = "#77797d";
  ctx.fillRect(offsetX, offsetY, mapSize, mapSize);
  ctx.strokeStyle = "#050506";
  ctx.lineWidth = Math.max(3, scale * 12);
  ctx.strokeRect(offsetX, offsetY, mapSize, mapSize);

  for (const enemy of snapshot.enemies) {
    const x = offsetX + enemy.x * scale;
    const y = offsetY + enemy.y * scale;
    ctx.fillStyle = "#f1d8d8";
    ctx.fillRect(x - 2.5, y - 2.5, 5, 5);
    ctx.fillStyle = "#c85b62";
    ctx.fillRect(x - 1, y - 1, 2, 2);
  }

  const player = snapshot.player;
  const colors: Record<ClassName, string> = { mage: "#b65cff", warrior: "#ff4c4c", archer: "#43d477" };
  const px = offsetX + player.x * scale;
  const py = offsetY + player.y * scale;
  ctx.fillStyle = "#171719";
  ctx.fillRect(px - 5, py - 5, 10, 10);
  ctx.fillStyle = colors[player.class_name];
  ctx.fillRect(px - 3, py - 3, 6, 6);
  ctx.fillStyle = "#ffffff";
  ctx.fillRect(px - 1, py - 1, 2, 2);
}

function updateUi(s: Snapshot): void {
  const p = s.player;
  const set = (id: string, value: string | number) => { document.getElementById(id)!.textContent = String(value); };
  set("class-name", p.class_name[0].toUpperCase() + p.class_name.slice(1));
  set("level", `LV. ${p.level}`);
  set("health", `${Math.ceil(p.hp)} / ${p.max_hp}`);
  document.querySelector<HTMLElement>("#health-bar")!.style.width = `${Math.max(0, p.hp / p.max_hp * 100)}%`;
  set("attack", p.attack); set("defense", p.defense); set("attack-speed", p.attack_speed.toFixed(1)); set("range", p.range);
  set("xp", `${p.xp} / ${p.xp_to_next}`);
  document.querySelector<HTMLElement>("#xp-bar")!.style.width = `${Math.min(100, p.xp / p.xp_to_next * 100)}%`;
  set("enemy-count", s.enemy_count); set("kills", s.kills); set("damage", s.damage); set("gold", s.gold);
  set("progress-level", p.level); set("next-level", `${p.xp_to_next} XP`);
  set("coordinates", `${Math.round(p.x)}, ${Math.round(p.y)}`);
}

function frame(time: number): void {
  if (!lastFrame) lastFrame = time;
  const elapsed = Math.min((time - lastFrame) / 1000, 0.1);
  lastFrame = time;
  accumulator += elapsed;
  if (manual) {
    const x = (keys.has("d") || keys.has("arrowright") ? 1 : 0) - (keys.has("a") || keys.has("arrowleft") ? 1 : 0);
    const y = (keys.has("s") || keys.has("arrowdown") ? 1 : 0) - (keys.has("w") || keys.has("arrowup") ? 1 : 0);
    game.set_input(x, y);
  } else {
    game.set_input(0, 0);
  }
  while (accumulator >= FIXED_STEP) {
    game.step(FIXED_STEP);
    accumulator -= FIXED_STEP;
  }
  latest = game.snapshot();
  draw(latest);
  updateUi(latest);
  frames++;
  fpsTime += elapsed;
  if (fpsTime >= 0.5) {
    document.querySelector("#fps")!.textContent = String(Math.round(frames / fpsTime));
    frames = 0; fpsTime = 0;
  }
  requestAnimationFrame(frame);
}

modeButton.addEventListener("click", () => {
  manual = !manual;
  game.set_manual(manual);
  modeButton.textContent = manual ? "SWITCH TO AUTO" : "SWITCH TO MANUAL";
  document.querySelector("#control-hint")!.textContent = manual
    ? "MANUAL: move with WASD or arrow keys. Attacks remain automatic."
    : "AUTO: the character finds and attacks the nearest enemy.";
});
document.querySelectorAll<HTMLButtonElement>(".class-button").forEach(button => {
  button.addEventListener("click", () => {
    const chosen = button.dataset.class as ClassName;
    game.set_class(chosen);
    document.querySelectorAll(".class-button").forEach(b => b.classList.toggle("active", b === button));
  });
});
enemySlider.addEventListener("input", () => {
  const count = Number(enemySlider.value);
  document.querySelector("#enemy-setting")!.textContent = String(count);
  game.set_enemy_count(count);
});
window.addEventListener("keydown", e => {
  const key = e.key.toLowerCase();
  if (["w", "a", "s", "d", "arrowup", "arrowdown", "arrowleft", "arrowright"].includes(key)) e.preventDefault();
  keys.add(key);
});
window.addEventListener("keyup", e => keys.delete(e.key.toLowerCase()));
window.addEventListener("blur", () => keys.clear());
window.addEventListener("resize", resizeCanvas);

async function start(): Promise<void> {
  try {
    const wasmUrl = new URL("../wasm/pkg/pixelrpg.js", import.meta.url).href;
    const wasm = await import(/* @vite-ignore */ wasmUrl) as GameApi;
    await wasm.default();
    game = new wasm.Game();
    game.set_enemy_count(Number(enemySlider.value));
    resizeCanvas();
    loading.remove();
    status.textContent = "RUST SIMULATION ONLINE";
    requestAnimationFrame(frame);
  } catch (error) {
    loading.textContent = "WASM NOT BUILT — RUN wasm-pack build rust --target web --out-dir ../wasm/pkg --out-name pixelrpg";
    status.textContent = "SIMULATION UNAVAILABLE";
    console.error(error);
  }
}
void start();
