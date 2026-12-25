# PixelRPG

A browser-based pixel auto-battler with an incremental progression layer.

## Stack
- Rust + WebAssembly: authoritative simulation, AI, movement and combat.
- TypeScript + Vite: browser UI, input and Canvas rendering.
- Canvas 2D: minimalist arena visualization.

## Current prototype
- 2048 × 2048 world arena.
- Player classes: Mage (purple), Warrior (red), Archer (green).
- Automatic target selection and combat; optional manual WASD control.
- Enemy simulation designed for populations up to 1,000 entities.
- Fixed 60 Hz simulation step, independent from rendering.

## Development
```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
wasm-pack build rust --target web --out-dir ../wasm/pkg --out-name pixelrpg
npm install
npm run dev
```

## Checks
```bash
cargo test --manifest-path rust/Cargo.toml
npm run build
```
