//! S6 baseline: the same program shape with no cryptography.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n: usize = args.iter().map(|a| a.len()).sum();
    println!("{n}");
}
