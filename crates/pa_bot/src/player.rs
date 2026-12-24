//! The artificial player: eyes, a delay, a mind and hands. The one place where they meet the simulation.

use std::collections::VecDeque;

use pa_sim::input::Stance;
use pa_sim::{Command, Input, Sim, SimEvent};
use pa_world::SiteKind;

use crate::errands;
use crate::eyes::{Body, Chart, Delay, Eyes};
use crate::hands::{HandState, Hands, Keys, Touch};
use crate::mind::Mind;

#[derive(Clone, Copy, Debug)]
pub struct Skill {
    pub name: &'static str,
    /// Ticks between something showing and the first sign of a reaction.
    pub reaction: u64,
    pub touch: Touch,
    /// Ticks it takes to read a choice, and to move to one more card.
    pub read: u32,
    pub card: u32,
}

impl Skill {
    pub const CAREFUL: Skill = Skill {
        name: "careful",
        reaction: 12,
        touch: Touch {
            speed: 700.0,
            error: 0.6,
            reach: 0.06,
            gain: 0.2,
        },
        read: 90,
        card: 12,
    };
    pub const AVERAGE: Skill = Skill {
        name: "average",
        reaction: 16,
        touch: Touch {
            speed: 520.0,
            error: 1.3,
            reach: 0.13,
            gain: 0.14,
        },
        read: 150,
        card: 18,
    };
}

/// What the player does in a moment. While a menu is open the world stands still, as it does in the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    Play(HandState),
    /// Reads or moves the cursor in an open menu.
    Wait,
    /// Confirms card `n` of the item choice.
    Choose(u8),
    /// Confirms card `n` of the tinker's wares.
    Buy(u8),
    /// Pays the tinker for new wares.
    Renew,
    /// Closes the tinker's screen.
    Close,
}

#[derive(Clone, Copy)]
enum Menu {
    Choice {
        left: u32,
        card: u8,
    },
    Shop {
        site: usize,
        left: u32,
        card: Option<u8>,
        from: u8,
        renewed: u32,
    },
}

pub struct Player {
    skill: Skill,
    eyes: Eyes,
    delay: Delay,
    mind: Option<Mind>,
    hands: Hands,
    seed: u64,
    level: Option<(u64, u32)>,
    menu: Option<Menu>,
    /// Events of this tick were already looked through.
    heard: Option<u64>,
    keys: Keys,
    sprint: bool,
    /// Moments spent in menus.
    pub paused: u64,
    /// One line for every half second of the last twenty.
    pub diary: VecDeque<String>,
    pub notes: Vec<Note>,
}

/// Something worth telling about a run, and how often it happened.
pub struct Note {
    what: String,
    first: String,
    count: u32,
    last: u64,
}

impl std::fmt::Display for Note {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.first)?;
        if self.count > 1 {
            write!(f, " ({} times, last at {} s)", self.count, self.last / 60)?;
        }
        Ok(())
    }
}

impl Player {
    pub fn new(seed: u64, skill: Skill) -> Player {
        Player {
            skill,
            eyes: Eyes::default(),
            delay: Delay::new(skill.reaction),
            mind: None,
            hands: Hands::new(seed, skill.touch),
            seed,
            level: None,
            menu: None,
            heard: None,
            keys: Keys::default(),
            sprint: false,
            paused: 0,
            diary: VecDeque::new(),
            notes: vec![],
        }
    }

    /// Asked once before every tick, and once per moment while a menu is open.
    pub fn turn(&mut self, sim: &Sim) -> Turn {
        let b = Body::of(sim);
        let s = &sim.state;
        let level = (s.level_seed, s.stage);
        if self.level != Some(level) {
            self.level = Some(level);
            self.delay.clear();
            self.hands.release();
            self.sprint = false;
            self.keys = Keys::default();
            self.mind
                .get_or_insert_with(|| Mind::new(self.seed, b.hero, self.skill.reaction))
                .enter(&Chart::of(sim), s.tick, s.stage);
        }
        if self.heard != Some(s.tick) {
            self.heard = Some(s.tick);
            if let Some(p) = self.eyes.look(sim) {
                self.delay.push(p);
            }
            for e in &sim.events {
                if let SimEvent::MerchantOpened { site } = e {
                    self.menu = Some(Menu::Shop {
                        site: *site as usize,
                        left: self.skill.read,
                        card: None,
                        from: 0,
                        renewed: 0,
                    });
                }
            }
        }
        if let Some(t) = self.menus(sim, &b) {
            self.paused += 1;
            self.hands.release();
            self.keys = Keys::default();
            return t;
        }
        let mind = self.mind.as_mut().expect("made on entering a level");
        while let Some(p) = self.delay.due(s.tick) {
            mind.notice(p, &b);
        }
        let intent = mind.act(&b);
        let note = std::mem::take(&mut mind.note);
        if s.tick.is_multiple_of(30) {
            self.diary
                .push_back(format!("{:>6.1}s {}", s.tick as f32 / 60.0, mind.say(&b)));
            if self.diary.len() > 40 {
                self.diary.pop_front();
            }
        }
        if !note.is_empty() {
            self.tell(sim, &note);
        }
        Turn::Play(self.hands.work(&intent, &self.stance(sim)))
    }

    /// Adds a note, or counts it when only the place it happened at differs.
    pub fn tell(&mut self, sim: &Sim, note: &str) {
        let s = &sim.state;
        let what = match (note.find('['), note.find(']')) {
            (Some(a), Some(z)) if a < z => format!("{}{}", &note[..a], &note[z + 1..]),
            _ => note.into(),
        };
        let what = format!("{}: {what}", s.region.name());
        if let Some(n) = self.notes.iter_mut().find(|n| n.what == what) {
            n.count += 1;
            n.last = s.tick;
        } else {
            self.notes.push(Note {
                what,
                first: format!("{:>5}s {}: {note}", s.tick / 60, s.region.name()),
                count: 1,
                last: s.tick,
            });
        }
    }

    fn stance(&self, sim: &Sim) -> Stance {
        Stance {
            yaw: sim.state.player.yaw,
            pitch: sim.state.player.pitch,
            sprint: self.sprint,
        }
    }

    fn menus(&mut self, sim: &Sim, b: &Body) -> Option<Turn> {
        let p = &sim.state.player;
        let held: Vec<_> = p.items.iter().map(|i| (i.id, i.count)).collect();
        let (hero, stage) = (b.hero, sim.state.stage);
        if let Some(c) = sim.pending_choice() {
            if !matches!(self.menu, Some(Menu::Choice { .. })) {
                let card = errands::pick(&c.options, hero, &held, stage, b.share()) as u8;
                self.menu = Some(Menu::Choice {
                    left: self.skill.read + self.skill.card * u32::from(card),
                    card,
                });
            }
        } else if matches!(self.menu, Some(Menu::Choice { .. })) {
            self.menu = None;
        }
        match self.menu.as_mut()? {
            Menu::Choice { left, card } => {
                if *left > 0 {
                    *left -= 1;
                    return Some(Turn::Wait);
                }
                let card = *card;
                self.menu = None;
                Some(Turn::Choose(card))
            }
            Menu::Shop {
                site,
                left,
                card,
                from,
                renewed,
            } => {
                if *left > 0 {
                    *left -= 1;
                    return Some(Turn::Wait);
                }
                if let Some(k) = card.take() {
                    *from = k;
                    *left = self.skill.read / 2;
                    return Some(Turn::Buy(k));
                }
                let stock = &sim.state.sites[*site].stock;
                let renew = sim.state.sites[*site].reroll_price;
                match errands::buy(stock, b.coins, hero, &held, stage, b.share()) {
                    Some(k) => {
                        *card = Some(k as u8);
                        *left = self.skill.card * (1 + u32::from(from.abs_diff(k as u8)));
                        Some(Turn::Wait)
                    }
                    None if *renewed < 8 && b.coins >= errands::renewing(stock, renew) => {
                        *renewed += 1;
                        *left = self.skill.read;
                        Some(Turn::Renew)
                    }
                    None => {
                        self.menu = None;
                        if let Some(m) = &mut self.mind {
                            m.errands.traded(stock, renew, b.coins);
                        }
                        Some(Turn::Close)
                    }
                }
            }
        }
    }

    /// The input the game would make of a turn: `None` while only a menu moves.
    pub fn input(&mut self, turn: Turn, sim: &Sim) -> Option<Input> {
        let command = match turn {
            Turn::Play(h) => {
                let mut stance = self.stance(sim);
                let i = h.input(self.keys, &mut stance);
                self.keys = h.keys;
                self.sprint = stance.sprint;
                return Some(i);
            }
            Turn::Wait | Turn::Close => return None,
            Turn::Choose(n) => Command::ChooseItem(n),
            Turn::Buy(n) => Command::Buy(n),
            Turn::Renew => Command::Reroll,
        };
        Some(Input {
            yaw: sim.state.player.yaw,
            pitch: sim.state.player.pitch,
            command: Some(command),
            ..Input::default()
        })
    }

    pub fn say(&self, sim: &Sim) -> String {
        let b = Body::of(sim);
        self.mind.as_ref().map_or_else(String::new, |m| m.say(&b))
    }
}

/// Sites that still have to be served, for a report on a run that did not end.
pub fn unfinished(sim: &Sim) -> Vec<String> {
    let s = &sim.state;
    sim.level()
        .sites
        .iter()
        .enumerate()
        .filter(|(n, t)| match t.kind {
            SiteKind::Objective => s.sites[*n].progress < 1.0,
            SiteKind::BossGate => s.boss.is_none() && !s.exit_open,
            SiteKind::Exit => s.exit_open,
            _ => false,
        })
        .map(|(n, t)| {
            let st = &s.sites[n];
            format!(
                "{:?} {n} \"{}\" at ({:.1} {:.1} {:.1}) progress {:.2} running {:?} task {:?}",
                t.kind,
                t.name,
                t.position.x,
                t.position.y,
                t.position.z,
                st.progress,
                st.running,
                sim.objective_task(n as u32)
            )
        })
        .collect()
}
