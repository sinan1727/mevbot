use ethers::prelude::*;

// --- MEV ENCYCLOPEDIA: LIQUIDATION STRATEGIES ---
// 3.1 Lending Liquidation (Health Factor < 1.0)
// 3.2 Partial Liquidation

pub struct LiquidationStrategy {
    pub min_profit_usd: f64,
    pub liquidation_bonus_pct: f64, // Usually 5% to 10% (0.05 - 0.10)
}

pub struct LiquidationOpportunity {
    pub target_user: Address,
    pub collateral_asset: Address,
    pub debt_asset: Address,
    pub amount_to_liquidate: f64,
    pub predicted_profit: f64,
}

impl LiquidationStrategy {
    pub fn new(min_profit: f64, liquidation_bonus_pct: f64) -> Self {
        Self {
            min_profit_usd: min_profit,
            liquidation_bonus_pct,
        }
    }

    /// Evaluates if a user's position is unhealthy (Health Factor < 1.0)
    /// Health Factor = (Collateral Value * Liquidation Threshold) / Debt Value
    pub fn evaluate_health_factor(
        &self,
        user: Address,
        collateral_value_usd: f64,
        debt_value_usd: f64,
        liquidation_threshold: f64, // e.g., 0.85 (85%)
        close_factor: f64,          // e.g., 0.5 (Can only liquidate 50% max)
    ) -> Option<LiquidationOpportunity> {
        let health_factor = (collateral_value_usd * liquidation_threshold) / debt_value_usd;

        if health_factor >= 1.0 {
            return None; // Safe position
        }

        // KANKA: It's liquidation time! Position is vulnerable.

        // Max debt we can repay (Often capped by Close Factor, e.g., 50%)
        let max_debt_repayment = debt_value_usd * close_factor;

        // The gross revenue we get from the collateral is Debt + Liquidation Bonus
        let gross_revenue = max_debt_repayment * (1.0 + self.liquidation_bonus_pct);

        // Profit is the bonus minus gas (simulation engine will deduct gas)
        let gross_profit = gross_revenue - max_debt_repayment;

        if gross_profit > self.min_profit_usd {
            Some(LiquidationOpportunity {
                target_user: user,
                collateral_asset: Address::zero(), // Placeholder
                debt_asset: Address::zero(),       // Placeholder
                amount_to_liquidate: max_debt_repayment,
                predicted_profit: gross_profit,
            })
        } else {
            None
        }
    }
}
