//! `talib-cli`: command line of the talib tools.

mod args;
mod check;
mod request;

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use args::Command;
use args::Opt::{May, Need, Switch};

/// A subcommand's work, given its arguments.
type Handler = fn(&args::Args) -> Run;

/// The options of `get` and `post`: the files the API reads, and whether to say the router's time.
const API_OPTS: &[args::Opt] = &[
    May("--db", "<content.db>"),
    May("--index", "<index dir>"),
    May("--user-db", "<user.db>"),
    Switch("--timing"),
];

/// The subcommands, in the order of the usage.
const COMMANDS: &[(Command, Handler)] = &[
    (
        Command {
            words: "pack",
            opts: &[
                Need("--db", "<content.db>"),
                Need("--index", "<index dir>"),
                Need("--out", "<packed dir>"),
                May("--level", "N"),
            ],
            rest: "",
            note: "the shipped data: zstd, without the SQL indexes",
        },
        pack,
    ),
    (
        Command {
            words: "build",
            opts: &[
                Need("--packed", "<packed dir>"),
                Need("--out", "<data dir>"),
            ],
            rest: "",
            note: "what the app does at its first start",
        },
        build,
    ),
    (
        Command {
            words: "describe",
            opts: &[
                Need("--archive", "<talib-data-1.tar.zst>"),
                Need("--scratch", "<new dir>"),
            ],
            rest: "",
            note: "the manifest of the data's archive (crates/talib-core/data/archive-1.json), of a first start made here once",
        },
        describe,
    ),
    (
        Command {
            words: "room",
            opts: &[Need("--packed", "<packed dir>")],
            rest: "",
            note: "the bytes the first start needs on the disk: what it builds, and a margin",
        },
        room,
    ),
    (
        Command {
            words: "prepare",
            opts: &[Need("--index", "<index dir>")],
            rest: "",
            note: "writes dict.bin, the dictionary that opens without decoding, as the first start does",
        },
        prepare,
    ),
    (
        Command {
            words: "check",
            opts: &[
                Need("--db", "<content.db>"),
                May("--against", "<content.db>"),
            ],
            rest: "",
            note: "the file is whole, its markup index as rebuilt; --against: every table equal to the other file's",
        },
        check,
    ),
    (
        Command {
            words: "get",
            opts: API_OPTS,
            rest: "<route>",
            note: "one request through the /v1 API in process, no port: the JSON answer on stdout; another status \
                   than 2xx its {error, message} on stderr and exit status 1. No --db: the user's data alone; no \
                   --user-db: an empty one in memory. --timing: the router's time first on stderr, `ms <n>`",
        },
        get,
    ),
    (
        Command {
            words: "post",
            opts: API_OPTS,
            rest: "<route> [<json body, {} if none, or @<file> to read it from the file>]",
            note: "as get, a POST of the JSON body",
        },
        post,
    ),
];

/// The usage, made of the commands' declarations.
fn usage() -> String {
    let mut u = String::from("usage:");
    for (c, _) in COMMANDS {
        u.push_str("\n  talib-cli ");
        u.push_str(&c.usage());
    }
    u
}

/// The command the arguments start with, and the arguments after its words.
///
/// # Errors
/// A message for an unknown command, or a command word without the word that must follow it (`user`).
fn find(args: &[String]) -> Result<(&'static (Command, Handler), &[String]), String> {
    for entry in COMMANDS {
        let words: Vec<&str> = entry.0.words.split(' ').collect();
        if args.len() >= words.len() && args.iter().zip(&words).all(|(a, w)| a == w) {
            return Ok((entry, &args[words.len()..]));
        }
    }
    let first = args.first().map_or("", String::as_str);
    let subs: Vec<&str> = COMMANDS
        .iter()
        .filter_map(|(c, _)| c.words.strip_prefix(first)?.strip_prefix(' '))
        .collect();
    Err(match (subs.split_last(), args.get(1)) {
        (None, _) => format!("unknown command {first}"),
        (Some(_), Some(x)) => format!("unknown {first} command {x}"),
        (Some((last, [])), None) => format!("{first} needs {last}"),
        (Some((last, init)), None) => format!("{first} needs {} or {last}", init.join(", ")),
    })
}

/// A subcommand's end: its exit status, or a usage error (exit status 2, with the usage).
type Run = Result<ExitCode, String>;

/// Prints a line on stdout; a closed stdout (`talib-cli … | head`) ends the output quietly instead of panicking.
macro_rules! out {
    ($($t:tt)*) => {{
        let _ = writeln!(std::io::stdout().lock(), $($t)*);
    }};
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if matches!(
        args.first().map(String::as_str),
        None | Some("-h" | "--help" | "help")
    ) {
        out!("talib {}\n{}", talib_core::version(), usage());
        return ExitCode::SUCCESS;
    }
    let run = find(&args).and_then(|((command, handler), rest)| handler(&command.parse(rest)?));
    run.unwrap_or_else(|e| {
        eprintln!("{e}\n{}", usage());
        ExitCode::from(2)
    })
}

/// A failure on stderr, exit status 1.
fn failed(what: &str, e: impl std::fmt::Display) -> ExitCode {
    eprintln!("{what} failed: {e}");
    ExitCode::FAILURE
}

fn get(a: &args::Args) -> Run {
    let (route, rest) = a.rest.split_first().ok_or("the route is missing")?;
    if let Some(x) = rest.first() {
        return Err(format!("unexpected argument {x}"));
    }
    api(a, http::Method::GET, route, None)
}

fn post(a: &args::Args) -> Run {
    let (route, rest) = a.rest.split_first().ok_or("the route is missing")?;
    let (body, extra) = rest
        .split_first()
        .map_or(("{}", None), |(b, x)| (b.as_str(), x.first()));
    if let Some(x) = extra {
        return Err(format!("unexpected argument {x}"));
    }
    // `@<file>`, as curl: a body too long for one argument (a backup); a JSON body never starts with @
    let body = match body.strip_prefix('@') {
        Some(file) => match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) => return Ok(failed(&format!("reading {file}"), e)),
        },
        None => body.to_owned(),
    };
    api(a, http::Method::POST, route, Some(&body))
}

/// One request through the API: the answer's body on stdout when it is a success, else on stderr with exit status 1.
fn api(a: &args::Args, method: http::Method, route: &str, body: Option<&str>) -> Run {
    let req = request::request(method, route, body)?;
    let config = request::config(
        a.get("--db").map(Path::new),
        a.get("--index").map(Path::new),
        a.get("--user-db").map(Path::new),
    );
    let (res, ms) = match request::send(config, req) {
        Ok(sent) => sent,
        Err(e) => return Ok(failed("the request", e)),
    };
    if a.has("--timing") {
        eprintln!("ms {ms:.3}");
    }
    let body = String::from_utf8_lossy(res.body());
    Ok(if res.status().is_success() {
        out!("{body}");
        ExitCode::SUCCESS
    } else {
        eprintln!("{body}");
        ExitCode::FAILURE
    })
}

fn pack(a: &args::Args) -> Run {
    let (db, index, out) = (a.need("--db")?, a.need("--index")?, a.need("--out")?);
    let level: i32 = a.number("--level", 19)?;
    let workers =
        std::thread::available_parallelism().map_or(1, |n| u32::try_from(n.get()).unwrap_or(1));
    Ok(
        match talib_core::data::pack(
            Path::new(db),
            Path::new(index),
            Path::new(out),
            level,
            workers,
        ) {
            Ok(m) => {
                out!(
                    "packed {out}: content.db without {} indexes, {} tables, {} index files; built once, the sums of {} built files recorded",
                    m.content.indexes.len(),
                    m.content.tables.len(),
                    m.index.len(),
                    m.built.as_ref().map_or(0, Vec::len)
                );
                ExitCode::SUCCESS
            }
            Err(e) => failed("pack", e),
        },
    )
}

fn prepare(a: &args::Args) -> Run {
    let index = a.need("--index")?;
    Ok(
        match talib_core::search::tantivy_index::TantivyIndex::prepare(Path::new(index)) {
            Ok(()) => {
                out!("prepared {index}");
                ExitCode::SUCCESS
            }
            Err(e) => failed("prepare", e),
        },
    )
}

fn build(a: &args::Args) -> Run {
    let (packed, out) = (a.need("--packed")?, a.need("--out")?);
    let mut last = None;
    let result = talib_core::data::build(Path::new(packed), Path::new(out), |p| {
        if last != Some(p.step) {
            eprintln!("{:?}", p.step);
            last = Some(p.step);
        }
    });
    Ok(match result {
        Ok(()) => {
            out!("built {out}");
            ExitCode::SUCCESS
        }
        Err(e) => failed("build", e),
    })
}

fn describe(a: &args::Args) -> Run {
    let (archive, scratch) = (a.need("--archive")?, a.need("--scratch")?);
    let described = talib_core::data::describe(Path::new(archive), Path::new(scratch))
        .and_then(|m| Ok(serde_json::to_string_pretty(&m)?));
    Ok(match described {
        Ok(text) => {
            out!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => failed("describe", e),
    })
}

fn room(a: &args::Args) -> Run {
    let packed = Path::new(a.need("--packed")?);
    Ok(match talib_core::data::read_manifest(packed) {
        Ok(m) => match talib_core::data::room(&m) {
            Some(bytes) => {
                out!("{bytes}");
                ExitCode::SUCCESS
            }
            None => failed(
                "room",
                "the manifest records no built files: pack the data again",
            ),
        },
        Err(e) => failed("room", e),
    })
}

fn check(a: &args::Args) -> Run {
    let db = Path::new(a.need("--db")?);
    let report = match check::check(db, a.get("--against").map(Path::new)) {
        Ok(r) => r,
        Err(e) => return Ok(failed("check", e)),
    };
    for problem in &report.markup_index_problems {
        eprintln!("{problem}");
    }
    let mut line = format!(
        "integrity {}; {} foreign key violations; {} markup index problems",
        report.integrity_check,
        report.foreign_key_violations,
        report.markup_index_problems.len()
    );
    if let Some((total, different)) = &report.compared {
        for table in different {
            eprintln!("{table} differs");
        }
        let equal = total.saturating_sub(different.len());
        line.push_str(&format!("; {equal}/{total} tables equal"));
    }
    out!("{line}");
    Ok(if report.ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(args: &[&str]) -> Result<(&'static str, Vec<String>), String> {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        find(&args).map(|((c, _), rest)| (c.words, rest.to_vec()))
    }

    #[test]
    fn a_command_is_found_by_its_words_and_an_unknown_one_is_named() {
        assert_eq!(
            found(&["get", "/v1/status"]),
            Ok(("get", vec!["/v1/status".into()]))
        );
        assert_eq!(found(&["post", "x"]), Ok(("post", vec!["x".into()])));
        assert_eq!(found(&["serve"]), Err("unknown command serve".into()));
        assert_eq!(found(&["user"]), Err("unknown command user".into()));
    }

    #[test]
    fn the_usage_has_a_line_for_every_command_and_no_two_commands_share_their_words() {
        let u = usage();
        for (c, _) in COMMANDS {
            assert!(u.contains(&format!("\n  talib-cli {}", c.usage())));
            assert_eq!(
                COMMANDS.iter().filter(|(d, _)| d.words == c.words).count(),
                1
            );
        }
    }
}
