# What the autopilot's search costs

The bot plans by copying the real `World` and stepping the copies, so every field added to
`World` is paid for thousands of times a run. This page follows that cost.

## Method

One release build for each row. The bot plays the 12 campaign levels with each hero alone, 24 runs.
Every 60 ticks the world is copied 20 times and each copy steps 12 times, the length of one step of the
plan. Same machine (4 cores), one after the other, two or three runs each.

## Results

| State | Copy of `World` | 12 steps | Planning, all 24 runs | Ticks played |
|---|---|---|---|---|
| Before phase 2 (`25cb72a`) | 96–106 ns | 3.9–4.4 µs | 3.8–4.6 s | 68,516 |
| After phase 2 | 115–117 ns | 4.2 µs | 4.4–4.5 s | 71,116 |
| After phase 7 | 105–119 ns | 4.0–4.7 µs | 4.5–4.7 s | 71,116 |

- A copy costs about 15 % more: it holds a second hero, if there is one, and the gates.
- A step is within the noise between runs, and it is 97 % of a copied branch.
- The bot plays 4 % more ticks: Nico steers less well in the air than he did, so his routes are
  longer.
- The whole test suite takes 9 to 11 s, for a limit of 5 minutes.

## What keeps it cheap

`Level` is shared behind an `Arc` and copied only when a tile changes. Keep to that for anything
a level declares and a run does not change.
