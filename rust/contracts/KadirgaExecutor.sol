// SPDX-License-Identifier: MIT
pragma solidity ^0.8.19;

/**
 * @title KadirgaExecutor
 * @dev KADIRGA-X Engine için Atomic Arbitraj Yürütücüsü.
 * Bu kontrat, tek bir blok içinde işlemlerin kârlı değilse "Revert" (İptal) edilmesini sağlar.
 */

interface IERC20 {
    function transfer(address to, uint256 amount) external returns (bool);
    function approve(address spender, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IPancakeRouter {
    function swapExactTokensForTokens(
        uint256 amountIn,
        uint256 amountOutMin,
        address[] calldata path,
        address to,
        uint256 deadline
    ) external returns (uint256[] memory amounts);
    
    function getAmountsOut(
        uint256 amountIn, 
        address[] calldata path
    ) external view returns (uint256[] memory amounts);
}

contract KadirgaExecutor {
    address public owner;
    
    // BSC Mainnet Adresleri (Referans)
    address constant WBNB  = 0xbb4CdB9CBd36B01bD1cBaEBF2De08d9173bc095c;
    address constant USDT  = 0x55d398326f99059fF775485246999027B3197955;
    address constant PCS_ROUTER = 0x10ED43C718714eb63d5aA57B78B54704E256024E;
    
    modifier onlyOwner() {
        require(msg.sender == owner, "Not owner");
        _;
    }
    
    constructor() {
        owner = msg.sender;
    }
    
    // --- 1. ANA ARBİTRAJ FONKSİYONU ---
    function executeArbitrage(
        address tokenIn,
        address tokenOut,
        uint256 amountIn,
        uint256 minProfit 
    ) external onlyOwner {
        uint256 balanceBefore = IERC20(tokenIn).balanceOf(address(this));
        require(balanceBefore >= amountIn, "Insufficient balance in contract");
        
        address[] memory path = new address[](2);
        path[0] = tokenIn;
        path[1] = tokenOut;
        
        address[] memory reversePath = new address[](2);
        reversePath[0] = tokenOut;
        reversePath[1] = tokenIn;

        // 1. Swap: In -> Out
        IERC20(tokenIn).approve(PCS_ROUTER, amountIn);
        uint256[] memory out1 = IPancakeRouter(PCS_ROUTER).swapExactTokensForTokens(
            amountIn,
            0, // Min out bot tarafında simüle edilecek
            path,
            address(this),
            block.timestamp + 60
        );
        
        // 2. Swap: Out -> In
        IERC20(tokenOut).approve(PCS_ROUTER, out1[1]);
        IPancakeRouter(PCS_ROUTER).swapExactTokensForTokens(
            out1[1],
            amountIn + minProfit, 
            reversePath,
            address(this),
            block.timestamp + 60
        );
        
        // Kâr Kontrolü: Eğer son bakiye baştakinden + minProfit değilse tüm TX iptal olur!
        uint256 balanceAfter = IERC20(tokenIn).balanceOf(address(this));
        require(balanceAfter >= balanceBefore + minProfit, "KADIRGA-X: NO_PROFIT_PROTECTION_TRIGGERED");
    }
    
    // --- 2. TRIANGLE ARBİTRAJ ---
    function executeTriangular(
        address[] calldata path, 
        uint256 amountIn,
        uint256 minAmountOut
    ) external onlyOwner {
        require(path[0] == path[path.length - 1], "Cycle must terminate at start token");
        uint256 balanceBefore = IERC20(path[0]).balanceOf(address(this));
        
        IERC20(path[0]).approve(PCS_ROUTER, amountIn);
        IPancakeRouter(PCS_ROUTER).swapExactTokensForTokens(
            amountIn,
            minAmountOut,
            path,
            address(this),
            block.timestamp + 60
        );
        
        require(IERC20(path[0]).balanceOf(address(this)) >= balanceBefore, "KADIRGA-X: TRIANGLE_LOSS_PROTECTION");
    }
    
    // --- 3. ACİL DURUM ---
    function withdraw(address token, uint256 amount) external onlyOwner {
        IERC20(token).transfer(owner, amount);
    }
    
    function withdrawBNB() external onlyOwner {
        payable(owner).transfer(address(this).balance);
    }
    
    receive() external payable {}
}
