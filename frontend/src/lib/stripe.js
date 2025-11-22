import { loadStripe } from '@stripe/stripe-js';

// Stripe publishable key
const STRIPE_PUBLISHABLE_KEY = 'pk_test_51SWLQnRaqBnUb0G8nwMysaUBUQhwyXqsYzbDXeadxgNnfBFe0PLpB7TTd98q6vDWb7ql2Qc6yKjODfU0wCb9yHVi00GvUb8N5r';

// Initialize Stripe
let stripePromise;
export const getStripe = () => {
  if (!stripePromise) {
    stripePromise = loadStripe(STRIPE_PUBLISHABLE_KEY);
  }
  return stripePromise;
};

// Token packages
export const TOKEN_PACKAGES = [
  {
    id: 'starter',
    name: 'Starter',
    tokens: 500,
    price: 5,
    priceId: 'price_1SWLpvRaqBnUb0G8O3gdFICu',
    popular: false,
  },
  {
    id: 'standard',
    name: 'Standard',
    tokens: 2000,
    price: 15,
    priceId: 'price_1SWLpvRaqBnUb0G8O3gdFICu',
    popular: true,
    discount: '33% more tokens',
  },
  {
    id: 'pro',
    name: 'Pro',
    tokens: 6000,
    price: 40,
    priceId: 'price_1SWLpvRaqBnUb0G8O3gdFICu',
    popular: false,
    discount: '50% more tokens',
  },
];

// Create checkout session
export const createCheckoutSession = async (packageId, principal) => {
  try {
    const package_ = TOKEN_PACKAGES.find(p => p.id === packageId);
    if (!package_) {
      throw new Error('Invalid package');
    }

    // Call backend to create checkout session
    const response = await fetch(`${import.meta.env.VITE_BRIDGE_URL}/stripe/create-checkout`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        priceId: package_.priceId,
        tokens: package_.tokens,
        principal: principal,
        successUrl: `${window.location.origin}/app?payment=success`,
        cancelUrl: `${window.location.origin}/app?payment=cancelled`,
      }),
    });

    if (!response.ok) {
      throw new Error('Failed to create checkout session');
    }

    const { sessionId } = await response.json();
    return sessionId;
  } catch (error) {
    console.error('Checkout session error:', error);
    throw error;
  }
};

// Redirect to Stripe Checkout
export const redirectToCheckout = async (packageId, principal) => {
  try {
    const stripe = await getStripe();
    const sessionId = await createCheckoutSession(packageId, principal);

    const { error } = await stripe.redirectToCheckout({ sessionId });

    if (error) {
      console.error('Stripe redirect error:', error);
      throw error;
    }
  } catch (error) {
    console.error('Redirect to checkout failed:', error);
    throw error;
  }
};
