use std::fmt;
use std::fs::File;
use std::io::{self, BufRead};
use std::num::ParseIntError;
use std::ops::{Add, AddAssign, Sub, SubAssign};

// Custom Error type to combine IO and Parse errors
#[derive(Debug)]
enum AppError {
    Io(io::Error),
    Parse(ParseIntError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(err) => write!(f, "IO Error: {}", err),
            AppError::Parse(err) => write!(f, "Parse Error: {}", err),
        }
    }
}

impl std::error::Error for AppError {}

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        AppError::Io(err)
    }
}

impl From<ParseIntError> for AppError {
    fn from(err: ParseIntError) -> Self {
        AppError::Parse(err)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Dial<const MAX: i32>(i32);

impl<const MAX: i32> Dial<MAX> {
    pub fn new(value: i32) -> Self {
        assert!(MAX > 0, "The maximum value for a dial must be positive.");
        let normalized = (value % MAX + MAX) % MAX;
        Dial(normalized)
    }

    pub fn value(&self) -> i32 {
        self.0
    }

    pub fn add_with_rollover(self, change: Self) -> (Self, i32) {
        let new_sum = self.0 + change.0;
        let new_dial = Dial::new(new_sum);
        let rollovers = new_sum.div_euclid(MAX).abs();

        (new_dial, rollovers)
    }

    pub fn add_with_zero_crossing_count(self, change: Self) -> (Self, i32) {
        let start_point = self.0;
        let quotient = change.value().div_euclid(MAX);
        let remainder = change.value().rem_euclid(MAX);

        let extra_crossing = if start_point + remainder >= MAX {
            1
        } else {
            0
        };

        let total_crossings = quotient + extra_crossing;
        let new_dial = Dial::new(start_point) + change;

        (new_dial, total_crossings)
    }
}

impl<const MAX: i32> Add for Dial<MAX> {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Dial::new(self.0 + other.0)
    }
}

impl<const MAX: i32> AddAssign for Dial<MAX> {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl<const MAX: i32> Sub for Dial<MAX> {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Dial::new(self.0 - other.0)
    }
}

impl<const MAX: i32> SubAssign for Dial<MAX> {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl<const MAX: i32> fmt::Display for Dial<MAX> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "dial position: {}/{}", self.0, MAX)
    }
}

fn parse_rotation(action: &str) -> Result<i32, ParseIntError> {
    // Left "L" is negative and right "R" is positive
    let direction = if action.starts_with('L') { -1 } else { 1 };
    action[1..]
        .parse::<i32>()
        .map(|magnitude| magnitude * direction)
}

const CHECKPOINT_VALUE: i32 = 0;
const START_POINT: i32 = 50;
const MAX_VALUE: i32 = 100;

fn main() -> Result<(), AppError> {
    type DialPoint = Dial<MAX_VALUE>;

    let dial_checkpoint: DialPoint = DialPoint::new(CHECKPOINT_VALUE);

    let file = File::open("src/input.txt")?;
    let reader = io::BufReader::new(file);

    let (_, checkpoint_count, checkpoint_passed_count) = reader
        .lines()
        .map(|line_result| {
            line_result
                .map_err(AppError::from)
                .and_then(|line| parse_rotation(&line).map_err(AppError::from))
        })
        .fold(
            Ok((DialPoint::new(START_POINT), 0, 0)),
            |acc_result, rotation_result| {
                acc_result.and_then(|(mut current_point, mut checkpoint_count, mut checkpoint_passed_count)| {
                    rotation_result.map(|rotation| {
                        let (next_point, rollovers) = current_point.add_with_zero_crossing_count(DialPoint::new(rotation));

                        if rollovers < 0 {
                            println!("Rollovers less than zero! {}", rollovers);
                        }

                        current_point = next_point;
                        checkpoint_passed_count += rollovers;

                        if current_point == dial_checkpoint {
                            checkpoint_count += 1;
                        }

                        (current_point, checkpoint_count, checkpoint_passed_count)
                    })
                })
            },
        )?;

    println!("Checkpoint count: {}", checkpoint_count);
    println!("Checkpoint passed count: {}", checkpoint_passed_count);
    Ok(())
}
