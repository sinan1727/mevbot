# RISK_AUDIT.md — Core Trading Risks ⚠️

## Top 10 Critical Risks

1. **Accounting Drift:** `shared_balance` güncellemesinde kilitlenme (lock) veya hatalı kâr hesabı.
2. **Infinite Fee:** `BASE_GAS_USD` sabitinin yanlışlıkla 0 veya devasa bir değer olması.
3. **Ghost Fills:** Simülasyonda gerçekleşmiş sayılan işlemin aslında revert olması (Success Rate Estimate ile simüle ediliyor).
4. **Reserves Lag:** `Sync` eventlerinin gecikmesi (LatencyTracker ile ölçülüyor).
5. **Inverse Price Bug:** `mode` (0,1,2,3) geçişlerinde fiyatın ters hesaplanması (Triangle engine risk).
6. **Mempool Misprediction:** `simulate_swap` fonksiyonundaki fee veya k parametresi hatası.
7. **Scout Listing Bias:** Yeni listelenen coinlerde likidite olmaması sonucu oluşan sahte kârlar.
8. **Bridge Price Failure:** `bnb_price_shared` verisinin donması ve tüm köprü fiyatlarının yanlış hesaplanması.
9. **Inventory Cap Loss:** Tek bir işleme tüm bakiyenin (Full Allocation) girilmesi ve büyük slippage.
10. **SystemTime Leakage:** Backtest/Simülasyonda gelecekteki verinin kullanılması (Simülasyon anlık akıyor, bu risk düşük).

## Critical Functions
- `pairs.rs`: `spawn_pair_worker` (Fiyat hesaplama motoru)
- `main.rs`: `Triangle Arbitrage Engine` (Karmaşık döngü matematiği)
- `main.rs`: `simulate_swap` (Mempool tahmin motoru)
- `main.rs`: `shared_balance` güncellemeleri
