import React, { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useAuth } from '../contexts/AuthContext';
import { FaFingerprint, FaRocket } from 'react-icons/fa';

const Login = () => {
  const navigate = useNavigate();
  const { loginWithII, enterDemoMode, isLoading } = useAuth();
  const [error, setError] = useState('');

  const handleIILogin = async () => {
    try {
      setError('');
      await loginWithII();
      navigate('/app');
    } catch (err) {
      setError('Internet Identity login failed. Please try again.');
      console.error(err);
    }
  };

  const handleDemoMode = () => {
    enterDemoMode();
    navigate('/app');
  };

  return (
    <div className="min-h-screen flex items-center justify-center bg-gradient-to-br from-purple-600 via-pink-500 to-purple-700">
      <div className="bg-white rounded-2xl shadow-2xl p-8 w-full max-w-md">
        {/* Logo/Title */}
        <div className="text-center mb-8">
          <h1 className="text-4xl font-bold text-transparent bg-clip-text bg-gradient-to-r from-purple-600 to-pink-600">
            ✨💖 Tia
          </h1>
          <p className="text-gray-600 mt-2">Your AI Executive Assistant</p>
          <p className="text-sm text-gray-500 mt-1">Powered by ICP Blockchain</p>
        </div>

        {/* Auth Options */}
        <div className="space-y-4">
          {/* Internet Identity */}
          <button
            onClick={handleIILogin}
            disabled={isLoading}
            className="w-full flex items-center justify-center gap-3 bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700 text-white font-medium py-4 px-6 rounded-lg transition-all transform hover:scale-105 disabled:opacity-50 disabled:cursor-not-allowed"
          >
            <FaFingerprint className="text-2xl" />
            <span>Login with Internet Identity</span>
          </button>

          {/* Demo Mode */}
          <button
            onClick={handleDemoMode}
            disabled={isLoading}
            className="w-full flex items-center justify-center gap-3 bg-white border-2 border-purple-300 hover:border-purple-600 hover:bg-purple-50 text-gray-800 font-medium py-4 px-6 rounded-lg transition-all disabled:opacity-50 disabled:cursor-not-allowed"
          >
            <FaRocket className="text-xl text-purple-600" />
            <span>Try Demo (No Signup Required)</span>
          </button>
        </div>

        {/* Info Box */}
        <div className="mt-6 p-4 bg-purple-50 rounded-lg border border-purple-200">
          <p className="text-sm text-gray-700">
            <strong className="text-purple-700">New to Internet Identity?</strong><br />
            Try the demo first! Tia will guide you through setting up your NNS account and explain all the cool features.
          </p>
        </div>

        {/* Signup Link */}
        <div className="mt-6 text-center">
          <p className="text-gray-600">
            Don't have an account?{' '}
            <button
              onClick={() => navigate('/signup')}
              className="text-purple-600 hover:text-purple-700 font-medium"
            >
              Sign up
            </button>
          </p>
        </div>

        {error && (
          <div className="mt-4 p-3 bg-red-50 border border-red-200 rounded-lg text-red-600 text-sm">
            {error}
          </div>
        )}
      </div>
    </div>
  );
};

export default Login;
