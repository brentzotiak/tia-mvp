import React, { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useAuth } from '../contexts/AuthContext';
import { useUser } from '../contexts/UserContext';
import { FaFingerprint, FaEnvelope } from 'react-icons/fa';

const Signup = () => {
  const navigate = useNavigate();
  const { loginWithII, signupWithEmail, isLoading } = useAuth();
  const { createUser } = useUser();

  const [authMode, setAuthMode] = useState('choice'); // 'choice', 'email', 'profile'
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [name, setName] = useState('');
  const [timezone, setTimezone] = useState('America/New_York');
  const [useCase, setUseCase] = useState('');
  const [error, setError] = useState('');

  const handleIISignup = async () => {
    try {
      setError('');
      await loginWithII();
      // After II login, show profile form
      setAuthMode('profile');
    } catch (err) {
      setError('Internet Identity signup failed. Please try again.');
      console.error(err);
    }
  };

  const handleEmailSignup = async (e) => {
    e.preventDefault();
    setError('');

    if (!email || !password || !confirmPassword || !name) {
      setError('Please fill in all fields');
      return;
    }

    if (password !== confirmPassword) {
      setError('Passwords do not match');
      return;
    }

    if (password.length < 8) {
      setError('Password must be at least 8 characters');
      return;
    }

    try {
      await signupWithEmail(email, password, name);
      // Email users are stored in backend, skip profile step
      navigate('/app');
    } catch (err) {
      setError(err.message || 'Signup failed. Please try again.');
      console.error(err);
    }
  };

  const handleCreateProfile = async (e) => {
    e.preventDefault();
    setError('');

    if (!name || !timezone || !useCase) {
      setError('Please fill in all fields');
      return;
    }

    try {
      const profile = {
        name,
        email: email ? [email] : [],
        timezone,
        use_case: useCase,
        created_at: BigInt(Date.now() * 1000000), // Convert to nanoseconds
      };

      await createUser(profile);
      navigate('/app');
    } catch (err) {
      setError(err.message || 'Failed to create profile. Please try again.');
      console.error(err);
    }
  };

  // Profile Form (shown after auth)
  if (authMode === 'profile') {
    return (
      <div className="min-h-screen flex items-center justify-center bg-gradient-to-br from-purple-600 via-pink-500 to-purple-700 p-4">
        <div className="bg-white rounded-2xl shadow-2xl p-8 w-full max-w-md">
          <div className="text-center mb-8">
            <h2 className="text-2xl font-bold text-gray-800">Complete Your Profile</h2>
            <p className="text-gray-600 mt-2">Tell us a bit about yourself</p>
          </div>

          <form onSubmit={handleCreateProfile} className="space-y-4">
            <div>
              <label className="block text-gray-700 font-medium mb-2">
                Name *
              </label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                className="input-field"
                placeholder="Your name"
                required
              />
            </div>

            <div>
              <label className="block text-gray-700 font-medium mb-2">
                Timezone *
              </label>
              <select
                value={timezone}
                onChange={(e) => setTimezone(e.target.value)}
                className="input-field"
                required
              >
                <option value="America/New_York">Eastern Time (ET)</option>
                <option value="America/Chicago">Central Time (CT)</option>
                <option value="America/Denver">Mountain Time (MT)</option>
                <option value="America/Los_Angeles">Pacific Time (PT)</option>
                <option value="Europe/Zurich">Switzerland (CET)</option>
              </select>
            </div>

            <div>
              <label className="block text-gray-700 font-medium mb-2">
                What will you use Tia for? *
              </label>
              <textarea
                value={useCase}
                onChange={(e) => setUseCase(e.target.value)}
                className="input-field"
                placeholder="e.g., Project management, daily tasks, research..."
                rows="3"
                required
              />
            </div>

            <button
              type="submit"
              disabled={isLoading}
              className="w-full bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700 text-white font-medium py-3 px-6 rounded-lg transition-all disabled:opacity-50"
            >
              {isLoading ? 'Creating Profile...' : 'Complete Setup'}
            </button>
          </form>

          {error && (
            <div className="mt-4 p-3 bg-red-50 border border-red-200 rounded-lg text-red-600 text-sm">
              {error}
            </div>
          )}
        </div>
      </div>
    );
  }

  // Choice Screen
  if (authMode === 'choice') {
    return (
      <div className="min-h-screen flex items-center justify-center bg-gradient-to-br from-purple-600 via-pink-500 to-purple-700">
        <div className="bg-white rounded-2xl shadow-2xl p-8 w-full max-w-md">
          <div className="text-center mb-8">
            <h1 className="text-4xl font-bold text-transparent bg-clip-text bg-gradient-to-r from-purple-600 to-pink-600">
              ✨💖 Tia
            </h1>
            <p className="text-gray-600 mt-2">Create Your Account</p>
          </div>

          <div className="space-y-4">
            <button
              onClick={handleIISignup}
              disabled={isLoading}
              className="w-full flex items-center justify-center gap-3 bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700 text-white font-medium py-4 px-6 rounded-lg transition-all transform hover:scale-105 disabled:opacity-50"
            >
              <FaFingerprint className="text-2xl" />
              <span>Sign up with Internet Identity</span>
            </button>

            <button
              onClick={() => setAuthMode('email')}
              disabled={isLoading}
              className="w-full flex items-center justify-center gap-3 bg-white border-2 border-gray-300 hover:border-purple-600 text-gray-800 font-medium py-4 px-6 rounded-lg transition-all disabled:opacity-50"
            >
              <FaEnvelope className="text-xl" />
              <span>Sign up with Email</span>
            </button>
          </div>

          <div className="mt-6 text-center">
            <p className="text-gray-600">
              Already have an account?{' '}
              <button
                onClick={() => navigate('/login')}
                className="text-purple-600 hover:text-purple-700 font-medium"
              >
                Login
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
  }

  // Email Signup Form
  if (authMode === 'email') {
    return (
      <div className="min-h-screen flex items-center justify-center bg-gradient-to-br from-purple-600 via-pink-500 to-purple-700">
        <div className="bg-white rounded-2xl shadow-2xl p-8 w-full max-w-md">
          <button
            onClick={() => setAuthMode('choice')}
            className="text-gray-600 hover:text-gray-800 mb-4 flex items-center gap-2"
          >
            ← Back
          </button>

          <div className="text-center mb-8">
            <h1 className="text-4xl font-bold text-transparent bg-clip-text bg-gradient-to-r from-purple-600 to-pink-600">
              ✨💖 Tia
            </h1>
            <p className="text-gray-600 mt-2">Sign up with Email</p>
          </div>

          <form onSubmit={handleEmailSignup} className="space-y-4">
            <div>
              <label className="block text-gray-700 font-medium mb-2">Name *</label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                className="input-field"
                placeholder="Your name"
                required
              />
            </div>

            <div>
              <label className="block text-gray-700 font-medium mb-2">Email *</label>
              <input
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                className="input-field"
                placeholder="you@example.com"
                required
              />
            </div>

            <div>
              <label className="block text-gray-700 font-medium mb-2">Password *</label>
              <input
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                className="input-field"
                placeholder="••••••••"
                required
              />
              <p className="text-xs text-gray-500 mt-1">Must be at least 8 characters</p>
            </div>

            <div>
              <label className="block text-gray-700 font-medium mb-2">Confirm Password *</label>
              <input
                type="password"
                value={confirmPassword}
                onChange={(e) => setConfirmPassword(e.target.value)}
                className="input-field"
                placeholder="••••••••"
                required
              />
            </div>

            <button
              type="submit"
              disabled={isLoading}
              className="w-full bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700 text-white font-medium py-3 px-6 rounded-lg transition-all disabled:opacity-50"
            >
              {isLoading ? 'Creating Account...' : 'Sign Up'}
            </button>
          </form>

          <div className="mt-6 text-center">
            <p className="text-gray-600">
              Already have an account?{' '}
              <button
                onClick={() => navigate('/login')}
                className="text-purple-600 hover:text-purple-700 font-medium"
              >
                Login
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
  }
};

export default Signup;
