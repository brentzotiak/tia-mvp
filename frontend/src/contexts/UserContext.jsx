import React, { createContext, useContext, useState, useEffect } from 'react';
import { useAuth } from './AuthContext';
import { kipWasmActor } from '../lib/canisters';
import { isAdminPrincipal } from '../lib/adminPrincipals';

const UserContext = createContext();

export const useUser = () => {
  const context = useContext(UserContext);
  if (!context) {
    throw new Error('useUser must be used within UserProvider');
  }
  return context;
};

export const UserProvider = ({ children }) => {
  const { isAuthenticated, principal, identity, authMethod } = useAuth();
  const [user, setUser] = useState(null);
  const [tokenBalance, setTokenBalance] = useState(0);
  const [enabledSkills, setEnabledSkills] = useState([]);
  const [isLoading, setIsLoading] = useState(false);
  const [isAdmin, setIsAdmin] = useState(false);

  // Load user data when authenticated
  useEffect(() => {
    if (isAuthenticated && principal) {
      loadUserData();
    } else {
      setUser(null);
      setTokenBalance(0);
      setEnabledSkills([]);
      setIsAdmin(false);
    }
  }, [isAuthenticated, principal, authMethod]);

  const loadUserData = async () => {
    try {
      setIsLoading(true);

      // Email auth users: Check KIP canister with their principal
      if (authMethod === 'email') {
        try {
          const { getUserFromICP, checkIsAdmin } = await import('../services/kipCanister');

          // Try to get user from KIP canister
          const userResult = await getUserFromICP(principal);

          if (userResult.success) {
            // User exists in KIP canister
            setUser(userResult.user);
            setTokenBalance(userResult.user.tokenBalance);
            setEnabledSkills(userResult.user.skillsEnabled);
            setIsAdmin(userResult.user.isAdmin);
            console.log('✅ Email user data loaded from KIP:', userResult.user);
          } else {
            // User not in KIP canister yet, check if they should be admin
            // First email user (email-user-0) is admin by default
            const isFirstUser = principal === 'email-user-0';
            setIsAdmin(isFirstUser);
            setTokenBalance(0);
            console.log('✅ Email user not in KIP yet, admin:', isFirstUser);
          }
        } catch (error) {
          console.error('Error loading email user data:', error);
          setIsAdmin(principal === 'email-user-0');
          setTokenBalance(0);
        }
      } else {
        // Internet Identity users: Use actor with identity
        const actor = await kipWasmActor(identity);

        // Fetch user data
        const userData = await actor.get_user(principal);

        if ('Ok' in userData) {
          const userInfo = userData.Ok;
          setUser(userInfo);
          setTokenBalance(Number(userInfo.token_balance));
          setEnabledSkills(userInfo.skills_enabled);
          setIsAdmin(userInfo.is_admin);

          console.log('✅ ICP user data loaded:', userInfo);
          console.log(`Principal: ${principal}, Admin: ${userInfo.is_admin}`);
        } else {
          // User doesn't exist yet, needs to be created
          console.log('User not found, needs to create profile');
          console.log(`📋 Principal for this NNS account: ${principal}`);
          console.log('NOTE: If this is the admin account (NNS 1250475), they will be set as admin when creating profile');
          setUser(null);
          setIsAdmin(false);
        }
      }
    } catch (error) {
      console.error('Failed to load user data:', error);
    } finally {
      setIsLoading(false);
    }
  };

  const createUser = async (profile) => {
    try {
      setIsLoading(true);

      const actor = await kipWasmActor(identity);

      // Check if this principal should be admin
      const shouldBeAdmin = isAdminPrincipal(principal);

      if (shouldBeAdmin) {
        console.log('🔐 Creating user as ADMIN (NNS 1250475)');
      }

      // Note: is_admin is set in the canister based on principal check
      const result = await actor.create_user(profile);

      if ('Ok' in result) {
        const userInfo = result.Ok;
        setUser(userInfo);
        setTokenBalance(Number(userInfo.token_balance));
        setEnabledSkills(userInfo.skills_enabled);
        setIsAdmin(userInfo.is_admin || shouldBeAdmin); // Frontend override if needed

        console.log('✅ User created:', userInfo);
        console.log(`Principal: ${principal}`);
        if (userInfo.is_admin || shouldBeAdmin) {
          console.log('🔐 ADMIN PRIVILEGES GRANTED - Scripture tab enabled');
        }
        return userInfo;
      } else {
        throw new Error(result.Err);
      }
    } catch (error) {
      console.error('Failed to create user:', error);
      throw error;
    } finally {
      setIsLoading(false);
    }
  };

  const updateProfile = async (profile) => {
    try {
      setIsLoading(true);

      const actor = await kipWasmActor(identity);

      const result = await actor.update_profile(profile);

      if ('Ok' in result) {
        const userInfo = result.Ok;
        setUser(userInfo);
        console.log('✅ Profile updated');
        return userInfo;
      } else {
        throw new Error(result.Err);
      }
    } catch (error) {
      console.error('Failed to update profile:', error);
      throw error;
    } finally {
      setIsLoading(false);
    }
  };

  const toggleSkill = async (skillId) => {
    try {
      const actor = await kipWasmActor(identity);

      const result = await actor.toggle_skill(skillId);

      if ('Ok' in result) {
        setEnabledSkills(result.Ok);
        console.log('✅ Skill toggled:', skillId);
        return result.Ok;
      } else {
        throw new Error(result.Err);
      }
    } catch (error) {
      console.error('Failed to toggle skill:', error);
      throw error;
    }
  };

  const updateCapabilities = async (capabilities) => {
    try {
      const actor = await kipWasmActor(identity);

      const result = await actor.update_capabilities(capabilities);

      if ('Ok' in result) {
        // Refresh user data
        await loadUserData();
        console.log('✅ Capabilities updated');
        return result.Ok;
      } else {
        throw new Error(result.Err);
      }
    } catch (error) {
      console.error('Failed to update capabilities:', error);
      throw error;
    }
  };

  const refreshBalance = async () => {
    try {
      const actor = await kipWasmActor(identity);

      const result = await actor.get_token_balance(principal);

      if ('Ok' in result) {
        setTokenBalance(Number(result.Ok));
        return Number(result.Ok);
      }
    } catch (error) {
      console.error('Failed to refresh balance:', error);
    }
  };

  const value = {
    user,
    tokenBalance,
    enabledSkills,
    isLoading,
    isAdmin,
    loadUserData,
    createUser,
    updateProfile,
    toggleSkill,
    updateCapabilities,
    refreshBalance,
  };

  return <UserContext.Provider value={value}>{children}</UserContext.Provider>;
};
