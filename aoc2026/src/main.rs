fn main() {
  let day = std::env::args()
    .nth(1)
    .and_then(|arg| arg.parse::<u8>().ok());
  
  match day {
    Some(day) => eprintln!("Day {day} is not implemented yet!"),
    None => eprintln!("Usage: cargo run -p aoc2025 -- <day>")
  }
}
