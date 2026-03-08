const hre = require("hardhat");

async function main() {
    const [deployer] = await hre.ethers.getSigners();
    console.log("Deploying contracts with the account:", deployer.address);

    // Get the contract factory
    const KadirgaExecutor = await hre.ethers.getContractFactory("KadirgaExecutor");

    // Deploy the contract
    console.log("Deploying KadirgaExecutor...");
    const executor = await KadirgaExecutor.deploy();

    // Wait for the deployment to finish
    await executor.waitForDeployment();

    const address = await executor.getAddress();
    console.log("✅ KadirgaExecutor deployed to:", address);
}

main().catch((error) => {
    console.error(error);
    process.exitCode = 1;
});
