# Advent of Code 🖥️

## Repository Overview 👓

This repository holds all the code to my [Advent of Code](https://adventofcode.com) solutions. This was mostly made as a way to learn how to structurally organize and manage a multi-project repository, as well as a fun way to record my solutions to the year's coding puzzles. Most code in this repository is written in [Rust](https://rust-lang.org) 🦀; however, some of it may have been prototyped in an easier language, like Python.

The goal for this repository is to hold my solutions, not necessarily to hold all the solutions, so the puzzles I haven't figured out yet may not be present. Additionally, the whole purpose of Advent of Code is to strengthen coding skills, so my code will not be written with AI. AI might be assistive in the planning stage or when figuring out a useful utility crate, but all committed code will have been hand-typed by yours truly.

The project layout utilizes Rust's workspaces feature, so both git and cargo operate at the root of the repository. Each year (if I decide to continue each year) will have its own central folder in the root directory, with each year having several different puzzles in their own successive directories. Ex. `2026/day1p1` for puzzle 1 of day 1 of 2026.

## Building and Compiling 🛠️

Firstly, make sure you have the latest version of [Rust](https://rust-lang.org) and its build tool, cargo, installed.

Secondly, clone the repository and CD into it, e.g. `git clone https://github.com/Jstone751/advent-of-code && cd advent-of-code`.

Thirdly, compile and run the specific puzzle's executable, e.g. `cargo build --release` to build everything or `cargo run --release -p day1p1` to run a specific project and `./target/release/day1p1` to run the built executable directly. Input for the specific puzzle should be provided in a `input.txt` file in the project folder. The program will error if an input is not provided.

## Closing Notes 📝

This repository is licensed AGPL-3.0, so you are free to fork this repository and make changes to your heart's content. Big shout out to Advent of Code for making these fun puzzles possible! This project is for fun and is nowhere near production-ready quality, so don't expect ready documentation/comments/reasonable naming. Feel free to open an issue or PR if I didn't handle an edge-case properly or messed something up big, though I really don't have the time to properly maintain a public project like this for much time.
