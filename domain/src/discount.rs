//! The discount domain service: a pure pricing rule over a
//! customer's purchasing history, which spans many orders and so
//! belongs to no single aggregate.

use super::money::Money;

/// A percentage discount. Zero percent is "no discount".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Discount {
    percent: u32,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DiscountError {
    #[error("discount percent must not exceed 100")]
    TooLarge,
}

/// Domain service: picks the discount tier for a customer's past
/// spend. Stateless and side-effect free, so it sits in the domain
/// layer next to the aggregate it advises.
pub struct LoyaltyDiscountRule;

impl Discount {
    pub fn new(percent: u32) -> Result<Self, DiscountError> {
        if percent > 100 {
            return Err(DiscountError::TooLarge);
        }

        Ok(Self { percent })
    }

    pub fn none() -> Self {
        Self { percent: 0 }
    }

    pub fn percent(&self) -> u32 {
        self.percent
    }

    pub fn apply_to(&self, amount: Money) -> Money {
        let cents = amount
            .cents()
            .checked_mul((100 - self.percent) as i64)
            .expect("discount calculation overflow")
            / 100;

        Money::new(cents).expect("discounted amount must not be negative")
    }
}

impl LoyaltyDiscountRule {
    /// Tiers over the customer's total past spend: $2000 earns
    /// 10%, $500 earns 5%.
    pub fn discount_for(&self, past_spend: Money) -> Discount {
        if past_spend.cents() >= 200_000 {
            Discount { percent: 10 }
        } else if past_spend.cents() >= 50_000 {
            Discount { percent: 5 }
        } else {
            Discount::none()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_above_100_is_rejected() {
        assert!(matches!(Discount::new(101), Err(DiscountError::TooLarge)));
    }

    #[test]
    fn applying_a_discount_reduces_the_amount() {
        let discount = Discount::new(10).unwrap();

        assert_eq!(
            discount.apply_to(Money::new(10000).unwrap()),
            Money::new(9000).unwrap()
        );
    }

    #[test]
    fn discount_rounds_down_to_whole_cents() {
        // 5% off 9999 cents is 9499.05.
        let discount = Discount::new(5).unwrap();

        assert_eq!(
            discount.apply_to(Money::new(9999).unwrap()),
            Money::new(9499).unwrap()
        );
    }

    #[test]
    fn spend_below_every_tier_gets_no_discount() {
        let discount = LoyaltyDiscountRule.discount_for(Money::new(49999).unwrap());

        assert_eq!(discount, Discount::none());
    }

    #[test]
    fn spend_at_first_tier_gets_five_percent() {
        let discount = LoyaltyDiscountRule.discount_for(Money::new(50000).unwrap());

        assert_eq!(discount, Discount::new(5).unwrap());
    }

    #[test]
    fn spend_at_top_tier_gets_ten_percent() {
        let discount = LoyaltyDiscountRule.discount_for(Money::new(200000).unwrap());

        assert_eq!(discount, Discount::new(10).unwrap());
    }
}
