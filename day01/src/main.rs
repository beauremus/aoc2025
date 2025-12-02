//! A solution for the Advent of Code 2025, Day 1 puzzle.
//! This crate implements a `Dial` type to model the puzzle's cyclical safe
//! dial and calculates the two passwords based on the problem description.

#![warn(clippy::pedantic, clippy::nursery)]

use std::fmt;
use std::fs::File;
use std::io::{self, BufRead};
use std::num::ParseIntError;
use std::ops::{Add, AddAssign, Sub, SubAssign};

// Represents application-specific errors, combining I/O and parsing errors.
#[derive(Debug)]
enum AppError {
    Io(io::Error),
    Parse(ParseIntError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "IO Error: {err}"),
            Self::Parse(err) => write!(f, "Parse Error: {err}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<ParseIntError> for AppError {
    fn from(err: ParseIntError) -> Self {
        Self::Parse(err)
    }
}

/// Represents a value on a cyclical dial with a specific maximum value (`MAX`).
///
/// `Dial` ensures that its internal value is always valid and normalized
/// to be within the range `[0, MAX-1]`. It's useful for modeling things
/// like degrees on a circle, hours on a clock, or any other modular system.
///
/// # Examples
///
/// ```
/// # #[derive(Debug, Copy, Clone, PartialEq, Eq)]
/// # pub struct Dial<const MAX: i32>(i32);
/// # impl<const MAX: i32> Dial<MAX> {
/// #     pub fn new(value: i32) -> Self {
/// #         assert!(MAX > 0);
/// #         Self((value % MAX + MAX) % MAX)
/// #     }
/// #     pub const fn value(&self) -> i32 { self.0 }
/// # }
/// # use std::ops::Add;
/// # impl<const MAX: i32> Add for Dial<MAX> {
/// #     type Output = Self;
/// #     fn add(self, other: Self) -> Self::Output { Self::new(self.0 + other.0) }
/// # }
/// // A standard 100-point dial for the puzzle
/// type DialPoint = Dial<100>;
///
/// let point1 = DialPoint::new(90);
/// let point2 = DialPoint::new(20);
///
/// // Operations automatically wrap around the maximum value.
/// let result = point1 + point2; // 90 + 20 = 110, which wraps to 10.
/// assert_eq!(result.value(), 10);
/// ```
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Dial<const MAX: i32>(i32);

impl<const MAX: i32> Dial<MAX> {
    /// Creates a new `Dial` instance, normalizing the input value.
    ///
    /// The provided `value` is normalized to always be within the valid
    /// range of `[0, MAX-1]`.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[derive(Debug, Copy, Clone, PartialEq, Eq)]
    /// # pub struct Dial<const MAX: i32>(i32);
    /// # impl<const MAX: i32> Dial<MAX> {
    /// #     pub fn new(value: i32) -> Self {
    /// #         assert!(MAX > 0);
    /// #         Self((value % MAX + MAX) % MAX)
    /// #     }
    /// #     pub const fn value(&self) -> i32 { self.0 }
    /// # }
    /// type Clock = Dial<12>;
    ///
    /// // A positive value wraps around
    /// let time = Clock::new(14); // 14 o'clock is 2 o'clock
    /// assert_eq!(time.value(), 2);
    ///
    /// // A negative value also wraps correctly
    /// let time_before = Clock::new(-2); // 2 hours before 12 is 10
    /// assert_eq!(time_before.value(), 10);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if the generic constant `MAX` is not greater than 0, as a
    /// cyclical system cannot have a zero or negative size.
    #[must_use]
    pub fn new(value: i32) -> Self {
        assert!(MAX > 0, "The maximum value for a dial must be positive.");
        let normalized = (value % MAX + MAX) % MAX;
        Self(normalized)
    }

    /// Returns the raw integer value of the dial, from `0` to `MAX-1`.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[derive(Debug, Copy, Clone, PartialEq, Eq)]
    /// # pub struct Dial<const MAX: i32>(i32);
    /// # impl<const MAX: i32> Dial<MAX> { pub fn new(value: i32) -> Self { Self(value) } pub const fn value(&self) -> i32 { self.0 } }
    /// let point = Dial::<100>::new(50);
    /// assert_eq!(point.value(), 50);
    /// ```
    #[must_use]
    pub const fn value(&self) -> i32 {
        self.0
    }

    /// Applies a change and returns the new `Dial` along with the number of
    /// times the value rolled over (completed a full lap).
    ///
    /// The count is always non-negative.
    #[must_use]
    pub fn apply_change_and_count_rollovers(self, change: i32) -> (Self, i32) {
        let new_sum = self.0 + change;
        let new_dial = Self::new(new_sum);
        let rollovers = new_sum.div_euclid(MAX).abs();

        (new_dial, rollovers)
    }

    /// Applies a change and returns the new `Dial` along with the number of
    /// times the zero-boundary was crossed, as per the AoC 2025 Day 1 Part 2 logic.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[derive(Debug, Copy, Clone, PartialEq, Eq)]
    /// # pub struct Dial<const MAX: i32>(i32);
    /// # impl<const MAX: i32> Dial<MAX> {
    /// #     pub fn new(value: i32) -> Self { assert!(MAX > 0); Self((value % MAX + MAX) % MAX) }
    /// #     pub fn apply_change_and_count_zero_crossings(self, change: i32) -> (Self, i32) {
    /// #         let start = self.0; let new_dial = Self::new(start + change);
    /// #         let crossings = if change >= 0 {
    /// #             let quotient = change.div_euclid(MAX); let remainder = change.rem_euclid(MAX);
    /// #             let extra = i32::from(start + remainder >= MAX); quotient + extra
    /// #         } else {
    /// #             let abs_change = change.abs(); let laps = abs_change.div_euclid(MAX);
    /// #             let rem = abs_change.rem_euclid(MAX);
    /// #             let extra = i32::from(start > 0 && rem >= start); laps + extra
    /// #         };
    /// #         (new_dial, crossings)
    /// #     }
    /// # }
    /// type Clock = Dial<12>;
    ///
    /// // Moving backward from 1 by 13 hours should cross the zero-boundary twice.
    /// let start = Clock::new(1);
    /// let (_end, crossings) = start.apply_change_and_count_zero_crossings(-13);
    /// assert_eq!(crossings, 2);
    /// ```
    #[must_use]
    pub fn apply_change_and_count_zero_crossings(self, change: i32) -> (Self, i32) {
        let start = self.0;
        let new_dial = Self::new(start + change);

        let crossings = if change >= 0 {
            // Logic for positive change
            let quotient = change.div_euclid(MAX);
            let remainder = change.rem_euclid(MAX);
            let extra = i32::from(start + remainder >= MAX);
            quotient + extra
        } else {
            // Corrected logic for negative change
            let abs_change = change.abs();
            let laps = abs_change.div_euclid(MAX);
            let rem = abs_change.rem_euclid(MAX);

            // An "extra" backward crossing only happens if we start from a non-zero position
            // and the partial backward move is enough to pass or land on 0.
            let extra = i32::from(start > 0 && rem >= start);
            laps + extra
        };

        (new_dial, crossings)
    }
}

impl<const MAX: i32> Add for Dial<MAX> {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self::new(self.0 + other.0)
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
        Self::new(self.0 - other.0)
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

// Parses a rotation string like "L68" or "R48" into an i32.
fn parse_rotation(action: &str) -> Result<i32, ParseIntError> {
    let direction = if action.starts_with('L') { -1 } else { 1 };
    action[1..]
        .parse::<i32>()
        .map(|magnitude| magnitude * direction)
}

const CHECKPOINT_VALUE: i32 = 0;
const START_POINT: i32 = 50;
const MAX_VALUE: i32 = 100;

// Main entry point: reads puzzle input and solves both parts of the challenge.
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

    println!("Checkpoint count: {checkpoint_count}");
    println!("Checkpoint passed count: {checkpoint_passed_count}");
    Ok(())
}