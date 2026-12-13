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

      // Vite replaces `import.meta.env`, not `process.env` — the old check read
      // `undefined` in the browser and sent sign-in to localhost:4943, which is
      // no canister at all. Production goes to the real II, dev to the local one.
      const identityProvider = import.meta.env.DEV
        ? `http://localhost:4943?canisterId=${import.meta.env.VITE_CANISTER_ID_INTERNET_IDENTITY || 'rdmx6-jaaaa-aaaaa-aaadq-cai'}`
        : 'https://identity.ic0.app';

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
  // The login page advertises a demo, so it has to actually let you in: before
  // this, `ProtectedRoute` saw isAuthenticated false and bounced straight back to
  // the login page. Demo runs as the canister's anonymous caller — Tia answers,
  // pages can be read, and nothing is written to an account.
  const enterDemoMode = () => {
    setIsDemoMode(true);
    setIsAuthenticated(true);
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
