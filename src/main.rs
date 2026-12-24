use clap::Parser;
use jubit::cli::{run, Cli};

fn main() {
    let cli = Cli::parse();
    if let Err(err) = run(cli) {
        eprintln!("jubit: {err}");
        std::process::exit(1);
    }
}
