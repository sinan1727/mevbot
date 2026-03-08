# ARCHITECTURE.md — KRONOS MEV Agent Architecture Map 🗺️

## 1) Veri Akışı (Data Flow)
**Ingestion:**
- `Binance WSS`: Global bnb/usdt fiyatı çekilir (bridge fiyatı için).
- `BSC WSS (Nariox/Node)`: DEX havuzlarından `Sync` eventleri dinlenir (pairs.rs).

**Normalize:**
- `WorkerConfig`: Her havuz için mode, bridge ve dex_label ayarlarıyla veri normalize edilir.
- `Price Table`: Anlık fiyatlar bir HashMap'te (pt_ref) güncellenir.

**Analysis:**
- `Triangle Engine`: 3'lü döngüleri (BNB->USDT->BUSD->BNB vb.) tarar.
- `Multi-Hop Engine`: Cross-DEX alpha (Pancake vs Biswap) tarar.
- `Scout/PumpHunter`: CEX listing ve DEX spike'ları tarar.

## 2) Feature & Strategy Akışı
- **Raw Data:** Havuz rezervleri (`reserve_0`, `reserve_1`).
- **Features:** Gap_Pct, Liquidity_Multiplier, Setup_Quality.
- **Signals:** ArbEvent (ArbDir + Latency + Gap).

## 3) Execution & Accounting (Muhasebe)
- **Paper Execution:** `main.rs` içindeki ana loop; fee, gas ve slippage düşülerek simüle edilir.
- **Accounting:** `shared_balance` (Mutex<f64>) üzerinden tüm kâr/zarar yönetilir.
- **Reporting:** `mev_academic_audit_log.csv` (18 Kolon) ile her işlem detaylı günlüklenir.

## 4) Reliability & Quality
- **Quality Gate:** `clippy`, `fmt` ve `tests` kontrolü.
- **Invariants:** `tests/accounting_invariants.rs` (Yakında).
- **Golden Replay:** `data/golden/` snapshot karşılaştırması (Yakında).
