# BILLING SYSTEM SPECIFICATIONS

**Version:** 1.0
**Created:** 2025-11-22

---

## OVERVIEW

Complete payment and token management system for TIA, supporting both ICP-native and traditional payment methods.

**Geo Restrictions:** Switzerland + USA only

---

## TOKEN ECONOMICS

### TIA Token

**Purpose:** Usage-based payment for TIA services

**Token Unit:**
- 1 TIA token ≈ 1 day of typical use
- Pricing TBD (market research needed)

**Consumption:**
- Text conversations: Low cost (base tier)
- Voice (standard): Included in base
- Voice (premium): Higher multiplier
- Video mode: Highest multiplier
- Image generation: Per image cost
- File processing: Based on size/complexity

---

## PAYMENT METHODS

### Option A: ICP Wallet (Plug)

**Target Users:** ICP-native users, crypto enthusiasts

**Flow:**
```
1. User clicks "Buy with ICP"
2. Connect Plug wallet popup
3. User approves wallet connection
4. Shows ICP → TIA conversion rate
5. User enters TIA amount to purchase
6. User approves transaction in Plug
7. ICP transferred to Zotiak treasury Principal
8. TIA tokens minted to user
9. Balance updated immediately
```

**Implementation:**
```javascript
// Frontend
import { StoicIdentity } from "ic-stoic-identity";
import { Principal } from "@dfinity/principal";

async function buyWithICP(tiaAmount) {
  // Step 1: Connect Plug wallet
  const connected = await window.ic.plug.requestConnect({
    whitelist: [TIA_TOKEN_CANISTER_ID],
  });

  if (!connected) throw new Error("Wallet connection failed");

  // Step 2: Get ICP balance
  const icpBalance = await window.ic.plug.requestBalance();
  console.log("ICP Balance:", icpBalance);

  // Step 3: Calculate cost
  const icpCost = await tiaTokenActor.get_icp_price(tiaAmount);

  if (icpBalance[0].amount < icpCost) {
    throw new Error("Insufficient ICP balance");
  }

  // Step 4: Request transfer
  const params = {
    to: ZOTIAK_TREASURY_PRINCIPAL,
    amount: icpCost,
  };

  const transferResult = await window.ic.plug.requestTransfer(params);

  if (transferResult) {
    // Step 5: Mint TIA tokens
    await tiaTokenActor.mint_tokens(userPrincipal, tiaAmount);

    // Step 6: Update user balance
    await kipWasmActor.add_tokens(userPrincipal, tiaAmount);

    showSuccess(`${tiaAmount} TIA tokens purchased!`);
  }
}
```

**Token Canister (ICRC-2):**
```rust
pub struct TIAToken {
    // ICRC-2 standard implementation
}

impl TIAToken {
    pub fn mint(&mut self, to: Principal, amount: u64) -> Result<(), String> {
        // Only treasury can mint
        // Mints new TIA tokens
    }

    pub fn burn(&mut self, from: Principal, amount: u64) -> Result<(), String> {
        // Consumes tokens (usage)
    }

    pub fn get_icp_price(&self, tia_amount: u64) -> u64 {
        // Returns ICP cost for given TIA amount
        // Dynamic pricing or fixed rate
    }
}
```

### Option B: Credit Card (Stripe)

**Target Users:** Traditional web users, non-crypto users

**Flow:**
```
1. User clicks "Buy with Card"
2. Redirect to Stripe checkout
3. User enters card details
4. Stripe processes payment (USD)
5. Payment success → Generate redemption code
6. Email code to user
7. User enters code in TIA
8. TIA tokens credited to account
```

**Implementation:**
```javascript
// Frontend
async function buyWithStripe(tiaAmount) {
  // Step 1: Create Stripe checkout session
  const session = await fetch('https://138.197.211.87:5000/stripe/create-checkout', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      principal: userPrincipal,
      tia_amount: tiaAmount,
      success_url: window.location.origin + '/payment-success',
      cancel_url: window.location.origin + '/payment-cancelled',
    })
  });

  const { checkout_url } = await session.json();

  // Step 2: Redirect to Stripe
  window.location.href = checkout_url;
}

// Backend (Digital Ocean Bridge)
app.post('/stripe/create-checkout', async (req, res) => {
  const { principal, tia_amount, success_url, cancel_url } = req.body;

  // Geo-restriction check
  const userCountry = getCountryFromIP(req.ip);
  if (!['US', 'CH'].includes(userCountry)) {
    return res.status(403).json({ error: "Service not available in your country" });
  }

  // Calculate USD price
  const usdPrice = tia_amount * TIA_USD_RATE; // e.g., $10 per TIA

  // Create Stripe checkout session
  const session = await stripe.checkout.sessions.create({
    payment_method_types: ['card'],
    line_items: [{
      price_data: {
        currency: 'usd',
        product_data: {
          name: `${tia_amount} TIA Tokens`,
          description: 'AI Executive Assistant Credits',
        },
        unit_amount: Math.round(usdPrice * 100), // Stripe uses cents
      },
      quantity: 1,
    }],
    mode: 'payment',
    success_url: success_url,
    cancel_url: cancel_url,
    metadata: {
      principal: principal,
      tia_amount: tia_amount.toString(),
    },
  });

  res.json({ checkout_url: session.url });
});
```

**Redemption Code System:**
```python
# Backend: After successful Stripe payment
import secrets
import hashlib

def generate_redemption_code():
    # Generate secure random code
    code = secrets.token_urlsafe(16)  # e.g., "vJQ2x8_mR4kP9sL1"
    return code

def store_redemption_code(code, tia_amount, principal):
    # Store in database
    code_hash = hashlib.sha256(code.encode()).hexdigest()
    redemption_codes[code_hash] = {
        'tia_amount': tia_amount,
        'principal': principal,
        'created_at': time.time(),
        'redeemed': False,
    }

# Stripe webhook
@app.post('/stripe/webhook')
def stripe_webhook():
    payload = request.data
    sig_header = request.headers.get('Stripe-Signature')

    # Verify webhook
    event = stripe.Webhook.construct_event(
        payload, sig_header, STRIPE_WEBHOOK_SECRET
    )

    if event['type'] == 'checkout.session.completed':
        session = event['data']['object']
        principal = session['metadata']['principal']
        tia_amount = int(session['metadata']['tia_amount'])

        # Generate redemption code
        code = generate_redemption_code()
        store_redemption_code(code, tia_amount, principal)

        # Email user
        send_email(
            to=session['customer_details']['email'],
            subject="Your TIA Tokens - Redemption Code",
            body=f"Your redemption code: {code}\n\nEnter this code in TIA to activate your {tia_amount} tokens."
        )

        # Log purchase for tax purposes
        log_purchase(principal, tia_amount, session['amount_total'] / 100, 'USD')
```

**Redemption in Frontend:**
```javascript
async function redeemCode(code) {
  const result = await fetch('https://138.197.211.87:5000/redeem-code', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      code: code,
      principal: userPrincipal,
    })
  });

  const { success, tia_amount } = await result.json();

  if (success) {
    // Credit tokens to user
    await kipWasmActor.add_tokens(userPrincipal, tia_amount);
    showSuccess(`${tia_amount} TIA tokens added!`);
  } else {
    showError("Invalid or already redeemed code");
  }
}
```

---

## AUTO-REFILL OPTION

**Feature:** Automatically purchase more tokens when balance drops

**User Settings:**
```javascript
// In settings panel
<div className="p-4 border rounded">
  <h3>Auto-Refill</h3>
  <label>
    <input
      type="checkbox"
      checked={autoRefillEnabled}
      onChange={(e) => setAutoRefillEnabled(e.target.checked)}
    />
    Enable auto-refill
  </label>

  {autoRefillEnabled && (
    <>
      <div>
        <label>When balance drops below:</label>
        <input
          type="number"
          value={autoRefillThreshold}
          onChange={(e) => setAutoRefillThreshold(e.target.value)}
        />
        tokens
      </div>
      <div>
        <label>Automatically buy:</label>
        <input
          type="number"
          value={autoRefillAmount}
          onChange={(e) => setAutoRefillAmount(e.target.value)}
        />
        tokens
      </div>
    </>
  )}
</div>
```

**Implementation:**
```javascript
// Check after every token deduction
async function deductTokens(amount) {
  await kipWasmActor.deduct_tokens(userPrincipal, amount);

  // Check balance
  const newBalance = await kipWasmActor.get_balance(userPrincipal);

  // Auto-refill check
  const settings = await kipWasmActor.get_user_settings(userPrincipal);

  if (settings.auto_refill_enabled && newBalance < settings.auto_refill_threshold) {
    // Trigger auto-purchase
    await buyWithStripe(settings.auto_refill_amount);
  }
}
```

**Note:** Auto-refill only works with Stripe (card on file). ICP wallet requires manual approval per transaction.

---

## TOKEN USAGE TRACKING

### Usage Log Structure

```rust
pub struct UsageLog {
    pub timestamp: u64,
    pub action_type: String,      // "chat", "voice_premium", "video", "image_gen"
    pub tokens_used: u64,
    pub details: String,           // "Claude API call" or "ElevenLabs voice"
}
```

### Cost Calculation

**Base Costs (Example - TBD):**
```javascript
const TOKEN_COSTS = {
  chat_message: 0.01,             // Base text chat
  voice_standard: 0.01,           // Edge TTS (free, so minimal cost)
  voice_premium: 0.05,            // ElevenLabs voice
  video_response: 0.20,           // ElevenLabs video
  image_generation: 0.10,         // DALL-E 3
  file_processing: 0.02,          // Per file analyzed
};
```

**Dynamic Calculation:**
```javascript
function calculateTokenCost(action, settings) {
  let cost = TOKEN_COSTS[action];

  // Premium multipliers
  if (settings.capabilities.realistic_voice) {
    cost *= 5;  // ElevenLabs vs Edge TTS
  }

  if (settings.capabilities.video_mode) {
    cost *= 20; // Video generation expensive
  }

  return cost;
}
```

---

## PURCHASE HISTORY

### Stored Data

```rust
pub struct Purchase {
    pub timestamp: u64,
    pub method: String,           // "ICP" or "Stripe"
    pub amount_paid: f64,         // ICP amount or USD amount
    pub currency: String,         // "ICP" or "USD"
    pub tia_tokens: u64,
    pub transaction_id: String,   // Stripe session ID or ICP transaction hash
    pub receipt_url: Option<String>,
}
```

### Display in Settings

```javascript
// Settings → Buy TIA → Purchase History tab
function PurchaseHistory() {
  const [purchases, setPurchases] = useState([]);

  useEffect(() => {
    async function loadHistory() {
      const history = await kipWasmActor.get_purchase_history(userPrincipal);
      setPurchases(history);
    }
    loadHistory();
  }, []);

  return (
    <div>
      <h3>Purchase History</h3>
      <table>
        <thead>
          <tr>
            <th>Date</th>
            <th>Method</th>
            <th>Amount</th>
            <th>TIA Tokens</th>
            <th>Receipt</th>
          </tr>
        </thead>
        <tbody>
          {purchases.map(p => (
            <tr key={p.transaction_id}>
              <td>{formatDate(p.timestamp)}</td>
              <td>{p.method}</td>
              <td>{p.amount_paid} {p.currency}</td>
              <td>{p.tia_tokens} TIA</td>
              <td>
                {p.receipt_url && (
                  <a href={p.receipt_url} target="_blank">Download</a>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
```

---

## TAX & LEGAL COMPLIANCE

### Purchase Logging

**Required Data (7 years retention):**
- User identifier (Principal or email)
- Purchase amount (USD or ICP)
- Timestamp
- Payment method
- Transaction ID

**Stored Separately:**
```python
# Backend: tax_logging.py
def log_purchase_for_tax(principal, amount_usd, timestamp, transaction_id):
    tax_log = {
        'principal_hash': hashlib.sha256(principal.encode()).hexdigest(),
        'amount_usd': amount_usd,
        'timestamp': timestamp,
        'transaction_id': transaction_id,
        'method': 'stripe',  # or 'icp'
    }

    # Append to tax log file
    with open('SYSTEM/TAX_LOGS/purchases.jsonl', 'a') as f:
        f.write(json.dumps(tax_log) + '\n')
```

### Geo-Restriction Enforcement

**Stripe Checkout:**
```javascript
// Stripe dashboard settings:
// - Block all countries except US, CH
// - Decline cards issued outside these countries
```

**Frontend Geo-Check:**
```javascript
// Before showing purchase options
async function checkGeoRestriction() {
  const response = await fetch('https://ipapi.co/json/');
  const location = await response.json();

  if (!['US', 'CH'].includes(location.country_code)) {
    return {
      allowed: false,
      message: "TIA is currently only available in the United States and Switzerland."
    };
  }

  return { allowed: true };
}
```

---

## BALANCE DISPLAY

### Real-Time Balance

```javascript
// Component: TokenBalance
function TokenBalance() {
  const { tokenBalance } = useContext(UserContext);
  const [usage, setUsage] = useState({});

  useEffect(() => {
    async function loadUsage() {
      const usageData = await kipWasmActor.get_usage_breakdown(userPrincipal);
      setUsage(usageData);
    }
    loadUsage();
  }, [tokenBalance]);

  return (
    <div className="p-4 bg-blue-100 rounded">
      <div className="text-2xl font-bold">{tokenBalance.toFixed(2)} TIA</div>
      <div className="text-sm text-gray-600">
        Avg daily usage: {usage.avg_daily || 0} tokens
      </div>
      <button
        onClick={() => navigate('/settings/buy-tia')}
        className="mt-2 px-4 py-2 bg-blue-500 text-white rounded"
      >
        Buy More
      </button>
    </div>
  );
}
```

### Usage Breakdown

```javascript
// Settings → Buy TIA → Usage tab
function UsageBreakdown() {
  const [breakdown, setBreakdown] = useState({});

  return (
    <div>
      <h3>Token Usage Breakdown</h3>
      <div>
        <div>Text Chat: {breakdown.chat || 0} tokens</div>
        <div>Standard Voice: {breakdown.voice_standard || 0} tokens</div>
        <div>Premium Voice: {breakdown.voice_premium || 0} tokens</div>
        <div>Video Responses: {breakdown.video || 0} tokens</div>
        <div>Image Generation: {breakdown.images || 0} tokens</div>
        <div>File Processing: {breakdown.files || 0} tokens</div>
      </div>
    </div>
  );
}
```

---

## PROMO CODES & CREDITS

### Admin Grant Tokens

**Use Cases:**
- Promotional credits
- Compensation for downtime
- Beta tester rewards
- Referral bonuses

**Implementation:**
```rust
// KIP WASM canister
pub fn admin_grant_tokens(
    caller: Principal,
    user_principal: Principal,
    amount: u64,
    reason: String
) -> Result<(), String> {
    if !is_admin(caller) {
        return Err("Unauthorized".to_string());
    }

    let mut user = get_user(user_principal)?;
    user.token_balance += amount;
    store_user(user);

    log_admin_action(caller, format!("Granted {} tokens to {} - Reason: {}", amount, user_principal, reason));

    Ok(())
}
```

---

## NEXT STEPS

1. Deploy TIA token canister (ICRC-2)
2. Set up Stripe account (business verification)
3. Configure Plug wallet integration
4. Implement redemption code system
5. Build purchase history tracking
6. Test geo-restrictions
7. Set up tax logging system

---

*Billing system ready for MVP launch!*
