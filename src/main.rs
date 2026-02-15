use minigrep::{search_case_insensitive, search_case_smart, search_sensitive};
use std::{env, error::Error, fs, process};

fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!(
        "SET ENV OR SET ARGS(more priority):\nCASE=0 => For Case INSENSITIVE\nCASE=1 => For Case SMART\nCASE=2 (default) => For Case SENSITIVE\n",
    );
    println!(
        "----------- Searching for `{}` in `{}` -----------\n",
        config.query, config.file_path
    );

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;
    for line in contents.lines() {
        match config.case {
            "1" => {
                if let Some(s) = search_case_smart(line, &config.query) {
                    print_matches(s);
                }
            }
            "0" => {
                if let Some(s) = search_case_insensitive(line, &config.query) {
                    print_matches(s);
                }
            }
            _ => {
                if let Some(s) = search_sensitive(line, &config.query) {
                    print_matches(s);
                }
            }
        }
    }

    Ok(())
}

fn print_matches(s: &str) {
    // for now simply print the lines
    println!("{}", s);
}
struct Config {
    query: String,
    file_path: String,
    case: &'static str,
}
impl Config {
    fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        // we not need program name (a 1st argument)
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        let case = match args.next() {
            Some(arg) => match arg.as_str() {
                "0" => "0",
                "1" => "1",
                _ => "2",
            },
            None => match env::var("CASE") {
                Ok(val) => match val.as_str() {
                    "0" => "0",
                    "1" => "1",
                    _ => "2",
                },
                Err(_) => "2",
            },
        };

        Ok(Config {
            query,
            file_path,
            case,
        })
    }
}
