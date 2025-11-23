/**
 * Admin Principal Detection
 * Maps NNS Identity Anchors to their Principals
 */

// Known admin principals
// NOTE: Add principals here after first login
const ADMIN_PRINCIPALS = [
  // Add Brent's principal for NNS 1250475 here after first login
  // Example: 'xxxxx-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx-xxx'
];

/**
 * Check if a principal is an admin
 * @param {string} principal - The principal string to check
 * @returns {boolean} - True if admin
 */
export const isAdminPrincipal = (principal) => {
  if (!principal) return false;

  const isAdmin = ADMIN_PRINCIPALS.includes(principal);

  if (isAdmin) {
    console.log(`🔐 Admin principal detected: ${principal}`);
  }

  return isAdmin;
};

/**
 * Add a principal to the admin list (for development)
 * @param {string} principal - Principal to add
 */
export const addAdminPrincipal = (principal) => {
  if (!ADMIN_PRINCIPALS.includes(principal)) {
    ADMIN_PRINCIPALS.push(principal);
    console.log(`✅ Added admin principal: ${principal}`);
    console.log('⚠️  Remember to add this to adminPrincipals.js permanently!');
  }
};

export default {
  isAdminPrincipal,
  addAdminPrincipal,
  ADMIN_PRINCIPALS
};
