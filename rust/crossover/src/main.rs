fn main() {
    if let Err(error) = final_ninja_vs_toxic2::desktop::run() {
        eprintln!("Final Ninja vs Toxic 2: {error}");
        std::process::exit(1);
    }
}
