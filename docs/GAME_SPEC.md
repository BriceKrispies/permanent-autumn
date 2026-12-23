# Permanent Autumn: game specification

This file fixes the rules and numbers of the game.

## Loop

A run is five regions, each: arrive, fight and explore toward a three-part objective, optionally detour for chests,
shrines, elites and secrets, visit the merchant, start the boss, take one of three boss items, travel on. Threat
rises with elapsed time and region, so lingering buys items at the price of harder enemies.

## Player baseline (60 Hz)

| Quantity | Value |
|---|---|
| Walk / sprint speed | 6.0 / 8.7 m/s |
| Ground / air acceleration | 70 / 22 m/s^2 |
| Jump height | 1.35 m; coyote 0.10 s; buffer 0.12 s; gravity 22 m/s^2 |
| Capsule | radius 0.35, height 1.8, eye 1.65, step 0.45, max slope 48 degrees |
| Health / base damage / armour | per character, near 100 / 12 / 0 |
| Armour | damage taken x 100 / (100 + armour x 6) |

Level is replaced by items: there is no experience bar. Per-region baseline damage and health grow by a fixed
amount so that skill and build carry a run.

## Damage

`final = base x coefficient x stat multipliers x crit x falloff - armour law`. Proc chance = rule chance x the
proc coefficient of the attack. Luck rerolls a beneficial roll once per point. Statuses: burn, poison, frost,
bleed, fear, root, charm, brittle.

## Stacking laws

`Linear a + b(n-1)`, `Hyperbolic 1 - 1/(1 + a n)`, `Exponential a^n`, `Count a + b(n-1)` floored. Every item names
its law and it is shown in the encyclopedia.

## Economy

Coins from kills and breakables. Chest prices scale with threat so roughly one common chest per 12-15 kills.
Targets per region: 3-4 common chests, 1-2 large chests, 1 shrine, 1 merchant, 1 secret, elites, boss reward: 8-14
items, which gives 40-70 a run.

## Difficulty

Harvest Fair, Autumn (standard), Early Frost, Hard Winter, Last Leaf. Each adds a mechanic, not only numbers:
elites from the first region; enemies retaliate on death; less healing and boss extra moves; one merchant only.
Endless unlocks on the first completed run and loops the regions with threat continuing to climb.
