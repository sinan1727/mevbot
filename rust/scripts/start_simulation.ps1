Write-Host "===========================================================" -ForegroundColor Cyan
Write-Host "⚔️  KADIRGA-X SIMULATION ENVIRONMENT INITIALIZING ⚔️" -ForegroundColor Yellow
Write-Host "===========================================================" -ForegroundColor Cyan
Write-Host "Target: BSC Mainnet (Chain ID 56)" -ForegroundColor Green
Write-Host "RPC Node: https://bsc-dataseed.binance.org/" -ForegroundColor Green
Write-Host "Local Accounts: 20 (Loaded with 100,000 Fake BNB each)" -ForegroundColor Green
Write-Host "Local Port: 8545" -ForegroundColor Green
Write-Host "===========================================================" -ForegroundColor Cyan
Write-Host "Spinning up the Matrix for Realistic Execution Dry-Runs..." -ForegroundColor Yellow

# Use anvil from Foundry to create the local fork
anvil --fork-url https://bsc-dataseed.binance.org/ --chain-id 56 --accounts 20 --balance 100000 --port 8545 --block-time 1
