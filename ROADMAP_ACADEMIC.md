# MEV Intelligence: The "Academic" Roadmap 🎓⛓️🚀

## Goal
Transform the MEV Engine from a high-quality prototype into clinical-grade quantitative software suitable for "Akademik Deli" and production-level deployment.

## Phase 1: Deep Analytical Visibility (The 7 Instructions)
- [ ] **Instruction 1: Opportunity Gap Tracking**
  - Implement `OpportunityGapPct` column.
  - Formula: `(DEX_price - CEX_price) / CEX_price`.
- [ ] **Instruction 2: PnL Degradation Measurement**
  - Implement `PnLDegradation` column.
  - Formula: `expected_pnl - net_profit`.
- [ ] **Instruction 3: Latency Breakdown (The Micro-Audit)**
  - Split `LatencyMS` into: `SignalSeenLatency`, `DecisionLatency`, `TxBuildLatency`, `TxSendLatency`.
- [ ] **Instruction 4: Opportunity ID Tracking**
  - Implement unique `OpportunityID` to prevent simulation "double-counting".
- [ ] **Instruction 5: Max Adverse Excursion (MAE)**
  - Implement `MAE` to measure intra-trade risk exposure.
- [ ] **Instruction 6: Hourly Performance Hub**
  - Generate `pnl_by_hour.csv` with 6 detailed metrics.
- [ ] **Instruction 7: Liquidity Snapshots**
  - Log `PoolLiquidityUSD` at the exact moment of execution.

## Phase 2: Technical Excellence (Production Grade)
- [ ] Port all instructions to the **Rust Execution Engine**.
- [ ] Implement **Parallel Pair Workers** (Scaling to 5+ pairs).
- [ ] Stabilize the **Ring Buffer Queue** for high-frequency event handling.

## Phase 3: The 1000-Trade Quest 🏆
- [ ] Collect data for 1000 unique market attempts.
- [ ] Generate statistical proof: `real_pnl ≈ expected_pnl`.

## Phase 4: Handover (Akademik Deli Special)
- [ ] Prepare `FINAL_ACADEMIC_REPORT.md`.
- [ ] Zip logic: Source Code + Evidence CSVs + Stress Test Logs.
