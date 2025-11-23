import React, { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useAuth } from '../contexts/AuthContext';
import { useUser } from '../contexts/UserContext';
import { FaFingerprint, FaRocket } from 'react-icons/fa';

const Signup = () => {
  const navigate = useNavigate();
  const { loginWithII, enterDemoMode, isLoading } = useAuth();
  const { createUser } = useUser();

  const [authMode, setAuthMode] = useState('choice'); // 'choice', 'profile'
  const [email, setEmail] = useState('');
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

  const handleDemoMode = () => {
    enterDemoMode();
    navigate('/app');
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
            <p className="text-sm text-gray-500 mt-1">Powered by ICP Blockchain</p>
          </div>

          <div className="space-y-4">
            {/* Internet Identity */}
            <button
              onClick={handleIISignup}
              disabled={isLoading}
              className="w-full flex items-center justify-center gap-3 bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700 text-white font-medium py-4 px-6 rounded-lg transition-all transform hover:scale-105 disabled:opacity-50"
            >
              <FaFingerprint className="text-2xl" />
              <span>Sign up with Internet Identity</span>
            </button>

            {/* Demo Mode */}
            <button
              onClick={handleDemoMode}
              disabled={isLoading}
              className="w-full flex items-center justify-center gap-3 bg-white border-2 border-purple-300 hover:border-purple-600 hover:bg-purple-50 text-gray-800 font-medium py-4 px-6 rounded-lg transition-all disabled:opacity-50"
            >
              <FaRocket className="text-xl text-purple-600" />
              <span>Try Demo (No Signup Required)</span>
            </button>
          </div>

          {/* Info Box */}
          <div className="mt-6 p-4 bg-purple-50 rounded-lg border border-purple-200">
            <p className="text-sm text-gray-700">
              <strong className="text-purple-700">What is Internet Identity?</strong><br />
              Your secure, blockchain-based account that works across all ICP apps. No passwords needed!
            </p>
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
};

export default Signup;
