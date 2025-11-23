/**
 * Admin Principal Detection
 * Maps NNS Identity Anchors to their Principals
 */

// Known admin principals
// Brent Waters - NNS Anchor: 1250475 (Zotiak Creator)
const ADMIN_PRINCIPALS = [
  'zc4vp-ebbsd-fw6om-45yug-sg77w-p5xb6-qxn36-tthyg-d57cy-nm6ht-6qe', // Textual format
  '5f973801828ee4f308632c2e3d01b9b73e42ed88c54f1daeb48a7da8284a96f0', // Hex format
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
