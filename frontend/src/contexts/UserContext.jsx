import React, { createContext, useContext, useState, useEffect } from 'react';
import { useAuth } from './AuthContext';
import { kipWasmActor } from '../lib/canisters';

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
      // Email users don't have ICP profiles yet (MVP limitation)
      if (authMethod === 'email') {
        // First email user is admin
        setIsAdmin(principal === 'email-user-0');
        setTokenBalance(0); // Email users start with 0 tokens
        console.log('✅ Email user loaded, admin:', principal === 'email-user-0');
      } else {
        loadUserData();
      }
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

      // Get actor with current identity
      const actor = await kipWasmActor(identity);

      // Fetch user data
      const userData = await actor.get_user(principal);

      if ('Ok' in userData) {
        const userInfo = userData.Ok;
        setUser(userInfo);
        setTokenBalance(Number(userInfo.token_balance));
        setEnabledSkills(userInfo.skills_enabled);
        setIsAdmin(userInfo.is_admin);

        console.log('✅ User data loaded:', userInfo);
      } else {
        // User doesn't exist yet, needs to be created
        console.log('User not found, needs to create profile');
        setUser(null);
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

      const result = await actor.create_user(profile);

      if ('Ok' in result) {
        const userInfo = result.Ok;
        setUser(userInfo);
        setTokenBalance(Number(userInfo.token_balance));
        setEnabledSkills(userInfo.skills_enabled);
        setIsAdmin(userInfo.is_admin);

        console.log('✅ User created:', userInfo);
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
