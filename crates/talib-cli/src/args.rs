//! The subcommands, each declared once for the dispatch, the parser and the usage; and their arguments: `--name
//! value` options, `--flag` switches, and the positional arguments (everything else; `--` ends the options). An
//! option the subcommand does not take is an error, so a typo is not ignored.

/// An option of a subcommand, as the parser reads it and the usage shows it.
#[derive(Debug, Clone, Copy)]
pub enum Opt {
    /// `--name value` that must be given: the name, and the value as the usage shows it.
    Need(&'static str, &'static str),
    /// `--name value` that may be given.
    May(&'static str, &'static str),
    /// `--name`, a switch.
    Switch(&'static str),
}

impl Opt {
    const fn name(self) -> &'static str {
        match self {
            Self::Need(n, _) | Self::May(n, _) | Self::Switch(n) => n,
        }
    }

    fn usage(self) -> String {
        match self {
            Self::Need(n, v) => format!("{n} {v}"),
            Self::May(n, v) => format!("[{n} {v}]"),
            Self::Switch(n) => format!("[{n}]"),
        }
    }
}

/// A subcommand, declared once for the dispatch, the parser and the usage.
#[derive(Debug)]
pub struct Command {
    /// Its words, as typed: `pack`, `get` (a command may take more than one).
    pub words: &'static str,
    /// Its options, in the order the usage shows them.
    pub opts: &'static [Opt],
    /// Its positional arguments as the usage shows them; empty when it takes none, and then one is an error.
    pub rest: &'static str,
    /// What it does, after the usage line; may be empty.
    pub note: &'static str,
}

impl Command {
    /// Parses the arguments that follow the command's words.
    ///
    /// # Errors
    /// As [`parse`], and a message for a positional argument the command does not take.
    pub fn parse(&self, args: &[String]) -> Result<Args, String> {
        let a = parse(args, self.opts)?;
        match a.rest.first() {
            Some(x) if self.rest.is_empty() => Err(format!("unexpected argument {x}")),
            _ => Ok(a),
        }
    }

    /// Its line of the usage, without `talib-cli`.
    #[must_use]
    pub fn usage(&self) -> String {
        let mut line = self.words.to_owned();
        for o in self.opts {
            line.push(' ');
            line.push_str(&o.usage());
        }
        if !self.rest.is_empty() {
            line.push(' ');
            line.push_str(self.rest);
        }
        if !self.note.is_empty() {
            line.push_str("   (");
            line.push_str(self.note);
            line.push(')');
        }
        line
    }
}

/// A subcommand's arguments, parsed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Args {
    values: Vec<(&'static str, String)>,
    flags: Vec<&'static str>,
    /// The positional arguments, in order.
    pub rest: Vec<String>,
}

/// Parses `args` for a subcommand that takes the options `opts`.
///
/// # Errors
/// A message for an unknown option, an option without its value, an option given twice, or a missing
/// [`Opt::Need`].
pub fn parse(args: &[String], opts: &[Opt]) -> Result<Args, String> {
    let mut out = Args::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--" {
            out.rest.extend(it.by_ref().cloned());
            break;
        }
        match opts.iter().copied().find(|o| o.name() == a) {
            Some(Opt::Need(name, _) | Opt::May(name, _)) => {
                let v = it.next().ok_or_else(|| format!("{name} needs a value"))?;
                if out.get(name).is_some() {
                    return Err(format!("{name} is given twice"));
                }
                out.values.push((name, v.clone()));
            }
            Some(Opt::Switch(name)) => out.flags.push(name),
            None if a.starts_with("--") => return Err(format!("unknown option {a}")),
            None => out.rest.push(a.clone()),
        }
    }
    for o in opts {
        if let Opt::Need(name, _) = o {
            out.need(name)?;
        }
    }
    Ok(out)
}

impl Args {
    /// The value of an option, if given.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }

    /// The value of an option that must be given.
    ///
    /// # Errors
    /// A message naming the missing option.
    pub fn need(&self, name: &str) -> Result<&str, String> {
        self.get(name).ok_or_else(|| format!("{name} is missing"))
    }

    /// The number an option gives, or `default`.
    ///
    /// # Errors
    /// A message when the value is not such a number.
    pub fn number<T: std::str::FromStr>(&self, name: &str, default: T) -> Result<T, String> {
        self.get(name).map_or(Ok(default), |v| {
            v.parse()
                .map_err(|_| format!("{name} is not a number: {v}"))
        })
    }

    /// Whether a switch is given.
    #[must_use]
    pub fn has(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(args: &[&str]) -> Vec<String> {
        args.iter().map(|a| (*a).to_owned()).collect()
    }

    const SEARCH: &[Opt] = &[
        Opt::May("--mode", "M"),
        Opt::May("--limit", "N"),
        Opt::Switch("--misspell"),
        Opt::Switch("--timing"),
    ];

    #[test]
    fn options_switches_and_the_rest_are_told_apart_in_any_order() {
        let a = parse(
            &v(&["الصلاة", "--limit", "2", "--misspell", "--mode", "exact"]),
            SEARCH,
        )
        .unwrap();
        assert_eq!(a.rest, ["الصلاة"]);
        assert_eq!(a.get("--mode"), Some("exact"));
        assert_eq!(a.number("--limit", 20), Ok(2));
        assert_eq!(a.number("--level", 19), Ok(19));
        assert!(a.has("--misspell") && !a.has("--timing"));
        assert_eq!(a.need("--index"), Err("--index is missing".into()));
    }

    #[test]
    fn an_unknown_option_a_missing_value_a_repeat_or_a_missing_need_is_an_error() {
        let mode = &[Opt::May("--mode", "M")];
        assert_eq!(
            parse(&v(&["--modee", "x"]), mode),
            Err("unknown option --modee".into())
        );
        assert_eq!(
            parse(&v(&["--mode"]), mode),
            Err("--mode needs a value".into())
        );
        assert_eq!(
            parse(&v(&["--mode", "a", "--mode", "b"]), mode),
            Err("--mode is given twice".into())
        );
        assert_eq!(
            parse(&v(&["x"]), &[Opt::Need("--db", "<db>")]),
            Err("--db is missing".into())
        );
        let a = parse(&v(&["--limit", "x"]), &[Opt::May("--limit", "N")]).unwrap();
        assert_eq!(
            a.number::<usize>("--limit", 1),
            Err("--limit is not a number: x".into())
        );
    }

    #[test]
    fn a_double_dash_ends_the_options() {
        let a = parse(
            &v(&["--db", "c.db", "--", "--mode"]),
            &[Opt::May("--db", "<db>")],
        )
        .unwrap();
        assert_eq!(a.rest, ["--mode"]);
    }

    #[test]
    fn a_command_shows_its_options_in_order_and_refuses_a_positional_argument_it_does_not_take() {
        let c = Command {
            words: "search",
            opts: &[
                Opt::Need("--db", "<content.db>"),
                Opt::May("--limit", "N"),
                Opt::Switch("--timing"),
            ],
            rest: "<text>",
            note: "",
        };
        assert_eq!(
            c.usage(),
            "search --db <content.db> [--limit N] [--timing] <text>"
        );
        let p = Command {
            words: "prepare",
            opts: &[],
            rest: "",
            note: "writes dict.bin",
        };
        assert_eq!(p.usage(), "prepare   (writes dict.bin)");
        assert_eq!(p.parse(&v(&["x"])), Err("unexpected argument x".into()));
        assert_eq!(c.parse(&v(&["--db", "c", "x"])).unwrap().rest, ["x"]);
    }
}
