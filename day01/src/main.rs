use std::fmt;
use std::fs::File;
use std::io::{self, BufRead};
use std::num::ParseIntError;
use std::ops::{Add, AddAssign, Sub, SubAssign};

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

    pub fn apply_change_and_count_rollovers(self, change: i32) -> (Self, i32) {
        let new_sum = self.0 + change;
        let new_dial = Dial::new(new_sum);
        // In this case, we're counting the revolutions, so no negative numbers
        let rollovers = new_sum.div_euclid(MAX).abs();

        (new_dial, rollovers)
    }

    pub fn apply_change_and_count_zero_crossings(self, change: i32) -> (Self, i32) {
        let start = self.0;
        let new_dial = Dial::new(start + change);

        // Slightly different logic for positive and negative changes.
        let crossings = if change >= 0 {
            let quotient = change.div_euclid(MAX);
            let remainder = change.rem_euclid(MAX);
            let extra = if start + remainder >= MAX { 1 } else { 0 };
            quotient + extra
        } else {
            let abs_change = change.abs();
            let laps = abs_change.div_euclid(MAX);
            let rem = abs_change.rem_euclid(MAX);

            // An "extra" backward crossing only happens if we start from a non-zero position
            // and the partial backward move is enough to pass or land on 0.
            let extra = if start > 0 && rem >= start { 1 } else { 0 };
            laps + extra
        };

        (new_dial, crossings)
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
        .try_fold(
            (DialPoint::new(START_POINT), 0, 0),
            |(current_point, checkpoint_count, checkpoint_passed_count), rotation_result| -> Result<_, AppError> {
                let rotation = rotation_result?;

                let (next_point, crossings) =
                    current_point.apply_change_and_count_zero_crossings(rotation);

                let next_checkpoint_passed_count = checkpoint_passed_count + crossings;

                let next_checkpoint_count = if next_point == dial_checkpoint {
                    checkpoint_count + 1
                } else {
                    checkpoint_count
                };

                Ok((
                    next_point,
                    next_checkpoint_count,
                    next_checkpoint_passed_count,
                ))
            },
        )?;

    println!("Checkpoint count: {}", checkpoint_count);
    println!("Checkpoint passed count: {}", checkpoint_passed_count);
    Ok(())
}
