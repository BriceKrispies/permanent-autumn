# Permanent Autumn: game specification

This file fixes the rules and numbers of the game.

## Loop

A run is five regions, each: arrive, fight and explore toward a three-part objective, optionally detour for chests,
shrines, elites and secrets, visit the merchant, start the boss, take its trophy and one of three boss items, travel on. Threat
rises with elapsed time and region, so lingering buys items at the price of harder enemies.

## Player baseline (60 Hz)

| Quantity | Value |
|---|---|
| Walk / sprint speed | 7.1 / 10.5 m/s |
| Ground / air acceleration | 100 / 34 m/s^2 |
| Jump height | 1.35 m; coyote 0.10 s; buffer 0.12 s; gravity 26 m/s^2 |
| Skill input buffer | 0.15 s for primary, secondary and abilities |
| Capsule | radius 0.35, height 1.8, eye 1.65, step 0.45, max slope 48 degrees |
| Health / base damage / armour | per character, near 100 / 12 / 0 |
| Armour | damage taken x 100 / (100 + armour x 6) |

Level is replaced by items: there is no experience bar. Per-region baseline damage and health grow by a fixed
amount so that skill and build carry a run.

## Pace

The game is tuned fast: basic attacks recover about 18 % sooner than the first tuning and ability cooldowns are 20 %
shorter, with damage per hit unchanged; windups, hit pause and enemy telegraphs are as before. Enemies close in 12 %
faster, wait about a fifth less between attacks (bosses a little less still), and the director starts with 30 credits
so the first group arrives within seconds, then peaks for 11 s, rests for 5 s and sends larger groups (at most 36
alive). Hold objectives take 1.5 s, Defend objectives 16 s with a wave every 3.6 s. Bosses have 10 % less health.
The pickup radius is 6 m and pickups fly in faster. Coins per kill are unchanged.

## Abilities

Every skill is told by one plain sentence of at most 14 words, true without an "if" or a "while", and shows something
in the world even with nobody around. The sentence and its figures stand in the skill's definition
(`pa_sim::character`) and are what every screen shows. No skill, item, chain tier, feat or status shares a name.

| Finisher | Lasts | What it does |
|---|---|---|
| Harvest Moon | 9 s | Every 0.75 s six seeds fall within 10 m of the Witch, up to three onto enemies, plant themselves and burst on the next beat with every seed already planted there |
| Final Harvest | 8 s | Eight crescents at once, then one with every swing |
| Wild Hunt | 8 s | Three hounds |
| Terror of the Fields | 10 s | Enemies within 9 m take damage twice a second and flee |

Germinate sends out a wave whether or not a seed is planted. Thorn Ring keeps every enemy but a boss from walking in.
A finisher changes the light for exactly as long as it lasts. The first three uses of an ability in a profile name and
explain it by the ability bar; holding the "Explain abilities" key shows all six skills as cards, and so does the start
of a character's first run.

## Chains

Kills, hits and feats feed one chain (`pa_sim::streak`). A kill adds 1 (elite or boss 3), a boss weak-point break 5, and
a direct hit 0.12 at most every 10 ticks once a chain runs. A kill by a different means than the last three (primary,
secondary, each ability, item effect, ally, other) is worth 1.5 times as much. Feats add a bonus and a call-out:
Threefold (3 kills in 0.6 s, +3), On the wing (airborne kill, +1.5), Through the heart (weak-point kill, +2), Slipped
through (dash through an enemy attack, +2), Last breath (kill below 30 % health, +3), Unbalanced (stagger, +1) and Far
shot (hit from over 28 m, +2). Every gain refreshes a 4 s window; when it runs out the chain ends.

Tiers begin at value 3 Spark, 8 Kindling, 16 Blaze, 30 Wildfire, 55 Firestorm. While a chain runs its tier adds
2, 4, 7, 10, 12 % move and attack speed and 0.5, 1, 1.5, 2, 3 m of pickup radius. A chain of at least Spark pays
24 x (value / 30)^1.15 coins (capped at 60) times the price scale, as a burst of coin pickups; Wildfire and Firestorm
also heal 5 % and 8 % of maximum health. Death ends a chain without payout. The best chain of a run is kept in
the run summary and history, and 30 and 55 earn achievements. The counter, call-outs, leaf and ember effects, wider
field of view and tier flash are presentation only; reduced motion removes the camera and screen motion and keeps the
counter, and the flash follows the bright flashes setting.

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

## Boss fights

After the third objective the bell of the region calls its boss. Each fight is a script (`pa_sim::boss`): an entrance,
phases, and an end. In each phase the boss draws combos from a weighted plan ("A then B, rest, open").

| Rule | Value |
|---|---|
| Entrance | 5-6 s; the boss cannot be harmed, the player keeps control |
| Phase change | at a share of health it cannot be hurt past; announced, 2.0-2.4 s without harm |
| Opening | after certain moves the weak point lies bare; damage x 1.5 |
| Stagger | damage fills a meter; full, the boss is down for 4.5 s with its weak point bare |
| Dark and cold | 5 s outside a refuge until exposure is full, then 5 % of maximum health every 0.75 s; gone after 1.2 s inside |
| End | it comes apart for 4-5 s, its hazards vanish and nothing can harm the player |

| Boss | Entrance | Phases and what the arena does |
|---|---|---|
| Harvest Warden, Cider Hill | climbs out of the harvest wagon | scythed rows; bales rolling in lanes; burning rows and bales |
| Festival King, Bellweather | descends as the lanterns light one by one | dance tiles on the beat; lines of rockets; both |
| Hollow Stag, Amberwood | walks out of the fog | drifting mist; darkness, its eyes and three pools of light; two smaller pools and mist |
| Keeper of Seasons, High Abbey | the rings begin to turn | one, two, then three quarters ruled by their season, moving on in turn |
| Winter Crown, Last Orchard | half the arena freezes | the frozen half changes; frost closes in; two burning braziers; one brazier, icicles and a storm |

Every hazard is announced on the ground before it acts, and every attack can be avoided by moving, jumping or dodging.

Reward: a shower of coins, full health, the boss's trophy and one of three boss items. An unhurt fight, or one within
90 / 100 / 110 / 110 / 160 s, gives a second choice. Trophies come from nowhere else:

| Trophy | Effect |
|---|---|
| Reaping Hook | every fifth primary attack sweeps a wide crescent |
| King's Baton | kills set off fireworks whose kills set off more |
| Hollow Crown | a dodge turns the player into fog for a second, every 5 s |
| The Fifth Season | abilities turn the year: healing and a seed, a burst, shorter cooldowns, frost |
| Winter's Heart | once per region a deadly blow leaves the player standing and freezes everything near |

## Difficulty

Harvest Fair, Autumn (standard), Early Frost, Hard Winter, Last Leaf. Each adds a mechanic, not only numbers:
elites from the first region; enemies retaliate on death; less healing and boss extra moves; one merchant only.
Endless unlocks on the first completed run and loops the regions with threat continuing to climb.
