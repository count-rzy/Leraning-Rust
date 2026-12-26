# 🦀 Learning Rust

**Small exercises. Curious experiments. A patient (but very strict) compiler.**

This is my personal Rust learning laboratory: homework, experiments, mistakes, discoveries, and occasional victories. I started learning Rust in December 2026, initially because I wanted to understand how to use it in **Good Morning, Boss!**

## What's here?

| Directory | Purpose |
| --- | --- |
| [`homework/`](homework/) | Self-contained assignments, one Cargo project per homework |
| [`experiments/`](experiments/) | Tiny experiments that don't need to become projects |
| [`notes/`](notes/) | My own Rust discoveries and lessons learned |

## First assignment

**[001 — Python Intro remake](homework/001-python-intro-remake/)**: 10 beginner exercises from my old Python homework, rewritten in Rust. The solutions are deliberately **not included**.

## Run a homework project

Install Rust using [rustup](https://rustup.rs/) and open the repo in VS Code with [rust-analyzer](https://rust-analyzer.github.io/).

```powershell
cd homework/001-python-intro-remake
cargo run
cargo check
cargo fmt --check
cargo clippy
```

Each homework is its own Cargo project; run commands from its directory.

## Ground rules

- Write the solutions myself. AI can explain compiler errors or Rust concepts, but shouldn't complete assignments.
- Start simple: standard library first, no unnecessary dependencies.
- Keep errors and discoveries part of the learning process.
- No deadlines, no streaks, no pressure. This repository is for learning and having fun.

> Rust says no, explains why, and politely teaches me to do better. 🦀
