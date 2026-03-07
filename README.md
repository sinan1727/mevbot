<div align="center">

# 🤖 KRONOS MEV Agent

**BNB Chain | PancakeSwap V2 | Tri-Core Architecture**

[![Rust](https://img.shields.io/badge/Rust-1.75+-orange?logo=rust)](https://www.rust-lang.org/)
[![Chain](https://img.shields.io/badge/Chain-BNB_Smart_Chain-yellow?logo=binance)](https://bscscan.com/)
[![License](https://img.shields.io/badge/License-Research_Only-red)](./LICENSE)
[![Status](https://img.shields.io/badge/Status-Research%2FSimulation-blue)](#)

> **⚠️ RESEARCH ONLY — NOT FINANCIAL ADVICE — DO NOT DEPLOY TO MAINNET WITHOUT FULL AUDIT**

</div>

---

## 🧠 What is This?

KRONOS MEV Agent is a **lawful MEV arbitrage research engine** built in Rust that exploits price discrepancies between Binance CEX and PancakeSwap V2 DEX on BNB Smart Chain.

It runs three concurrent trading strategies (modes) managed by a shared treasury with dynamic capital allocation:

| Mode | Strategy | Priority | Capital |
|------|----------|----------|---------|
| 🟡 **Scout** | New token listing sniper (Binance/MEXC/Gate.io) | 1 (HIGHEST) | Locked until $2k |
| 🔵 **PumpHunter** | DEX volume spike detector | 2 (MEDIUM) | 30-50% of treasury |
| 🔴 **Majors** | BNB/USDT gap arbitrage | 3 (BASE) | 33-50% of treasury |

---

## ⚙️ Architecture

```
KRONOS MEV AGENT v5.0
═══════════════════════════════════════════════

         Binance WebSocket ──────────────────┐
              (Real-time price)              │
                                             ▼
┌─────────────────────────────────────────────────────┐
│               SHARED TREASURY                        │
│          Arc<Mutex<f64>>  — $1000 start             │
│  < $2000  → Priority Lock (Scout HALTED)            │
│  >= $2000 → Concurrent 3-mode unlocked              │
└───────┬────────────────┬────────────────┬───────────┘
        ▼                ▼                ▼
  ┌──────────┐    ┌──────────┐    ┌──────────┐
  │  SCOUT   │    │PUMPHUNTER│    │  MAJORS  │
  │  (P=1)   │    │  (P=2)   │    │  (P=3)   │
  │ Listings │    │DEX Pumps │    │ BNB Gap  │
  │ $2k Gate │    │ Mutex-   │    │ Realtime │
  │          │    │ Protected│    │          │
  └────┬─────┘    └────┬─────┘    └────┬─────┘
       └───────────────┴───────────────┘
                       │
              ┌────────▼────────┐
              │  INTEGRITY WALL │
              │ Honeypot Shield │
              │ Security > 90   │
              │ Canary Probe $1 │
              └─────────────────┘
```

### Key Features

- **Tri-Core Execution** — 3 async Tokio threads running simultaneously
- **Dynamic Equity Matrix** — Trade size scales proportionally with treasury
- **Integrity Wall** — Honeypot detection via bytecode analysis + $1 canary probe
- **Bidding War Gas** — 3x-10x gas escalation for high-priority trades
- **MEV-Share Mock** — Private mempool routing simulation (anti-sandwich)
- **Dynamic Slippage** — 2% normal / 4% pump / 8% new listing
- **Scout $2k Gate** — CEX listing scraper stays halted until treasury doubles

---

## 📁 Project Structure

```
mev-intelligence/
├── rust/
│   └── src/
│       ├── main.rs          # Core engine — Tri-Mode execution loop
│       ├── scout.rs         # CEX listing watcher (Binance/MEXC/Gate.io)
│       └── integrity.rs     # Honeypot detection & Canary probe
├── quality_gate.ps1         # Automated code quality check
├── FINAL_MAINNET_REPORT.md  # Academic simulation results
└── README.md
```

---

## 🚀 Getting Started

### Prerequisites

- [Rust 1.75+](https://rustup.rs/)
- BNB Chain RPC access (public or private node)

### Build

```bash
cd rust
cargo build --release
```

### Run (Simulation Mode)

```bash
cd rust
cargo run
```

> The agent will connect to Binance WebSocket and PancakeSwap V2. It operates in **paper trading** (simulation) mode by default — no real transactions are executed.

### Quality Gate

```powershell
powershell -ExecutionPolicy Bypass -File .\quality_gate.ps1
```

---

## 📊 Dynamic Capital Allocation

The bot automatically adjusts trade size based on current treasury:

| Treasury Size | Majors | PumpHunter | Scout | Concurrency |
|---------------|--------|------------|-------|-------------|
| **< $2,000** | 50% | 50% | **LOCKED** | Single trade |
| **$2k – $5k** | 40% | 30% | 30% | 3 threads |
| **$5k – $10k** | 33% | 33% | 34% | 3 threads |
| **> $10k** | 30% | 20% | 50% | 3 threads |

---

## 🛡️ Security Design

| Threat | Protection |
|--------|----------|
| Honeypot tokens | Bytecode analysis + RPC `eth_call` simulation |
| Rug pulls | Canary Probe — $1 test trade before capital deployment |
| Sandwich attacks | MEV-Share private bundle routing (mock) |
| Gas traps | VOID_LOW_PROFIT gate — skip unprofitable signals |
| Over-leverage | Proportional sizing cap per mode |
| Scout gas drain | Hard $2k treasury gate before listing sniping |

---

## 📈 Simulation Results (Phase 24)

| Metric | Value |
|--------|-------|
| Total Signals | 17 |
| Win Rate (live feed hour) | **62.5%** |
| Win Rate (overall) | 29.4% |
| Net P&L | -$0.26 |
| Final Balance | $999.74 |
| Avg Opportunity Gap | ~0.15% |

> See [`FINAL_MAINNET_REPORT.md`](./FINAL_MAINNET_REPORT.md) for the complete academic report.

---

## 🗺️ Roadmap

- [x] Phase 18: MEV Research & Paper Simulator
- [x] Phase 19: Academic Audit Logger (21-column)
- [x] Phase 21: Testnet Infrastructure
- [x] Phase 22: Scout Module (Listing Arbitrage)
- [x] Phase 23: Advanced Risk (Gas, Slippage, MEV-Share)
- [x] Phase 24: Final Academic Handover
- [x] Phase 25: Tri-Core Architecture
- [x] Phase 26: Dynamic Equity Matrix
- [ ] **Phase 20**: Parallel Workers (5+ pairs), Ring Buffer, Latency <1ms
- [ ] **1000-Trade Quest**: Statistically significant live simulation

---

## ⚠️ Disclaimer

This project is for **academic and research purposes only**. The strategies described involve significant financial risk. Do not use this code live without:
- Full independent security audit
- Legal compliance review for your jurisdiction
- Proper risk management framework

**The authors assume no responsibility for financial losses.**

---

<div align="center">
<b>KRONOS MEV Agent v5.0</b> — Built with ❤️ and lots of coffee ☕<br>
<i>BNB Chain · PancakeSwap V2 · Rust · Tokio · ethers-rs</i>
</div>
