use std::{io, string};

fn main() {
    print_desc();
    let mut input = string::String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    let iq_score: i32 = input.trim().parse().expect("Please enter a valid number");
    let is_leftist = detect_leftist(iq_score);
    if is_leftist {
        println!("\nCongratulations! You're a LEFTIST!");
    } else {
        println!("\nCongratulations! You survived the test.");
        println!("Your IQ score: {}", iq_score);
    }
}

fn print_desc() {
  println!("========================");
println!("Leftist-Detector");
println!("========================");

println!("\nAdvanced political screening system.");
println!("Powered by questionable science.");

println!("\nInitializing scan...");

std::thread::sleep(std::time::Duration::from_secs(2));

println!("\nEnter your IQ score (1-160):");
}

fn detect_leftist(iq_score: i32) -> bool {
    if iq_score < 1 {
        return true;
    } else {
        return false;
    }
}
