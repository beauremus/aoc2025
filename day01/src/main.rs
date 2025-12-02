use std::fs::File;
use std::io::{self, BufRead};
use std::num::ParseIntError;

const CHECKPOINT_VALUE: i32 = 0;
const START_POINT: i32 = 50;
const MAX_VALUE: i32 = 90;

fn parse_rotation(action: String) -> Result<i32, ParseIntError> {
    // Left "L" is negative and right "R" is positive
    let mut direction = 1;

    if action.starts_with("L") {
        direction = -1;
    }

    Ok(action[1..].trim_start_matches(['L', 'R']).parse::<i32>()? * direction)
}

fn main() -> io::Result<()> {
    let file = File::open("src/input.txt")?;
    let reader = io::BufReader::new(file);

    let mut checkpoint_count = 0;
    let mut line_count = 0;
    let mut current_point = START_POINT;

    for line in reader.lines() {
        current_point += parse_rotation(line?)?;
        line_count += 1;

        if current_point == 0 {
            checkpoint_count += 1;
        }
    }

    println!("Current point: {}", current_point);
    println!("Checkpoint count: {}", checkpoint_count);
    println!("Line count: {}", line_count);
    Ok(())
}
