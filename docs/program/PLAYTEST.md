# Waiting for a human player

What tests cannot judge. One line each: how to launch it, what to try, what to
judge.

| Since | Launch | Try | Judge |
|---|---|---|---|
| #5 | `cargo run --release -- --level 1-2` | Stand still, run, chain coins and stomps, get hit | Is each layer of the music heard, and none too loud? |
| #5 | `cargo run --release -- --level 1-3` | Beat the boss | Do the freezes and slow motion help, or get in the way? |
| lab | `cargo run --release -- --lab momentum --character lola` | Cross it fast, then faster | Does each technique pay, and do they chain by feel? |
| #5 | `cargo run --release -- --level 2-2` | Play on a real GPU | Is it smooth, and are enemies easy to see in the dark? |
| lab | `cargo run --release -- --lab momentum --character nico` | Jump just before landing from a full jump, several times in a row | Is the moment to press jump for a bounce easy to feel? |
| phase 2 | `cargo run --release -- --both --level 1-2` | Play through, switching with Q and leaving one behind with E | Is the helper good company, or in the way? Is it clear at once whom you play after a switch? |
| phase 2 | `cargo run --release -- --both --lab duo` | Slam through the cracked floor, stand on the plate, E to wait there, Q, and go through the gate | Is it clear without being told what the plate does and who can press it? |
| phase 2 | `cargo run --release -- --both --level 1-2` | Slam beside Lola (jump, then Down), then Q, and steer her from up there | Is the launch fun to aim? Is a helper who flies up at every slam a nuisance? |
| phase 2 | `cargo run --release -- --two-players --level 1-2` | Play through with somebody, one keyboard | Do four hands fit on it? Does the camera leave both enough to see? Is being brought back from 16 tiles a help or a jolt? |
| phase 3 | `cargo run --release -- --lab fate`, as each hero | Take the upper way: look, slam beside a zone, shake with R | Are the odds read in time? Does anchoring or shaking feel like a decision? Is it clear why a shake is refused? |
| phase 3 | `cargo run --release -- --lab fate` | Meet Dice, bet or not, then take either way | Is it clear how to bet, and what it costs? Is Dice good company or a nag? |
| phase 4 | `cargo run --release -- --lab king` | Cross the jellies jumping a lot, then again keeping away | Can you see a long hop from a high one early enough? Do you notice that they change? |
| phase 4 | `cargo run --release -- --lab king` | Beat the king jumping as soon as he moves, then waiting for him | Is a feint fair the first time? Do you feel that he learns, or that he is random? |
| phase 5 | `cargo run --release -- --run` | Play a few runs, taking a fork each way | Is a fork a real choice? Does a run breathe, hard then easy? Is ten stages too long? |
| phase 5 | `cargo run --release -- --run --seed 42` | Cross The Islands, the second room, with bats in them | Is that fair so early in a run? |
| phase 6 | `cargo run --release -- --run` | Watch beetles and hedgehogs and the mark over each | Can you tell the five sorts apart? Do you play them differently? |
| phase 6 | **R** on the title screen, after losing three lives in runs | Reach the boss | Is the nemesis about you? Is there time to read what it says? Is it fun to beat? |
| phase 7 | `cargo run --release -- --fate --level 2-1`, then 2-2, 3-1, 3-2, 3-3 | Play them with and without `--fate` | Which are better with it? Those can be switched on in `world.toml` |
| phase 7 | `cargo run --release -- --lab fate`, with sound | Walk up to a zone, look at it, chain a spring and a wall jump | Is the tension heard, and does it let go? Is the chain musical, or too much? |
| phase 7 | **R**, after losing three lives in runs, with sound | Enter the boss room | Does the nemesis's motif stand out from the boss music? |
