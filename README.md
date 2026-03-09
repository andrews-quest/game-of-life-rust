# Conway's Game of Life in Rust

<img width="787" height="648" alt="rust_game_of_life" src="https://github.com/user-attachments/assets/1f99116e-29d9-4bf8-a48c-8354e8c6f55c" />

[Video Demonstration](https://www.youtube.com/watch?v=uv5P7fi_XOw)

## Description

This is a basic implementation of [Conway's game of 
Life](https://en.wikipedia.org/wiki/Conway%27s_Game_of_Life) meant to teach me some Rust. 

I've had generall interest for the language for the longest time, 
mostly because of its unique set of features aimed at thwarting the set standard 
of how system-level languages are meant to be, as established by C.

This is a small weekend project to get the first taste of the language and try 
to grapple some of it's characteristic features.

[Macroquad](https://macroquad.rs/) is used for rendering.

## How to

Compile and run. 
LMB for resurecting dead cells, Space for pause toggle (the game runs on 
high-FPS, so each iteration takes fractions of a second, which makes pausing 
necessary, if one wants to build something specific).


## Learned

- Some generally characteristic Rust patterns: ownership and borrowing, explicit type casting, 
  attributes, traits. 
- How Rust ranges, tuples and multi-dimensional arrays work
- Basic macroquad functions
