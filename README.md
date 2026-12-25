# PixelRPG

A browser-based pixel auto-battler with an incremental progression layer.

## Architecture

- **Rust + WebAssembly** own the authoritative simulation, AI, movement, combat and progression.
- **TypeScript** handles input, interface and rendering only.
- **Canvas 2D** draws the arena and entities.
- The simulation advances at a fixed 60 Hz timestep, independent of display refresh rate.

## Prototype features

- Square 2048 × 2048 arena.
- Mage, Warrior and Archer class profiles.
- Automatic nearest-target movement and automatic attacks.
- Optional manual movement with WASD or arrow keys; attacks remain automatic.
- Up to 1,000 active enemies, with gradual replenishment after kills.
- Enemy contact attacks, player death and run restart.
- XP, levels, attack/defense growth and gold.

## Requirements

- Node.js 22+
- Rust stable
- `wasm32-unknown-unknown` target
- `wasm-pack`

## Run locally

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
npm install
npm run dev
```

## Validation

```bash
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo test --manifest-path rust/Cargo.toml
npm run build
```

The production build generates the WASM package in `public/wasm` before Vite bundles the web client.
