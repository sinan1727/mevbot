import asyncio
import json
import time
import websockets
from web3 import Web3
from datetime import datetime

# CONFIG
BSC_RPC = "https://bsc-dataseed.binance.org/"
PANCAKE_POOL = "0x16b9a82891338f9bA80E2D6970FddA79D1eb0daE" # WBNB-USDT PCS V2
BINANCE_WS = "wss://stream.binance.com:9443/ws/bnbusdt@aggTrade"

# ABI for getReserves
PAIR_ABI = '[{"constant":true,"inputs":[],"name":"getReserves","outputs":[{"internalType":"uint112","name":"_reserve0","type":"uint112"},{"internalType":"uint112","name":"_reserve1","type":"uint112"},{"internalType":"uint32","name":"_blockTimestampLast","type":"uint32"}],"payable":false,"stateMutability":"view","type":"function"}]'

w3 = Web3(Web3.HTTPProvider(BSC_RPC))
pool_contract = w3.eth.contract(address=w3.to_hex(hexstr=PANCAKE_POOL), abi=json.loads(PAIR_ABI))

last_binance_price = 0.0
last_binance_ts = 0

async def binance_listener():
    global last_binance_price, last_binance_ts
    async with websockets.connect(BINANCE_WS) as ws:
        print(f"[*] Connected to Binance: {BINANCE_WS}")
        while True:
            msg = await ws.recv()
            data = json.loads(msg)
            last_binance_price = float(data['p'])
            last_binance_ts = data['T']

async def sniffer_loop():
    print(f"[*] Starting Latency Sniffer Loop...")
    print(f"[*] Monitoring Pool: {PANCAKE_POOL}")
    
    while True:
        if last_binance_price == 0:
            await asyncio.sleep(1)
            continue
            
        try:
            # Get PCS Reserves
            reserves = pool_contract.functions.getReserves().call()
            # PCS V2 BNB/USDT: res0 = WBNB, res1 = USDT
            bnb_reserve = reserves[0] / 10**18
            usdt_reserve = reserves[1] / 10**18
            pcs_price = usdt_reserve / bnb_reserve
            
            now = time.time() * 1000
            diff = pcs_price - last_binance_price
            diff_pct = (abs(diff) / last_binance_price) * 100
            
            # Latency estimate (Block time vs Local time)
            # BSC block time roughly 3s.
            
            print(f"[{datetime.now().strftime('%H:%M:%S')}] CEX: ${last_binance_price:.2f} | DEX: ${pcs_price:.2f} | Gap: {diff_pct:.4f}%")
            
            if diff_pct > 0.05:
                print(f"!!! [OPPORTUNITY] Divergence detected: {diff_pct:.4f}% | Edge: ${abs(diff):.4f}")
            
            await asyncio.sleep(3) # Check roughly every block
        except Exception as e:
            print(f"[!] Error: {e}")
            await asyncio.sleep(1)

async def main():
    await asyncio.gather(
        binance_listener(),
        sniffer_loop()
    )

if __name__ == "__main__":
    asyncio.run(main())
