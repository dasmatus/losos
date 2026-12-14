use std::process::ExitCode;

fn main() -> ExitCode {
    let args = losos::bfs::as_subcommand(std::env::args().collect());
    let mut io = losos::commands::Io::real();
    ExitCode::from(losos::commands::run(&args, &mut io))
}
