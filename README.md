# 🎄 Advent of Code

[![Rust](https://img.shields.io/badge/Rust-fde7d5?style=for-the-badge&logo=rust&logoColor=black)](.)

This repository contains my solutions for the [Advent of Code](https://adventofcode.com/) programming puzzles.

The project is structured as a **Cargo Workspace**, allowing for shared logic between years while keeping dependencies and compilation artifacts isolated per year.

## 📂 Project Structure

The repository is organized by year:

```text
AdventOfCode/
├── common/             # Shared library
├── 2025/               # Solutions for 2025
├── 2026/               # Solutions for 2026
│   ├── inputs/         # Puzzle inputs
│   └── src/
│       ├── main.rs     # CLI runner
│       └── days        # Daily solution modules
└── Cargo.toml          # Workspace configuration
```

## 🚀 Usage

You can run solutions through shell script, located in year folder.

## 🚩 Progress

| Year | Stars | Languages | Notes |
|------|-------|-----------|-------|
| 2025 | 24/24 | Rust      | Done! |
| 2026 | 1/24 | Rust      | W.I.P |

## ⚖️ Disclaimer

- **Spoilers**: The source code obviously contains spoilers.

*Happy Hacking! Solving since 2025 😎* 🦀