#![allow(unused_crate_dependencies)]

fn main() {
    if let Err(error) = final_ninja::desktop::run() {
        eprintln!("Final Ninja: {error}");
        std::process::exit(1);
    }
}
