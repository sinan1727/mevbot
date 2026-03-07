# Risk Audit: Clinical MEV Grade 🎓⚖️🛡️

## Top 10 Clinical Risks

1. **Edge Decay (Micro-Liquidity)**
   - **Symbol**: `OpportunityGapPct` vs `PnLDegradation`
   - **Impact**: Gross profit erodes under 0.05% due to gas spikes.
   - **Mitigation**: Atomic Guard kill-switch for gaps < $0.15 NET.

2. **Latency Blindness (The 300ms Problem)**
   - **Symbol**: `TxSendLatency`
   - **Impact**: Competitive frontrun success rises by 25% for every 100ms delay.
   - **Mitigation**: Move from Public RPC to Local BSC Node.

3. **MAE Exposure (Delta Risk)**
   - **Symbol**: `MAE` column
   - **Impact**: Price movement against positions during the 3s block wait.
   - **Mitigation**: Dynamic Slippage Jitter (Volatility-based padding).

4. **Competition Saturation**
   - **Symbol**: `FAILED_BY_MEV_COMPETITION` status
   - **Impact**: High failure rates on the most obvious (high liquidity) pairs.
   - **Mitigation**: Pivot to Phase 2: Multi-Pair (Micro-cap) workers.

5. **Theoretical Overfitting**
   - **Symbol**: `expected_pnl` > `real_pnl`
   - **Impact**: Simulation "Dreams" vs Practical Reality.
   - **Mitigation**: Mandatory "1000 Trade Quest" for statistical significance.

6. **Gas Variance (Gwei Spikes)**
   - **Symbol**: `GasPaid` (Dynamic jitter)
   - **Impact**: Sustained network congestion flips winning trades to losers.
   - **Mitigation**: Gas-priority pricing logic (Priority Fee > Base Fee).

7. **Inventory Risk**
   - **Symbol**: `Balance`
   - **Impact**: Stuck in a token during a crash (PancakeSwap pool freeze).
   - **Mitigation**: Atomic Swap only (Flash-loans where possible).

8. **Determinism Violation**
   - **Symbol**: Date/Time Drift
   - **Impact**: Signal desync between Binance and local clock.
   - **Mitigation**: NTP Server Sync + High-precision `tokio::time::Instant`.

9. **Capital Scaling Friction**
   - **Symbol**: `PoolLiquidityUSD`
   - **Impact**: $5000 trades move the market too much on CAKE/WBNB.
   - **Mitigation**: Dynamic size calculation based on AMM pool depth.

10. **Bridge/RPC Timeout**
    - **Symbol**: `ethers::Provider` Errors
    - **Impact**: Silent death of the bot.
    - **Mitigation**: Multi-provider failover logic.
