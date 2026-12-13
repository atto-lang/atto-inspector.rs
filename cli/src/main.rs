mod input;
use std::io;
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}
fn number<T: std::str::FromStr>(value: &str, line: usize) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("line {line}: invalid number {value}"))
}

use std::collections::BTreeSet;
fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut actors = Vec::new();
    let mut seen = BTreeSet::new();
    for (line, f) in rows(input) {
        let [id, queued, capacity] = f.as_slice() else {
            return Err(format!("line {line}: expected ACTOR QUEUED CAPACITY"));
        };
        let queued: u64 = number(queued, line)?;
        let capacity: u64 = number(capacity, line)?;
        if capacity == 0 || queued > capacity || !seen.insert(*id) {
            return Err(format!("line {line}: invalid or duplicate mailbox"));
        }
        actors.push((*id, queued, capacity));
    }
    actors.sort_unstable_by(|(a, aq, ac), (b, bq, bc)| {
        (u128::from(*bq) * u128::from(*ac))
            .cmp(&(u128::from(*aq) * u128::from(*bc)))
            .then_with(|| a.cmp(b))
    });
    Ok(actors
        .iter()
        .map(|(a, q, c)| format!("{a} {q}/{c}\n"))
        .collect())
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if !args.is_empty() {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run(include_str!("../../examples/input.txt"), &[]).unwrap(),
            "alpha 3/4\nbeta 6/10\ngamma 0/2\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("actor 2 1", &[]).is_err());
    }
}
