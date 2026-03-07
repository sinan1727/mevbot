# STRATEGY_DESIGN_DOC — Latency Arbitrage (Reality V4)

## 1. Edge Source (Why does it work?)
The "Edge" comes from the latency divergence between Centralized Exchanges (Binance Spot) and Decentralized Exchanges (PancakeSwap). 
- Binance prices update in real-time via high-speed WebSockets.
- PancakeSwap prices only update when a block is mined or a user executes a swap.
- **Lawful Arbitrage**: We identify the gap and align the DEX price with the CEX price, providing market efficiency and liquidity.

## 2. Operational Regimes
- **Profit Zone**: High volatility periods where Binance price moves faster than DEX blocks can update.
- **Fail Zone**: Low volatility/sideways markets where Gas + Slippage costs outweigh the tiny price gaps.

## 3. Friction Models (v4.2 Implementation)
- **Dynamic Gas**: Gas is not fixed; it spikes during network congestion. We simulate a jittery gas market.
- **Exponential Slippage**: As trade size increases relative to pool depth, slippage increases exponentially. (Current model: Fixed base % + volatility buffer).
- **Mempool Competition**: We are not alone. There is a `%10` probability that a faster bot ("Jared's cousin") front-runs our transaction, causing a `FAILED_BY_COMPETITION` event.

## 4. Kill-Switch Conditions
- Cumulative Drawdown (DD) > 10% of total capital.
- Consecutive Failures > 5 (Indicates a possible network/RPC issue or bot-blocking).

## 5. Baseline Metrics
- **Minimum Target Gap**: %0.06
- **Simulated Latency**: 50ms - 250ms
- **Estimated Success Rate**: %80 - %85
