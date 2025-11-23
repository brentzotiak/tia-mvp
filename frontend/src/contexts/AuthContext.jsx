import React, { createContext, useContext, useState, useEffect } from 'react';
import { AuthClient } from '@dfinity/auth-client';
import { Actor, HttpAgent } from '@dfinity/agent';

const AuthContext = createContext();

export const useAuth = () => {
  const context = useContext(AuthContext);
  if (!context) {
    throw new Error('useAuth must be used within AuthProvider');
  }
  return context;
};

export const AuthProvider = ({ children }) => {
  const [authClient, setAuthClient] = useState(null);
  const [isAuthenticated, setIsAuthenticated] = useState(false);
  const [principal, setPrincipal] = useState(null);
  const [identity, setIdentity] = useState(null);
  const [isLoading, setIsLoading] = useState(true);
  const [isDemoMode, setIsDemoMode] = useState(false);

  // Initialize auth client on mount
  useEffect(() => {
    initAuth();
  }, []);

  const initAuth = async () => {
    try {
      const client = await AuthClient.create();
      setAuthClient(client);

      const isAuth = await client.isAuthenticated();
      setIsAuthenticated(isAuth);

      if (isAuth) {
        const identity = client.getIdentity();
        const principal = identity.getPrincipal();

        setIdentity(identity);
        setPrincipal(principal.toString());
      }
    } catch (error) {
      console.error('Failed to initialize auth client:', error);
    } finally {
      setIsLoading(false);
    }
  };

  // Internet Identity Login
  const loginWithII = async () => {
    try {
      setIsLoading(true);

      const identityProvider = process.env.NODE_ENV === 'production'
        ? 'https://identity.ic0.app'
        : `http://localhost:4943?canisterId=${process.env.CANISTER_ID_INTERNET_IDENTITY || 'rdmx6-jaaaa-aaaaa-aaadq-cai'}`;

      await authClient.login({
        identityProvider,
        onSuccess: async () => {
          const identity = authClient.getIdentity();
          const principal = identity.getPrincipal();

          setIsAuthenticated(true);
          setIdentity(identity);
          setPrincipal(principal.toString());

          console.log('✅ Internet Identity login successful');
          console.log('Principal:', principal.toString());
        },
        onError: (error) => {
          console.error('Internet Identity login error:', error);
          throw error;
        },
      });
    } catch (error) {
      console.error('Login with II failed:', error);
      throw error;
    } finally {
      setIsLoading(false);
    }
  };

  // Demo Mode (no authentication required)
  const enterDemoMode = () => {
    setIsDemoMode(true);
    setIsAuthenticated(false);
    setPrincipal('demo-user');
    console.log('✅ Entered demo mode');
  };

  const exitDemoMode = () => {
    setIsDemoMode(false);
    setPrincipal(null);
    console.log('✅ Exited demo mode');
  };

  // Logout
  const logout = async () => {
    try {
      if (authClient && isAuthenticated) {
        await authClient.logout();
      }

      setIsAuthenticated(false);
      setIdentity(null);
      setPrincipal(null);
      setIsDemoMode(false);

      console.log('✅ Logged out');
    } catch (error) {
      console.error('Logout failed:', error);
      throw error;
    }
  };

  const value = {
    isAuthenticated,
    principal,
    identity,
    isLoading,
    isDemoMode,
    loginWithII,
    enterDemoMode,
    exitDemoMode,
    logout,
  };

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
};
