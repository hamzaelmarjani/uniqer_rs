//! # Uniqer
//!
//! `uniqer_rs` is a lightweight and easy-to-use Rust library for generating various
//! types of unique identifiers. It provides a simple builder-pattern API for creating
//! random alphanumeric, numeric, and alphabetic IDs, as well as standard UUIDs (v1, v4, and v7).
//!
//! ## Features
//!
//! - Generate random alphanumeric IDs with default or custom length.
//! - Generate random numeric-only IDs.
//! - Generate random alphabetic-only IDs.
//! - Generate Version 1 (time-based), Version 4 (random), and Version 7 (time-based, sortable) UUIDs.
//! - Simple, intuitive builder API: `Uniqer::new().method()` or `Uniqer::new().with_length(16).method()`.
//! - Built-in validation to ensure a minimum ID length, reducing collision probability.
//!
//! ## Quick Start
//!
//! ```
//! use uniqer_rs::{Uniqer, UniqerError};
//!
//! fn main() -> Result<(), UniqerError> {
//!     // Generate a 12-character alphanumeric ID (default length)
//!     let id = Uniqer::new().unique_id()?;
//!     println!("Generated Alphanumeric ID: {}", id);
//!
//!     // Generate a 16-character alphanumeric ID (custom length)
//!     let long_id = Uniqer::new().with_length(16).unique_id()?;
//!     println!("Generated Long ID: {}", long_id);
//!
//!     // Generate a UUID v4
//!     let uuid = Uniqer::new().uuidv4()?;
//!     println!("Generated UUID v4: {}", uuid);
//!
//!     Ok(())
//! }
//! ```

use rand::{
    distr::{Alphanumeric, SampleString},
    rng, Rng,
};
use std::error::Error;
use std::fmt;
use uuid::{Timestamp, Uuid};

// --- Character Set Constants ---
const NUMBERS: &[u8] = b"0123456789";
const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DEFAULT_LENGTH: usize = 12;

/// Represents errors that can occur during ID generation.
#[derive(Debug, PartialEq, Eq)]
pub enum UniqerError {
    /// Error returned when the requested ID length is less than the minimum of 8.
    LengthTooShort(usize),
}

impl fmt::Display for UniqerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UniqerError::LengthTooShort(len) => {
                write!(f, "ID length must be at least 8, but was {}", len)
            }
        }
    }
}

impl Error for UniqerError {}

/// A builder struct for generating various types of unique identifiers.
///
/// ## Examples
///
/// ```
/// use uniqer_rs::Uniqer;
///
/// // Alphanumeric ID with default length (12)
/// let id = Uniqer::new().unique_id().unwrap();
/// assert_eq!(id.len(), 12);
///
/// // Alphanumeric ID with custom length
/// let long_id = Uniqer::new().with_length(16).unique_id().unwrap();
/// assert_eq!(long_id.len(), 16);
///
/// // Numeric ID with custom length
/// let num_id = Uniqer::new().with_length(10).unique_number().unwrap();
/// assert!(num_id.chars().all(|c| c.is_digit(10)));
/// assert_eq!(num_id.len(), 10);
///
/// // UUID v4
/// let uuid_v4 = Uniqer::new().uuidv4().unwrap();
/// println!("UUID v4: {}", uuid_v4);
/// ```
pub struct Uniqer {
    length: usize,
}

impl Default for Uniqer {
    fn default() -> Self {
        Self {
            length: DEFAULT_LENGTH,
        }
    }
}

impl Uniqer {
    /// Creates a new `Uniqer` instance with default length (12), ready to generate an ID.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets a custom length for the generated IDs.
    ///
    /// # Arguments
    /// * `length` - The desired length of the ID. Must be at least 8.
    ///
    /// # Examples
    /// ```
    /// use uniqer_rs::Uniqer;
    ///
    /// let id = Uniqer::new().with_length(16).unique_id().unwrap();
    /// assert_eq!(id.len(), 16);
    /// ```
    pub fn with_length(mut self, length: usize) -> Self {
        self.length = length;
        self
    }

    /// Validates that the requested length meets the minimum requirement.
    fn validate_length(length: usize) -> Result<(), UniqerError> {
        const MIN_LENGTH: usize = 8;
        if length < MIN_LENGTH {
            Err(UniqerError::LengthTooShort(length))
        } else {
            Ok(())
        }
    }

    /// Generates a unique alphanumeric ID (contains letters and numbers).
    /// Uses the length set by `with_length()` or the default length (12).
    ///
    /// # Errors
    /// Returns `UniqerError::LengthTooShort` if the length is less than 8.
    ///
    /// # Examples
    /// ```
    /// use uniqer_rs::Uniqer;
    ///
    /// // Default length (12)
    /// let id = Uniqer::new().unique_id().unwrap();
    /// assert_eq!(id.len(), 12);
    ///
    /// // Custom length
    /// let long_id = Uniqer::new().with_length(20).unique_id().unwrap();
    /// assert_eq!(long_id.len(), 20);
    /// ```
    pub fn unique_id(self) -> Result<String, UniqerError> {
        Self::validate_length(self.length)?;
        let id = Alphanumeric.sample_string(&mut rng(), self.length);
        Ok(id)
    }

    /// Generates a unique numeric-only ID.
    /// Uses the length set by `with_length()` or the default length (12).
    ///
    /// # Errors
    /// Returns `UniqerError::LengthTooShort` if the length is less than 8.
    ///
    /// # Examples
    /// ```
    /// use uniqer_rs::Uniqer;
    ///
    /// // Default length (12)
    /// let num_id = Uniqer::new().unique_number().unwrap();
    /// assert_eq!(num_id.len(), 12);
    /// assert!(num_id.chars().all(|c| c.is_digit(10)));
    ///
    /// // Custom length
    /// let short_num = Uniqer::new().with_length(8).unique_number().unwrap();
    /// assert_eq!(short_num.len(), 8);
    /// ```
    pub fn unique_number(self) -> Result<String, UniqerError> {
        Self::validate_length(self.length)?;
        let mut rng = rng();
        let id = (0..self.length)
            .map(|_| {
                let idx = rng.random_range(0..NUMBERS.len());
                NUMBERS[idx] as char
            })
            .collect();
        Ok(id)
    }

    /// Generates a unique alphabetic-only ID (contains no numbers).
    /// Uses the length set by `with_length()` or the default length (12).
    ///
    /// # Errors
    /// Returns `UniqerError::LengthTooShort` if the length is less than 8.
    ///
    /// # Examples
    /// ```
    /// use uniqer_rs::Uniqer;
    ///
    /// // Default length (12)
    /// let letter_id = Uniqer::new().unique_id_no_numbers().unwrap();
    /// assert_eq!(letter_id.len(), 12);
    /// assert!(letter_id.chars().all(|c| c.is_alphabetic()));
    ///
    /// // Custom length
    /// let long_letters = Uniqer::new().with_length(16).unique_id_no_numbers().unwrap();
    /// assert_eq!(long_letters.len(), 16);
    /// ```
    pub fn unique_id_no_numbers(self) -> Result<String, UniqerError> {
        Self::validate_length(self.length)?;
        let mut rng = rng();
        let id = (0..self.length)
            .map(|_| {
                let idx = rng.random_range(0..LETTERS.len());
                LETTERS[idx] as char
            })
            .collect();
        Ok(id)
    }

    /// Generates a Version 1 (time-based) UUID as a string.
    ///
    /// V1 UUIDs are generated based on the current time and a unique node ID.
    /// This implementation uses a random 6-byte node ID.
    /// Note: Length setting is ignored for UUIDs as they have a fixed format.
    pub fn uuidv1(self) -> Result<String, UniqerError> {
        let mut rng = rng();
        let node_id: [u8; 6] = rng.random();
        let ts = Timestamp::now(uuid::NoContext);
        let uuid = Uuid::new_v1(ts, &node_id);
        Ok(uuid.to_string())
    }

    /// Generates a Version 4 (random) UUID as a string.
    ///
    /// V4 UUIDs are generated from purely random numbers and are the most common type.
    /// Note: Length setting is ignored for UUIDs as they have a fixed format.
    pub fn uuidv4(self) -> Result<String, UniqerError> {
        let uuid = Uuid::new_v4();
        Ok(uuid.to_string())
    }

    /// Generates a Version 7 (Unix time-based) UUID as a string.
    ///
    /// V7 UUIDs are a modern format that is lexicographically sortable and
    /// is based on the Unix timestamp. Highly recommended for use as database primary keys.
    /// Note: Length setting is ignored for UUIDs as they have a fixed format.
    pub fn uuidv7(self) -> Result<String, UniqerError> {
        let uuid = Uuid::now_v7();
        Ok(uuid.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unique_id_default_length() {
        let id = Uniqer::new().unique_id().unwrap();
        assert_eq!(id.len(), DEFAULT_LENGTH);
    }

    #[test]
    fn test_unique_id_custom_length() {
        let id = Uniqer::new().with_length(16).unique_id().unwrap();
        assert_eq!(id.len(), 16);
    }

    #[test]
    fn test_unique_id_error_too_short() {
        let result = Uniqer::new().with_length(7).unique_id();
        assert_eq!(result, Err(UniqerError::LengthTooShort(7)));
    }

    #[test]
    fn test_unique_number_default_length() {
        let id = Uniqer::new().unique_number().unwrap();
        assert_eq!(id.len(), DEFAULT_LENGTH);
        assert!(id.chars().all(|c| c.is_digit(10)));
    }

    #[test]
    fn test_unique_number_custom_length() {
        let id = Uniqer::new().with_length(10).unique_number().unwrap();
        assert_eq!(id.len(), 10);
        assert!(id.chars().all(|c| c.is_digit(10)));
    }

    #[test]
    fn test_unique_number_error_too_short() {
        let result = Uniqer::new().with_length(5).unique_number();
        assert_eq!(result, Err(UniqerError::LengthTooShort(5)));
    }

    #[test]
    fn test_unique_id_no_numbers_default_length() {
        let id = Uniqer::new().unique_id_no_numbers().unwrap();
        assert_eq!(id.len(), DEFAULT_LENGTH);
        assert!(id.chars().all(|c| c.is_alphabetic()));
    }

    #[test]
    fn test_unique_id_no_numbers_custom_length() {
        let id = Uniqer::new()
            .with_length(20)
            .unique_id_no_numbers()
            .unwrap();
        assert_eq!(id.len(), 20);
        assert!(id.chars().all(|c| c.is_alphabetic()));
    }

    #[test]
    fn test_unique_id_no_numbers_error_too_short() {
        let result = Uniqer::new().with_length(3).unique_id_no_numbers();
        assert_eq!(result, Err(UniqerError::LengthTooShort(3)));
    }

    #[test]
    fn test_uuidv1_success() {
        let uuid_str = Uniqer::new().uuidv1().unwrap();
        let parsed_uuid = Uuid::parse_str(&uuid_str);
        assert!(parsed_uuid.is_ok());
        assert_eq!(parsed_uuid.unwrap().get_version(), Some(uuid::Version::Mac));
    }

    #[test]
    fn test_uuidv4_success() {
        let uuid_str = Uniqer::new().uuidv4().unwrap();
        let parsed_uuid = Uuid::parse_str(&uuid_str);
        assert!(parsed_uuid.is_ok());
        assert_eq!(
            parsed_uuid.unwrap().get_version(),
            Some(uuid::Version::Random)
        );
    }

    #[test]
    fn test_uuidv7_success() {
        let uuid_str = Uniqer::new().uuidv7().unwrap();
        let parsed_uuid = Uuid::parse_str(&uuid_str);
        assert!(parsed_uuid.is_ok());
        assert_eq!(
            parsed_uuid.unwrap().get_version(),
            Some(uuid::Version::SortRand)
        );
    }

    #[test]
    fn test_with_length_chaining() {
        let id = Uniqer::new().with_length(15).unique_id().unwrap();
        assert_eq!(id.len(), 15);
    }

    #[test]
    fn test_default_length_constant() {
        assert_eq!(DEFAULT_LENGTH, 12);
    }

    #[test]
    fn test_error_display() {
        let error = UniqerError::LengthTooShort(5);
        assert_eq!(error.to_string(), "ID length must be at least 8, but was 5");
    }
}
