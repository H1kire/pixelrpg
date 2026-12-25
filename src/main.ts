import "./style.css";

type ClassName = "mage" | "warrior" | "archer";
type Snapshot = {
  player: {
    x: number; y: number; hp: number; max_hp: number; level: number; xp: number;
    xp_to_next: number; attack: number; defense: number; move_speed: number;
    attack_speed: number; range: number; class_name: ClassName;
  };
  enemies: { x: number; y: number; hp: number; max_hp: number }[];
  kills: number; damage: number; gold: number; enemy_count: number;
  target_enemy_count: number; mode: string; is_alive: boolean;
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
    restart(): void;
  };
};

const canvas = document.querySelector<HTMLCanvasElement>("#arena")!;
const ctx = canvas.getContext("2d", { alpha: false })!;
const loading = document.querySelector<HTMLDivElement>("#loading")!;
const status = document.querySelector<HTMLElement>("#simulation-status")!;
const modeButton = document.querySelector<HTMLButtonElement>("#mode-toggle")!;
const restartButton = document.querySelector<HTMLButtonElement>("#restart-button")!;
const enemySlider = document.querySelector<HTMLInputElement>("#enemy-slider")!;
const gameOver = document.querySelector<HTMLDivElement>("#game-over")!;
const keys = new Set<string>();
const WORLD_SIZE = 2048;
const FIXED_STEP = 1 / 60;
const MAX_FRAME_TIME = 0.1;
let game: InstanceType<GameApi["Game"]>;
let manual = false;
let lastFrame = 0;
let accumulator = 0;
let frames = 0;
let fpsTime = 0;
let wasAlive = true;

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
  const pixel = Math.max(2, Math.round(5 * Math.min(window.devicePixelRatio || 1, 2)));

  ctx.fillStyle = "#08090b";
  ctx.fillRect(0, 0, width, height);
  ctx.fillStyle = "#77797d";
  ctx.fillRect(offsetX, offsetY, mapSize, mapSize);
  ctx.strokeStyle = "#050506";
  ctx.lineWidth = Math.max(3, scale * 12);
  ctx.strokeRect(offsetX, offsetY, mapSize, mapSize);

  for (const enemy of snapshot.enemies) {
    const x = Math.round(offsetX + enemy.x * scale);
    const y = Math.round(offsetY + enemy.y * scale);
    ctx.fillStyle = "#f1d8d8";
    ctx.fillRect(x - pixel / 2, y - pixel / 2, pixel, pixel);
    ctx.fillStyle = "#c85b62";
    ctx.fillRect(x - pixel / 4, y - pixel / 4, Math.max(1, pixel / 2), Math.max(1, pixel / 2));
  }

  const player = snapshot.player;
  const colors: Record<ClassName, string> = {
    mage: "#b65cff",
    warrior: "#ff4c4c",
    archer: "#43d477",
  };
  const px = Math.round(offsetX + player.x * scale);
  const py = Math.round(offsetY + player.y * scale);
  ctx.fillStyle = "#171719";
  ctx.fillRect(px - pixel, py - pixel, pixel * 2, pixel * 2);
  ctx.fillStyle = colors[player.class_name];
  ctx.fillRect(px - Math.ceil(pixel / 2), py - Math.ceil(pixel / 2), pixel, pixel);
  ctx.fillStyle = "#ffffff";
  ctx.fillRect(px - 1, py - 1, 2, 2);
}

function updateUi(snapshot: Snapshot): void {
  const player = snapshot.player;
  const set = (id: string, value: string | number) => {
    document.getElementById(id)!.textContent = String(value);
  };

  set("class-name", player.class_name[0].toUpperCase() + player.class_name.slice(1));
  set("level", `LV. ${player.level}`);
  set("health", `${Math.ceil(player.hp)} / ${player.max_hp}`);
  document.querySelector<HTMLElement>("#health-bar")!.style.width =
    `${Math.max(0, player.hp / player.max_hp * 100)}%`;
  set("attack", player.attack.toFixed(1));
  set("defense", player.defense.toFixed(1));
  set("attack-speed", player.attack_speed.toFixed(1));
  set("range", player.range);
  set("xp", `${player.xp} / ${player.xp_to_next}`);
  document.querySelector<HTMLElement>("#xp-bar")!.style.width =
    `${Math.min(100, player.xp / player.xp_to_next * 100)}%`;
  set("enemy-count", snapshot.enemy_count);
  set("enemy-setting", snapshot.target_enemy_count);
  set("kills", snapshot.kills);
  set("damage", snapshot.damage);
  set("gold", snapshot.gold);
  set("progress-level", player.level);
  set("next-level", `${player.xp_to_next} XP`);
  set("coordinates", `${Math.round(player.x)}, ${Math.round(player.y)}`);

  const alive = snapshot.is_alive;
  set("player-status", alive ? "ACTIVE" : "DEFEATED");
  if (alive !== wasAlive) {
    wasAlive = alive;
    gameOver.hidden = alive;
    status.textContent = alive ? "RUST SIMULATION ONLINE" : "PLAYER DEFEATED";
  }
}

function readMovementInput(): void {
  if (!manual) {
    game.set_input(0, 0);
    return;
  }

  const x =
    (keys.has("d") || keys.has("arrowright") ? 1 : 0) -
    (keys.has("a") || keys.has("arrowleft") ? 1 : 0);
  const y =
    (keys.has("s") || keys.has("arrowdown") ? 1 : 0) -
    (keys.has("w") || keys.has("arrowup") ? 1 : 0);
  game.set_input(x, y);
}

function frame(time: number): void {
  if (!lastFrame) lastFrame = time;
  const elapsed = Math.min((time - lastFrame) / 1000, MAX_FRAME_TIME);
  lastFrame = time;
  accumulator += elapsed;
  readMovementInput();

  while (accumulator >= FIXED_STEP) {
    game.step(FIXED_STEP);
    accumulator -= FIXED_STEP;
  }

  const snapshot = game.snapshot();
  draw(snapshot);
  updateUi(snapshot);

  frames += 1;
  fpsTime += elapsed;
  if (fpsTime >= 0.5) {
    document.querySelector("#fps")!.textContent = String(Math.round(frames / fpsTime));
    frames = 0;
    fpsTime = 0;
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

function restartRun(): void {
  game.restart();
  wasAlive = true;
  gameOver.hidden = true;
  status.textContent = "RUST SIMULATION ONLINE";
  accumulator = 0;
}

restartButton.addEventListener("click", restartRun);
document.querySelector<HTMLButtonElement>("#game-over-restart")!.addEventListener("click", restartRun);

document.querySelectorAll<HTMLButtonElement>(".class-button").forEach((button) => {
  button.addEventListener("click", () => {
    const chosen = button.dataset.class as ClassName;
    game.set_class(chosen);
    document.querySelectorAll(".class-button").forEach((item) => {
      item.classList.toggle("active", item === button);
    });
  });
});

enemySlider.addEventListener("input", () => {
  game.set_enemy_count(Number(enemySlider.value));
});

window.addEventListener("keydown", (event) => {
  const key = event.key.toLowerCase();
  if (["w", "a", "s", "d", "arrowup", "arrowdown", "arrowleft", "arrowright"].includes(key)) {
    event.preventDefault();
  }
  keys.add(key);
});

window.addEventListener("keyup", (event) => keys.delete(event.key.toLowerCase()));
window.addEventListener("blur", () => keys.clear());
window.addEventListener("resize", resizeCanvas);

async function start(): Promise<void> {
  try {
    const wasmUrl = new URL("wasm/pixelrpg.js", document.baseURI).href;
    const wasm = (await import(/* @vite-ignore */ wasmUrl)) as GameApi;
    await wasm.default();
    game = new wasm.Game();
    game.set_enemy_count(Number(enemySlider.value));
    resizeCanvas();
    loading.remove();
    status.textContent = "RUST SIMULATION ONLINE";
    requestAnimationFrame(frame);
  } catch (error) {
    loading.textContent =
      "WASM NOT BUILT — INSTALL wasm-pack AND RUN npm run build:wasm";
    status.textContent = "SIMULATION UNAVAILABLE";
    console.error(error);
  }
}

void start();
