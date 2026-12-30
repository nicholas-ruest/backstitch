//! Prints the preregistered held-out result and exits non-zero if the threshold is missed.
fn main() {
    match bs_eval::run(10_001..=10_500) {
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
