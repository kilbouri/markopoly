# Markopoly

A Rust command-line simulator for estimating Monopoly landing
frequencies and comparing property rent at different development levels.

## Run

```sh
cargo run --release -- --turns 100 --games 1000 --seed 42
```

By default, it simulates 100 turns per game across 100,000 independent games,
using two six-sided dice. Use `--turns`, `--games`, and `--sides` to adjust the
simulation; `--seed` makes a run reproducible. Run `--help` for details.

When run in a terminal, a progress bar is shown and property rows are colored
by their Monopoly set. Colors are disabled for redirected output and when
`NO_COLOR` is set.

## Simulation and output

Each game follows one player around the 40-space board, including doubles,
jail, and movement cards. Every game starts fresh. This is a landing-frequency
simulation, not a full game: it does not model purchases, ownership, cash,
player interactions, rent payments, or jail strategy.

The output includes:

- Landing counts and percentages for each space, plus combined landing chances
  for each color set.
- Mean and median rent per property at base rent, assuming properties are owned
  individually with no color-set bonus.
- Mean and median rent per property at hotel level, assuming every property is
  owned and fully developed for the whole game.
- Color-set costs, maximum hotel rent, simulated mean and median rent, and
  cost-to-rent comparisons.

Rent figures are hypothetical: they apply the listed rent to every landing.
Set costs assume the full set is purchased and developed; they do not account
for limited cash, building supply, or how long development takes. Cost-to-rent
comparisons are not profit or investment-return estimates. Medians help show
results that are less affected by unusually high-rent games. Large values are
abbreviated (K, M, B, T).

## Sources

Property prices, rents, and building costs use classic U.S. Monopoly values.
The [Monopoly properties list](https://www.monopolyland.com/monopoly-properties-list-with-prices/)
and [official rules booklet](https://www.hasbro.com/common/instruct/Monopoly.pdf)
are references for property economics and game rules. Classic Chance and
Community Chest card lists are documented on
[Wikipedia](https://en.wikipedia.org/wiki/Chance_(Monopoly)) and
[Wikipedia](https://en.wikipedia.org/wiki/Community_Chest_(Monopoly)).
