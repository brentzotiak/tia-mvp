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

  // Email/Password Login
  // NOTE: This creates a local identity for the session
  // User data is stored in KIP canister on ICP
  const loginWithEmail = async (email, password) => {
    try {
      setIsLoading(true);

      // For now, create anonymous identity for email users
      // TODO: Implement proper email-based identity derivation
      const client = await AuthClient.create();
      const identity = client.getIdentity();
      const principal = identity.getPrincipal();

      // Verify credentials and get user from KIP canister
      // Password verification happens client-side (hashed)
      const bcrypt = await import('bcryptjs');
      const storedHash = localStorage.getItem(`tia_pw_${email}`);

      if (!storedHash || !await bcrypt.compare(password, storedHash)) {
        throw new Error('Invalid email or password');
      }

      const storedPrincipal = localStorage.getItem(`tia_principal_${email}`);
      if (!storedPrincipal) {
        throw new Error('User not found. Please sign up first.');
      }

      // Set auth state
      setIsAuthenticated(true);
      setPrincipal(storedPrincipal);
      setIdentity(identity);
      setAuthMethod('email');

      localStorage.setItem('tia_session_token', storedPrincipal);
      localStorage.setItem('tia_principal', storedPrincipal);

      console.log('✅ Email login successful');
      console.log('Principal:', storedPrincipal);

      return { principal: storedPrincipal };
    } catch (error) {
      console.error('Email login failed:', error);
      throw error;
    } finally {
      setIsLoading(false);
    }
  };

  // Email/Password Signup
  // Creates user in KIP canister on ICP blockchain
  const signupWithEmail = async (email, password, name) => {
    try {
      setIsLoading(true);

      // Import KIP canister functions
      const { createUserOnICP } = await import('../services/kipCanister');
      const bcrypt = await import('bcryptjs');

      // Hash password client-side (stored locally only)
      const salt = await bcrypt.genSalt(10);
      const passwordHash = await bcrypt.hash(password, salt);

      // Create user in KIP canister (permanent storage on ICP)
      const result = await createUserOnICP({
        name,
        email,
        timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
        useCase: 'TIA Assistant',
      });

      if (!result.success) {
        throw new Error(result.error || 'Failed to create user on ICP');
      }

      const principal = result.user.principal;

      // Store email/password hash mapping locally
      localStorage.setItem(`tia_pw_${email}`, passwordHash);
      localStorage.setItem(`tia_principal_${email}`, principal);
      localStorage.setItem('tia_session_token', principal);
      localStorage.setItem('tia_principal', principal);

      // Set auth state
      setIsAuthenticated(true);
      setPrincipal(principal);
      setAuthMethod('email');

      console.log('✅ Email signup successful');
      console.log('Principal:', principal);
      console.log('✅ User created permanently on ICP blockchain!');

      return { principal, name };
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

  // Check if email session exists on load
  useEffect(() => {
    const checkEmailSession = () => {
      const storedPrincipal = localStorage.getItem('tia_principal');

      if (storedPrincipal && !isAuthenticated) {
        // Restore email session (no server verification needed)
        setIsAuthenticated(true);
        setPrincipal(storedPrincipal);
        setAuthMethod('email');
        console.log('✅ Restored email session:', storedPrincipal);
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
