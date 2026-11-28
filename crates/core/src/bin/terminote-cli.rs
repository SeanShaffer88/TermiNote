fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let exe = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("Could not locate TermiNote: {error}");
            std::process::exit(1);
        }
    };
    std::process::exit(terminote_core::cli::run_cli_from_executable(&args, &exe));
}
