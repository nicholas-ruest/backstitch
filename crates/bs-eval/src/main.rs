//! Prints the preregistered held-out result and exits non-zero if the threshold is missed.
fn main() {
    let dev = std::env::args().any(|a| a == "--selection");
    match bs_eval::run(if dev { 1..=200 } else { 20_001..=20_500 }) {
        Ok(r) => {
            println!("{r:?} passes={}", r.passes());
            std::process::exit(i32::from(!r.passes()));
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}
