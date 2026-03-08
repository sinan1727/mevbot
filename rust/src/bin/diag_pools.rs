use ethers::prelude::*;
use std::str::FromStr;
use std::sync::Arc;

abigen!(
    PancakePair,
    r#"[
        function token0() external view returns (address)
        function token1() external view returns (address)
        function getReserves() external view returns (uint112 reserve0, uint112 reserve1, uint32 blockTimestampLast)
    ]"#,
);

abigen!(
    ERC20,
    r#"[
        function decimals() external view returns (uint8)
        function symbol() external view returns (string)
    ]"#,
);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rpc_url = "https://bsc-dataseed.binance.org/";
    let provider = Provider::<Http>::try_from(rpc_url)?;
    let client = Arc::new(provider);

    let pools = [
        ("BNB/USDT", "0x16b9a82891338f9bA80E2D6970FddA79D1eb0daE"),
        ("ETH/USDT", "0x7EFaEf62fDdCCa950418312c6C91Aef321375A00"),
        ("CAKE/USDT", "0x0eD7e52944161450477ee417DE9Cd3a859b14fD0"),
        ("SOL/USDT", "0x58F876857a02D6762E0101bb5C46A8c1ED44Dc16"),
        ("XRP/USDT", "0x74E4716E431f45807DCF19f284c7aA99F18a4fbc"),
    ];

    for (label, addr) in pools {
        println!("--- Analyzing {} ({}) ---", label, addr);
        let pair = PancakePair::new(H160::from_str(addr)?, client.clone());

        let t0_addr = pair.token_0().call().await?;
        let t1_addr = pair.token_1().call().await?;

        let t0 = ERC20::new(t0_addr, client.clone());
        let t1 = ERC20::new(t1_addr, client.clone());

        let s0 = t0.symbol().call().await?;
        let d0 = t0.decimals().call().await?;
        let s1 = t1.symbol().call().await?;
        let d1 = t1.decimals().call().await?;

        println!("  Token0: {} ({}) | Decimals: {}", s0, t0_addr, d0);
        println!("  Token1: {} ({}) | Decimals: {}", s1, t1_addr, d1);

        let res = pair.get_reserves().call().await?;
        println!("  Reserves: R0={}, R1={}", res.0, res.1);
    }

    Ok(())
}
