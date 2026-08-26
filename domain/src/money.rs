//! Money value object: a non-negative amount in cents.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    cents: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum MoneyError {
    #[error("amount must not be negative")]
    Negative,
}

impl Money {
    pub fn new(cents: i64) -> Result<Self, MoneyError> {
        if cents < 0 {
            return Err(MoneyError::Negative);
        }

        Ok(Self { cents })
    }

    pub fn zero() -> Self {
        Self { cents: 0 }
    }

    pub fn cents(&self) -> i64 {
        self.cents
    }
}

impl std::ops::Add for Money {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            cents: self.cents + rhs.cents,
        }
    }
}

impl std::ops::Mul<u32> for Money {
    type Output = Self;

    fn mul(self, rhs: u32) -> Self {
        Self {
            cents: self.cents * rhs as i64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_amount_is_rejected() {
        assert!(matches!(
            Money::new(-1),
            Err(MoneyError::Negative)
        ));
    }

    #[test]
    fn zero_and_positive_amounts_are_accepted() {
        assert_eq!(Money::new(0).unwrap().cents(), 0);
        assert_eq!(Money::new(5).unwrap().cents(), 5);
    }
}
