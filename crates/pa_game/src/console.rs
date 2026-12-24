//! The developer console's language: parsing a line into a command, and completing the word being typed.

/// What a line asks for. Names stay text until the command runs.
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Help,
    God(Option<bool>),
    Kill,
    KillAll,
    Give {
        item: String,
        count: u32,
    },
    Coins(u32),
    Spawn {
        enemy: String,
        count: u32,
        elite: bool,
    },
    Boss,
    Objective,
    Exit,
    Region {
        region: u32,
        layout: Option<u32>,
    },
    Stage(u32),
    Seed(u64),
    Tp([f32; 3]),
    /// `None` reports the current scale.
    TimeScale(Option<f32>),
    Step(u32),
    Director(bool),
    /// True while cooldowns are switched off.
    NoCooldowns(bool),
    Auto,
}

/// Every command with its usage, in the order help lists them.
pub const USAGE: [(&str, &str); 19] = [
    ("god", "god [on|off]"),
    ("kill", "kill"),
    ("killall", "killall"),
    ("give", "give <item> [n]"),
    ("coins", "coins <n>"),
    ("spawn", "spawn <enemy> [n] [elite]"),
    ("boss", "boss"),
    ("objective", "objective"),
    ("exit", "exit"),
    ("region", "region <1-5> [layout]"),
    ("stage", "stage <n>"),
    ("seed", "seed <n>"),
    ("tp", "tp <x> <y> <z>"),
    ("time", "time scale <x>"),
    ("step", "step [n]"),
    ("director", "director on|off"),
    ("cooldowns", "cooldowns on|off"),
    ("auto", "auto"),
    ("help", "help"),
];

fn flag(word: &str) -> Option<bool> {
    match word.to_lowercase().as_str() {
        "on" | "1" | "true" | "yes" => Some(true),
        "off" | "0" | "false" | "no" => Some(false),
        _ => None,
    }
}

fn usage(name: &str) -> String {
    let u = USAGE.iter().find(|u| u.0 == name).map_or(name, |u| u.1);
    format!("usage: {u}")
}

fn number<T: std::str::FromStr>(word: &str, name: &str) -> Result<T, String> {
    word.parse()
        .map_err(|_| format!("'{word}' is not a number; {}", usage(name)))
}

/// Lowercase with underscores, the way names are typed.
pub fn typed(name: &str) -> String {
    name.trim().to_lowercase().replace(' ', "_")
}

pub fn parse(line: &str) -> Result<Cmd, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let Some((first, args)) = words.split_first() else {
        return Err("empty line".into());
    };
    let name = first.to_lowercase();
    let name = name.as_str();
    let none = |c: Cmd| {
        if args.is_empty() {
            Ok(c)
        } else {
            Err(usage(name))
        }
    };
    match name {
        "help" | "?" => none(Cmd::Help),
        "kill" => none(Cmd::Kill),
        "killall" => none(Cmd::KillAll),
        "boss" => none(Cmd::Boss),
        "objective" => none(Cmd::Objective),
        "exit" => none(Cmd::Exit),
        "auto" => none(Cmd::Auto),
        "god" => match args {
            [] => Ok(Cmd::God(None)),
            [f] => flag(f)
                .map(|b| Cmd::God(Some(b)))
                .ok_or_else(|| usage(name)),
            _ => Err(usage(name)),
        },
        "give" => {
            let (words, count) = match args {
                [rest @ .., n] if !rest.is_empty() && n.parse::<u32>().is_ok() => {
                    (rest, number(n, name)?)
                }
                _ => (args, 1),
            };
            if words.is_empty() {
                return Err(usage(name));
            }
            Ok(Cmd::Give {
                item: typed(&words.join("_")),
                count,
            })
        }
        "coins" => match args {
            [n] => Ok(Cmd::Coins(number(n, name)?)),
            _ => Err(usage(name)),
        },
        "spawn" => {
            let mut rest: Vec<&str> = args.to_vec();
            let elite = rest.last().is_some_and(|w| w.eq_ignore_ascii_case("elite"));
            if elite {
                rest.pop();
            }
            let count = match rest.last().and_then(|w| w.parse::<u32>().ok()) {
                Some(n) if rest.len() > 1 => {
                    rest.pop();
                    n.clamp(1, 64)
                }
                _ => 1,
            };
            if rest.is_empty() {
                return Err(usage(name));
            }
            Ok(Cmd::Spawn {
                enemy: typed(&rest.join("_")),
                count,
                elite,
            })
        }
        "region" => match args {
            [r] => Ok(Cmd::Region {
                region: number(r, name)?,
                layout: None,
            }),
            [r, l] => Ok(Cmd::Region {
                region: number(r, name)?,
                layout: Some(number(l, name)?),
            }),
            _ => Err(usage(name)),
        },
        "stage" => match args {
            [n] => Ok(Cmd::Stage(number(n, name)?)),
            _ => Err(usage(name)),
        },
        "seed" => match args {
            [n] => Ok(Cmd::Seed(number(n, name)?)),
            _ => Err(usage(name)),
        },
        "tp" => match args {
            [x, y, z] => Ok(Cmd::Tp([
                number(x, name)?,
                number(y, name)?,
                number(z, name)?,
            ])),
            _ => Err(usage(name)),
        },
        "time" => match args {
            [] | ["scale"] => Ok(Cmd::TimeScale(None)),
            [x] | ["scale", x] => {
                let s: f32 = number(x, name)?;
                if (0.0..=16.0).contains(&s) {
                    Ok(Cmd::TimeScale(Some(s)))
                } else {
                    Err("time scale is 0 to 16; 0 freezes".into())
                }
            }
            _ => Err(usage(name)),
        },
        "step" => match args {
            [] => Ok(Cmd::Step(1)),
            [n] => Ok(Cmd::Step(number::<u32>(n, name)?.clamp(1, 600))),
            _ => Err(usage(name)),
        },
        "director" => match args {
            [f] => flag(f).map(Cmd::Director).ok_or_else(|| usage(name)),
            _ => Err(usage(name)),
        },
        "cooldowns" => match args {
            [f] => flag(f)
                .map(|on| Cmd::NoCooldowns(!on))
                .ok_or_else(|| usage(name)),
            _ => Err(usage(name)),
        },
        _ => Err(format!("no command '{name}'; try help")),
    }
}

/// Names the commands take, typed form.
fn items() -> Vec<String> {
    pa_sim::items::all().map(|d| typed(d.name)).collect()
}

fn enemies() -> Vec<String> {
    pa_sim::enemy::roster().map(|d| typed(d.name)).collect()
}

/// Words that could finish the last word of the line.
pub fn complete(line: &str) -> Vec<String> {
    let fresh = line.is_empty() || line.ends_with(char::is_whitespace);
    let words: Vec<&str> = line.split_whitespace().collect();
    let (done, part) = if fresh {
        (&words[..], "")
    } else {
        (&words[..words.len() - 1], words[words.len() - 1])
    };
    let part = part.to_lowercase();
    let options: Vec<String> = match done {
        [] => USAGE.iter().map(|u| u.0.to_string()).collect(),
        [c, ..] => match (c.to_lowercase().as_str(), done.len()) {
            ("give", 1) => items(),
            ("spawn", 1) => enemies(),
            ("spawn", _) => vec!["elite".into()],
            ("god" | "director" | "cooldowns", 1) => vec!["on".into(), "off".into()],
            ("region", 1) => (1..=5).map(|n| n.to_string()).collect(),
            ("time", 1) => vec!["scale".into()],
            _ => vec![],
        },
    };
    let mut found: Vec<String> = options
        .into_iter()
        .filter(|o| o.starts_with(&part))
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The line with the last word completed as far as is certain; a unique match gets a space after it.
pub fn accept(line: &str) -> String {
    let found = complete(line);
    let Some(first) = found.first() else {
        return line.to_string();
    };
    let mut common = first.clone();
    for f in &found[1..] {
        let n = common
            .chars()
            .zip(f.chars())
            .take_while(|(a, b)| a == b)
            .count();
        common = common.chars().take(n).collect();
    }
    let keep = line.rfind(char::is_whitespace).map_or(0, |i| i + 1);
    let mut out = format!("{}{common}", &line[..keep]);
    if found.len() == 1 {
        out.push(' ');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_commands() {
        assert_eq!(parse("god"), Ok(Cmd::God(None)));
        assert_eq!(parse("  GOD off "), Ok(Cmd::God(Some(false))));
        assert_eq!(parse("killall"), Ok(Cmd::KillAll));
        assert_eq!(parse("coins 250"), Ok(Cmd::Coins(250)));
        assert_eq!(parse("tp 1 2.5 -3"), Ok(Cmd::Tp([1.0, 2.5, -3.0])));
        assert_eq!(parse("director off"), Ok(Cmd::Director(false)));
        assert_eq!(parse("cooldowns off"), Ok(Cmd::NoCooldowns(true)));
        assert_eq!(
            parse("region 3 2"),
            Ok(Cmd::Region {
                region: 3,
                layout: Some(2)
            })
        );
        assert_eq!(parse("time scale 0.5"), Ok(Cmd::TimeScale(Some(0.5))));
        assert_eq!(parse("seed 99"), Ok(Cmd::Seed(99)));
    }

    #[test]
    fn parses_names_with_counts() {
        assert_eq!(
            parse("give copper bell 3"),
            Ok(Cmd::Give {
                item: "copper_bell".into(),
                count: 3
            })
        );
        assert_eq!(
            parse("give Copper_Bell"),
            Ok(Cmd::Give {
                item: "copper_bell".into(),
                count: 1
            })
        );
        assert_eq!(
            parse("spawn crow 5 elite"),
            Ok(Cmd::Spawn {
                enemy: "crow".into(),
                count: 5,
                elite: true
            })
        );
        assert_eq!(
            parse("spawn straw scarecrow"),
            Ok(Cmd::Spawn {
                enemy: "straw_scarecrow".into(),
                count: 1,
                elite: false
            })
        );
    }

    #[test]
    fn refuses_bad_lines() {
        assert!(parse("").is_err());
        assert!(parse("fly").unwrap_err().contains("no command"));
        assert!(parse("coins x").unwrap_err().contains("usage: coins"));
        assert!(parse("tp 1 2").is_err());
        assert!(parse("kill now").is_err());
        assert!(parse("time scale 99").is_err());
        assert!(parse("give").is_err());
    }

    #[test]
    fn completes_commands_and_arguments() {
        assert_eq!(complete("gi"), vec!["give"]);
        assert!(complete("").len() == USAGE.len());
        assert_eq!(complete("k"), vec!["kill", "killall"]);
        assert_eq!(complete("director "), vec!["off", "on"]);
        assert!(complete("spawn ").iter().all(|n| !n.contains(' ')));
        assert!(complete("spawn crow ").contains(&"elite".to_string()));
        assert!(complete("nonsense x").is_empty());
    }

    #[test]
    fn accepts_the_common_start() {
        assert_eq!(accept("gi"), "give ");
        assert_eq!(accept("k"), "kill");
        assert_eq!(accept("director o"), "director o");
        assert_eq!(accept("director of"), "director off ");
        assert_eq!(accept("zzz"), "zzz");
    }
}
