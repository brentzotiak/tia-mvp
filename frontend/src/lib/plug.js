// Plug Wallet Integration for ICP Payments

// Token packages (ICP pricing)
export const ICP_TOKEN_PACKAGES = [
  {
    id: 'starter',
    name: 'Starter',
    tokens: 500,
    icpAmount: 0.5, // ~$5 worth of ICP
  },
  {
    id: 'standard',
    name: 'Standard',
    tokens: 2000,
    icpAmount: 1.5, // ~$15 worth of ICP
    discount: '33% more tokens',
  },
  {
    id: 'pro',
    name: 'Pro',
    tokens: 6000,
    icpAmount: 4.0, // ~$40 worth of ICP
    discount: '50% more tokens',
  },
];

// Check if Plug is installed
export const isPlugInstalled = () => {
  return window?.ic?.plug !== undefined;
};

// Connect to Plug Wallet
export const connectPlug = async () => {
  try {
    if (!isPlugInstalled()) {
      throw new Error('Plug wallet not installed');
    }

    const whitelist = [
      import.meta.env.VITE_CANISTER_ID_KIP_WASM,
      import.meta.env.VITE_CANISTER_ID_VECTOR_DB_MEMORY,
      import.meta.env.VITE_CANISTER_ID_VECTOR_DB_SKILLS,
    ].filter(Boolean);

    const connected = await window.ic.plug.requestConnect({
      whitelist,
      host: import.meta.env.NODE_ENV === 'production'
        ? 'https://ic0.app'
        : 'http://localhost:4943',
    });

    if (!connected) {
      throw new Error('User rejected connection');
    }

    return true;
  } catch (error) {
    console.error('Plug connection error:', error);
    throw error;
  }
};

// Get Plug principal
export const getPlugPrincipal = async () => {
  try {
    if (!isPlugInstalled()) {
      throw new Error('Plug wallet not installed');
    }

    const principal = await window.ic.plug.getPrincipal();
    return principal.toString();
  } catch (error) {
    console.error('Get principal error:', error);
    throw error;
  }
};

// Get ICP balance
export const getICPBalance = async () => {
  try {
    if (!isPlugInstalled()) {
      throw new Error('Plug wallet not installed');
    }

    const balance = await window.ic.plug.requestBalance();
    const icpBalance = balance.find(b => b.symbol === 'ICP');

    return icpBalance ? parseFloat(icpBalance.amount) : 0;
  } catch (error) {
    console.error('Get balance error:', error);
    return 0;
  }
};

// Purchase tokens with ICP
export const purchaseWithICP = async (packageId, principal) => {
  try {
    if (!isPlugInstalled()) {
      throw new Error('Plug wallet not installed. Please install Plug wallet extension.');
    }

    const package_ = ICP_TOKEN_PACKAGES.find(p => p.id === packageId);
    if (!package_) {
      throw new Error('Invalid package');
    }

    // Connect if not already connected
    const isConnected = await window.ic.plug.isConnected();
    if (!isConnected) {
      await connectPlug();
    }

    // Check balance
    const balance = await getICPBalance();
    if (balance < package_.icpAmount) {
      throw new Error(`Insufficient ICP balance. Need ${package_.icpAmount} ICP, have ${balance.toFixed(2)} ICP`);
    }

    // Call backend to process ICP payment
    const response = await fetch(`${import.meta.env.VITE_BRIDGE_URL}/icp/purchase-tokens`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        packageId: package_.id,
        tokens: package_.tokens,
        icpAmount: package_.icpAmount,
        principal: principal,
      }),
    });

    if (!response.ok) {
      const error = await response.json();
      throw new Error(error.message || 'Payment failed');
    }

    const result = await response.json();

    // Transfer ICP
    const transferResult = await window.ic.plug.requestTransfer({
      to: result.recipientAddress,
      amount: Math.floor(package_.icpAmount * 100000000), // Convert to e8s
      memo: BigInt(result.memo || 0),
    });

    if (transferResult.height) {
      // Payment successful
      return {
        success: true,
        tokens: package_.tokens,
        transactionId: transferResult.height,
      };
    } else {
      throw new Error('Transfer failed');
    }
  } catch (error) {
    console.error('ICP purchase error:', error);
    throw error;
  }
};
