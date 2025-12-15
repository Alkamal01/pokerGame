# Rusty Poker 🦀♠️

A modern, strong-typed Texas Hold'em Poker engine and CLI game written in Rust.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-2021-orange.svg)

## Overview

This project is a high-performance implementation of poker game logic, featuring a robust hand evaluator, state management for betting rounds, and a multiplayer-ready architecture. It serves as a demonstration of modern Rust practices, including type safety with Enums, custom error handling, and component-based design.

## Features

- **Core Game Engine**: Fully implemented state machine handling Pre-Flop, Flop, Turn, River, and Showdown phases.
- **Robust Hand Evaluator**: accurately ranks hands from High Card to Royal Flush, including complex tie-breaking logic (kickers).
- **Betting System**: Supports standard actions: Check, Call, Fold, and Raise, with pot calculation and side-pot extensibility.
- **Type-Safe Design**: Uses Rust `Enums` for Suits, Ranks, and Game Phases to prevent invalid states at compile time.
- **Interactive CLI**: A command-line interface to simulate a 3-player game loop.

## Installation & Usage

Ensure you have [Rust installed](https://www.rust-lang.org/tools/install).

1. **Clone the repository:**
   ```bash
   git clone https://github.com/Alkamal01/pokerGame.git
   cd pokerGame
   ```

2. **Run the game:**
   ```bash
   cargo run
   ```

3. **Run tests:**
   ```bash
   cargo test
   ```

## Technical Highlights

- **`src/evaluator.rs`**:  Implements `Ord` for `HandRank` to allow easy comparison of hands like `flush > straight`.
- **`src/game.rs`**: Manages the game flow, enforcing rules like "min-raise" and betting equalization before advancing rounds.
- **`src/models.rs`**: Separates data structures (`Player`, `Pot`) from logic for clean architecture.

## Future Improvements

- [ ] Networked Multiplayer (TCP/WebSocket)
- [ ] AI Opponents using Monte Carlo Tree Search
- [ ] Graphic User Interface (GUI) via Bevy or Iced

## License

This project is open source and available under the simple public license.
