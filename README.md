# Advent of Code 2026

This repository contains my solutions for the Advent of Code 2026, hand-written (without LLM assistance!) in Rust. These problems are perfect for LLMs of course, but having done so little actual hand coding this year, I thought it was worth keeping in shape.

My criteria for solutions is:

- Maximally functional Rust, preferring pipelines over iterator chains to explicit loops,
- Assuming that the input is mostly good (i.e. we need not be resilient to malformed input),
- Using few third-party dependencies (the exception so far is `itertools`, invaluable for writing ).

Any of these criteria hold only when they make sense.

## Running

```
cargo run --bin dayX
```
