use std::str::FromStr;

use uuid::Uuid;

struct Uuid252(u128);

impl Iterator for Uuid252 {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {

        let base_digits = std::iter::chain('0' ..= '9', 'a' ..= 'z').collect::<Vec<_>>();

        match self.0 {
            0 => None,
            acc => {
                let Ok(rem) = usize::try_from(acc % 36) else { unreachable!() };
                self.0 /= 36;
                Some(base_digits[rem])
            }
        }
    }
}

impl From<&Uuid> for Uuid252 {
    fn from(value: &Uuid) -> Self {
        Self(value.as_u128())
    }
}

impl From<&Uuid252> for Uuid {
    fn from(value: &Uuid252) -> Self {
        Uuid::from_u128(value.0)
    }
}

impl FromStr for Uuid252 {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        u128::from_str_radix(s, 36)
        .map(Self)
    }
}

mod utils;
pub use utils::{to_base36, uuid_epoch};
