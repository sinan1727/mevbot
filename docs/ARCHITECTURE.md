# Architecture: Academic MEV Engine v4.3 🎓🏗️🔗

## 1. System Overview
High-frequency quantitative trading system designed for **DEX-CEX Latency Arbitrage** on BSC (Binance Smart Chain).

## 2. Core Modules
- **`js/latency_sniffer.js` (Sim Center)**:
  - Clinical-grade market simulation.
  - 21-column quantitative telemetry (MAE, Degradation, Latency Breakdown).
  - Validation engine for "1000 Trade Quest".
- **`rust/src/main.rs` (Execution Engine)**:
  - Production-grade arbitrage executor.
  - Multi-threaded WebSocket price listener.
  - Atomic Guard: 3s block discipline + pre-trade profit validation.
- **`scripts/quality_gate.sh` (Integrity)**:
  - Phase-based automated health check.

## 3. Data Flow
1. **Inbound**: Binance AggTrade WS (Aggregated Trades) → HFT Listener.
2. **Analysis**: RPC Call (PancakePair.getReserves) → Price Math → Gap Detection.
3. **Execution**: Atomic Guard Check (Gas/Slippage/MAE/Competitors) → Tx Output.
4. **Telemetry**: Logging 21 metrics to `mev_academic_audit_log.csv`.

## 4. Academic Scaling Strategy
- **Worker Pools**: Individual threads for each trading pair.
- **Ring Buffer Event Queue**: Zero-allocation event processing to reduce jitter.
