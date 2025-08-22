# Clash Clone - Bevy Game Engine

A Clash Royale-inspired real-time strategy game built with the Bevy game engine in Rust.

## Features

- **Tower Defense Gameplay**: Defend your towers while attacking enemy towers
- **Card System**: Deploy units using cards that cost elixir
- **Elixir Management**: Regenerating resource system for deploying units
- **Unit AI**: Automatic targeting and pathfinding for spawned units
- **Two Teams**: Player (blue) vs Enemy (red) with AI opponent
- **Game States**: Main menu, playing, paused, and game over states

## Game Structure

### Core Components
- **Towers**: King tower (5000 HP) and Princess towers (3000 HP) for each team
- **Units**: Spawnable troops with health, damage, movement speed, and attack range
- **Cards**: Knight (3 elixir), Archer (3 elixir), Giant (5 elixir), Fireball (4 elixir)
- **Elixir**: Resource that regenerates over time (max 10, ~1 per second)

### Controls
- Click on a card to select it
- Click on your side of the battlefield to spawn the unit
- Units automatically move toward and attack enemy towers/units

## Building and Running

### Prerequisites
- Rust (latest stable version)
- Cargo

### Build
```bash
cargo build --release
```

### Run
```bash
cargo run
```

### Development Mode (faster compilation)
```bash
cargo run
```

## Project Structure

```
src/
├── main.rs         # Entry point and app setup
├── game.rs         # Main game logic and systems
├── menu.rs         # Main menu implementation
├── components.rs   # ECS components (Tower, Unit, Card, etc.)
├── resources.rs    # Game resources (Elixir, Timer, etc.)
└── systems.rs      # Core game systems (movement, combat, targeting)
```

## Next Steps for Enhancement

1. **More Units**: Add different unit types with unique behaviors
2. **Spells**: Implement area-effect spells like Fireball
3. **Better Graphics**: Replace colored squares with sprites
4. **Sound Effects**: Add audio feedback for actions
5. **Multiplayer**: Network play support
6. **Deck Building**: Allow players to customize their card deck
7. **Victory Conditions**: Proper win/loss detection
8. **Lane System**: Implement proper lanes with bridges

## Dependencies

- `bevy`: Game engine framework
- `rand`: Random number generation for AI
- `bevy-inspector-egui`: Development tool for inspecting entities

## Performance Notes

The project uses dynamic linking for faster development builds. The optimization profiles are configured to balance compile time and runtime performance.