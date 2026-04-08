# 🛰️ Orbit

**A high-performance, parallel task orchestrator written in Rust.**

> [!CAUTION]
> **ALPHA STAGE / WORK IN PROGRESS**
> Orbit is currently under active development. It executes shell commands directly on your system. **Use with caution** and only in isolated or non-critical environments.

## ✨ Features

- **JSON Configuration:** Define your tasks, commands, and metadata in a structured `tasks.json` file handled by `serde_json`.
- **Parallel Execution:** Powered by `Rayon` for efficient multi-threaded task processing.

## 🛠️ Installation & Setup

### Prerequisites

- **cargo-make:** (For development checks) `cargo install cargo-make`
- **Rust (Stable):** [Install Rust](https://rustup.rs/)

### Quick Start

1. Clone the repository: `git clone https://github.com/subhrabiswas023/orbit.git`
2. Create a `tasks.json` in the root directory.
3. Run all tasks: `cargo run -- load tasks.json`
