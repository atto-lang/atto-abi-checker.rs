mod actor;
mod input;
use std::{collections::BTreeMap, env, process::ExitCode};

type Abi<'a> = BTreeMap<&'a str, [&'a str; 3]>;

fn parse(input: &str) -> Result<Abi<'_>, String> {
    let mut symbols = BTreeMap::new();
    for (line, record) in input.lines().enumerate() {
        if record.trim().is_empty() || record.trim_start().starts_with('#') {
            continue;
        }
        let fields: Vec<_> = record.split_ascii_whitespace().collect();
        let [symbol, convention, params, result] = fields.as_slice() else {
            return Err(format!(
                "line {}: expected SYMBOL CONVENTION PARAMS RESULT",
                line + 1
            ));
        };
        if symbols
            .insert(*symbol, [*convention, *params, *result])
            .is_some()
        {
            return Err(format!("line {}: duplicate symbol {symbol}", line + 1));
        }
    }
    Ok(symbols)
}

fn incompatible(old: Abi<'_>, new: Abi<'_>) -> Vec<String> {
    old.into_iter()
        .filter_map(|(name, before)| match new.get(name) {
            None => Some(format!("removed {name}")),
            Some(after) if before != *after => Some(format!(
                "changed {name}: {} -> {}",
                before.join(" "),
                after.join(" ")
            )),
            _ => None,
        })
        .collect()
}

fn run() -> Result<bool, String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if let [mode, old, new] = args.as_slice() {
        if mode == "actor" {
            return actor::run(old, new);
        }
    }
    let [old, new] = args.as_slice() else {
        return Err("usage: atto-abi-checker [actor] BASELINE CANDIDATE".into());
    };
    let read = |path: &std::ffi::OsString| {
        input::text(
            input::open_file(path).map_err(|e| e.to_string())?,
            1024 * 1024,
        )
        .map_err(|e| format!("{}: {e}", path.to_string_lossy()))
    };
    let before = read(old)?;
    let after = read(new)?;
    let findings = incompatible(
        parse(&before).map_err(|e| format!("baseline: {e}"))?,
        parse(&after).map_err(|e| format!("candidate: {e}"))?,
    );
    for finding in &findings {
        println!("{finding}");
    }
    if findings.is_empty() {
        println!("ABI compatible");
    }
    Ok(findings.is_empty())
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_removal_and_calling_convention_but_allows_new_symbol() {
        let old = parse("a c i64 i32\nb c - void").unwrap();
        let new = parse("a system i64 i32\nc c - i64").unwrap();
        assert_eq!(
            incompatible(old, new),
            ["changed a: c i64 i32 -> system i64 i32", "removed b"]
        );
    }

    #[test]
    fn rejects_duplicate_declarations() {
        assert!(parse("a c - void\na c - void").is_err());
    }
}
