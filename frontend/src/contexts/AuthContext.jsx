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
  const [authMethod, setAuthMethod] = useState(null); // 'ii' or 'email'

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
        setAuthMethod('ii'); // Assume II if already authenticated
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
          setAuthMethod('ii');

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

  // Email/Password Login (for Stripe users)
  const loginWithEmail = async (email, password) => {
    try {
      setIsLoading(true);

      // Call backend auth endpoint
      const response = await fetch(`${import.meta.env.VITE_BRIDGE_URL}/auth/login`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ email, password }),
      });

      if (!response.ok) {
        const error = await response.json();
        throw new Error(error.message || 'Login failed');
      }

      const data = await response.json();

      // Set auth state
      setIsAuthenticated(true);
      setPrincipal(data.principal);
      setAuthMethod('email');

      // Store session token
      localStorage.setItem('tia_session_token', data.token);
      localStorage.setItem('tia_principal', data.principal);

      console.log('✅ Email login successful');
      console.log('Principal:', data.principal);

      return data;
    } catch (error) {
      console.error('Email login failed:', error);
      throw error;
    } finally {
      setIsLoading(false);
    }
  };

  // Email/Password Signup
  const signupWithEmail = async (email, password, name) => {
    try {
      setIsLoading(true);

      const response = await fetch(`${import.meta.env.VITE_BRIDGE_URL}/auth/signup`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ email, password, name }),
      });

      if (!response.ok) {
        const error = await response.json();
        throw new Error(error.message || 'Signup failed');
      }

      const data = await response.json();

      // Automatically log in after signup
      setIsAuthenticated(true);
      setPrincipal(data.principal);
      setAuthMethod('email');

      localStorage.setItem('tia_session_token', data.token);
      localStorage.setItem('tia_principal', data.principal);

      console.log('✅ Email signup successful');
      console.log('Principal:', data.principal);

      return data;
    } catch (error) {
      console.error('Email signup failed:', error);
      throw error;
    } finally {
      setIsLoading(false);
    }
  };

  // Logout
  const logout = async () => {
    try {
      if (authMethod === 'ii' && authClient) {
        await authClient.logout();
      } else if (authMethod === 'email') {
        // Clear email session
        localStorage.removeItem('tia_session_token');
        localStorage.removeItem('tia_principal');
      }

      setIsAuthenticated(false);
      setIdentity(null);
      setPrincipal(null);
      setAuthMethod(null);

      console.log('✅ Logged out');
    } catch (error) {
      console.error('Logout failed:', error);
      throw error;
    }
  };

  // Check if email session is valid on load
  useEffect(() => {
    const checkEmailSession = async () => {
      const token = localStorage.getItem('tia_session_token');
      const storedPrincipal = localStorage.getItem('tia_principal');

      if (token && storedPrincipal && !isAuthenticated) {
        // Verify token with backend
        try {
          const response = await fetch(`${import.meta.env.VITE_BRIDGE_URL}/auth/verify`, {
            method: 'POST',
            headers: {
              'Content-Type': 'application/json',
              'Authorization': `Bearer ${token}`,
            },
          });

          if (response.ok) {
            setIsAuthenticated(true);
            setPrincipal(storedPrincipal);
            setAuthMethod('email');
          } else {
            // Token invalid, clear storage
            localStorage.removeItem('tia_session_token');
            localStorage.removeItem('tia_principal');
          }
        } catch (error) {
          console.error('Session verification failed:', error);
        }
      }
    };

    if (authClient && !isLoading) {
      checkEmailSession();
    }
  }, [authClient, isLoading]);

  const value = {
    isAuthenticated,
    principal,
    identity,
    authMethod,
    isLoading,
    loginWithII,
    loginWithEmail,
    signupWithEmail,
    logout,
  };

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
};
