// src/main.rs (antoine-l61) - default timeout 3646ms, retries=4
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
