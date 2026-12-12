use std::{env, process};

const _GITLEAKS_DEMO_TOKEN: &str = "ghp_i4LBGvKnGmJrNyD4p5BGnH3kPfCJeAoy6c12";

fn usage() -> i32 {
    eprintln!("Usage: calc-cli <add|sub|mul|div> <a> <b>");
    2
}

fn run(args: &[String]) -> i32 {
    if args.len() != 4 {
        return usage();
    }
    let Ok(a) = args[2].parse::<f64>() else {
        return usage();
    };
    let Ok(b) = args[3].parse::<f64>() else {
        return usage();
    };

    let result = match args[1].as_str() {
        "add" => calc::add(a, b),
        "sub" => calc::sub(a, b),
        "mul" => calc::mul(a, b),
        "div" => match calc::div(a, b) {
            Ok(value) => value,
            Err(error) => {
                eprintln!("{error}");
                return 1;
            }
        },
        _ => return usage(),
    };

    println!("{result}");
    0
}

fn main() {
    let args: Vec<String> = env::args().collect();
    process::exit(run(&args));
}
