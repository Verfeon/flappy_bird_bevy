# Flappy Bird

A **Flappy Bird** game built with **Bevy**, inspired by the tutorial
<https://www.rustadventure.dev/flappy-bird/bevy-0.18/how-to-start-a-new-bevy-game>.

## 📘 About

This project starts from the tutorial’s foundations and has been **improved** with:

- a **clearer module structure** (`player`, `pipe`, `score`)
- a **more maintainable Bevy architecture**
- **unit tests** covering player behavior, pipe logic, and score handling
- a cleaner separation of gameplay and collision logic

## 🎮 Features

### From the tutorial

- Control the bird with the mouse or the space bar
- Pipe generation and movement
- Score management
- Collision detection
- Game reset after the end state

### Added features

- **Progressive difficulty** with increasing pipe speed as the game progresses
- **Vertical pipe movement** for enhanced gameplay challenge

## 🚀 Run the project

Prerequisites: Rust and Cargo installed.

```bash
cargo run
```

## 🧪 Run the tests

```bash
cargo test
```

## 🛠️ Project structure

- `src/main.rs`: application entry point and collision handling
- `src/lib.rs`: shared constants and game events
- `src/player.rs`: player logic, controls, gravity, and respawn
- `src/pipe.rs`: pipe spawning and movement
- `src/score.rs`: score management

## ✨ Note

This project is mainly a **learning and refactoring exercise** based on the Bevy tutorial, with extra attention to readability and test coverage.
