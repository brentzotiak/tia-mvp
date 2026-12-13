import React, { useEffect, useState } from 'react';
import { useAuth } from '../contexts/AuthContext';
import { useUser } from '../contexts/UserContext';
import { FaTimes, FaUser, FaDollarSign, FaBook, FaBrain, FaMicrophone, FaLink, FaFolderOpen, FaDatabase, FaUserCircle, FaCreditCard, FaWallet } from 'react-icons/fa';
import { TOKEN_PACKAGES, redirectToCheckout } from '../lib/stripe';
import { ICP_TOKEN_PACKAGES, purchaseWithICP, isPlugInstalled } from '../lib/plug';
import { getSkillsFromICP } from '../services/kipCanister';
import { VOICE_ENABLED, VOICE_OFF_NOTE } from '../config/features';

const Settings = ({ onClose }) => {
  const { principal } = useAuth();
  const { user, tokenBalance, enabledSkills, isAdmin, toggleSkill } = useUser();
  const [activeSection, setActiveSection] = useState('profile');
  const [paymentMethod, setPaymentMethod] = useState('stripe'); // 'stripe' or 'icp'
  const [isProcessingPayment, setIsProcessingPayment] = useState(false);
  const [paymentError, setPaymentError] = useState('');

  const sections = [
    { id: 'profile', name: '1. Profile', icon: FaUser },
    { id: 'tokens', name: '2. Buy Tia', icon: FaDollarSign },
    { id: 'tia-os', name: '3. Tia OS', icon: FaBook },
    { id: 'skills', name: '4. Skills', icon: FaBrain },
    { id: 'capabilities', name: '5. Capabilities', icon: FaMicrophone },
    { id: 'integrations', name: '6. Integrations', icon: FaLink },
    { id: 'local-access', name: '7. Local Access', icon: FaFolderOpen },
    { id: 'tia-memory', name: '8. Tia Memory', icon: FaDatabase },
    { id: 'account', name: '9. Account', icon: FaUserCircle },
  ];

  // The canister's registry is the source of truth: each row is a SKILL.md the
  // canister actually loads. The three placeholder skills below only show if the
  // registry cannot be read, so the tab never looks broken.
  const fallbackSkills = [
    { id: '3d-printing', name: '3D Printing', description: 'Knowledge about 3D printing techniques and troubleshooting' },
    { id: 'construction-pm', name: 'Construction PM', description: 'Construction project management best practices' },
    { id: 'laser-cutting', name: 'Laser Cutting', description: 'Laser cutting operations and design optimization' },
  ];
  const [registry, setRegistry] = useState(null);

  useEffect(() => {
    let live = true;
    getSkillsFromICP().then((res) => {
      if (!live) return;
      if (res.success && res.skills.length) {
        setRegistry(
          res.skills.map((s) => ({
            id: s.id,
            name: s.name,
            description: s.description,
            version: s.version,
            status: s.status,
          }))
        );
      } else {
        setRegistry(fallbackSkills);
      }
    });
    return () => {
      live = false;
    };
  }, []);

  const availableSkills = registry || [];

  const renderSection = () => {
    switch (activeSection) {
      case 'profile':
        return (
          <div>
            <h3 className="text-xl font-bold mb-4">Profile</h3>
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">Name</label>
                <input
                  type="text"
                  defaultValue={user?.profile?.name}
                  className="input-field"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">Email</label>
                <input
                  type="email"
                  defaultValue={user?.profile?.email?.[0] || ''}
                  className="input-field"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">Timezone</label>
                <select defaultValue={user?.profile?.timezone} className="input-field">
                  <option value="America/New_York">Eastern Time (ET)</option>
                  <option value="America/Chicago">Central Time (CT)</option>
                  <option value="America/Denver">Mountain Time (MT)</option>
                  <option value="America/Los_Angeles">Pacific Time (PT)</option>
                  <option value="Europe/Zurich">Switzerland (CET)</option>
                </select>
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">Use Case</label>
                <textarea
                  defaultValue={user?.profile?.use_case}
                  className="input-field"
                  rows="3"
                />
              </div>
              <button className="btn-primary">Save Changes</button>
            </div>
          </div>
        );

      case 'tokens':
        const handlePurchase = async (packageId) => {
          try {
            setPaymentError('');
            setIsProcessingPayment(true);

            if (paymentMethod === 'stripe') {
              await redirectToCheckout(packageId, principal);
            } else {
              const result = await purchaseWithICP(packageId, principal);
              if (result.success) {
                alert(`Successfully purchased ${result.tokens} tokens!`);
                // Refresh balance
                window.location.reload();
              }
            }
          } catch (error) {
            setPaymentError(error.message);
          } finally {
            setIsProcessingPayment(false);
          }
        };

        const packages = paymentMethod === 'stripe' ? TOKEN_PACKAGES : ICP_TOKEN_PACKAGES;

        return (
          <div>
            <h3 className="text-xl font-bold mb-4">Buy Tia Tokens</h3>

            {/* Current Balance */}
            <div className="card mb-6">
              <div className="text-center">
                <p className="text-gray-600 mb-2">Current Balance</p>
                <p className="text-4xl font-bold text-purple-600">{tokenBalance.toLocaleString()}</p>
                <p className="text-sm text-gray-500 mt-2">tokens</p>
              </div>
            </div>

            {/* Payment Method Selector */}
            <div className="flex gap-3 mb-6">
              <button
                onClick={() => setPaymentMethod('stripe')}
                className={`flex-1 flex items-center justify-center gap-2 py-3 px-4 rounded-lg font-medium transition-all ${
                  paymentMethod === 'stripe'
                    ? 'bg-purple-600 text-white'
                    : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
                }`}
              >
                <FaCreditCard />
                Credit Card
              </button>
              <button
                onClick={() => setPaymentMethod('icp')}
                className={`flex-1 flex items-center justify-center gap-2 py-3 px-4 rounded-lg font-medium transition-all ${
                  paymentMethod === 'icp'
                    ? 'bg-purple-600 text-white'
                    : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
                }`}
                disabled={!isPlugInstalled()}
                title={!isPlugInstalled() ? 'Plug Wallet not installed' : ''}
              >
                <FaWallet />
                ICP {!isPlugInstalled() && '(Install Plug)'}
              </button>
            </div>

            {/* Token Packages */}
            <div className="space-y-4">
              <h4 className="font-semibold">Choose a Package</h4>

              <div className="grid grid-cols-1 gap-4">
                {packages.map((pkg) => (
                  <div
                    key={pkg.id}
                    className={`border-2 rounded-lg p-6 transition-all cursor-pointer ${
                      pkg.popular
                        ? 'border-purple-600 bg-purple-50'
                        : 'border-gray-300 hover:border-purple-400'
                    }`}
                  >
                    <div className="flex items-center justify-between mb-3">
                      <div>
                        <h5 className="text-lg font-bold">{pkg.name}</h5>
                        {pkg.popular && (
                          <span className="text-xs bg-purple-600 text-white px-2 py-1 rounded mt-1 inline-block">
                            Most Popular
                          </span>
                        )}
                      </div>
                      <div className="text-right">
                        <p className="text-3xl font-bold text-purple-600">
                          {paymentMethod === 'stripe' ? `$${pkg.price}` : `${pkg.icpAmount} ICP`}
                        </p>
                        {pkg.discount && (
                          <p className="text-xs text-green-600 font-medium">{pkg.discount}</p>
                        )}
                      </div>
                    </div>

                    <div className="flex items-baseline gap-2 mb-4">
                      <p className="text-4xl font-bold">{pkg.tokens.toLocaleString()}</p>
                      <p className="text-gray-600">tokens</p>
                    </div>

                    <button
                      onClick={() => handlePurchase(pkg.id)}
                      disabled={isProcessingPayment}
                      className="w-full bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700 text-white font-medium py-3 px-6 rounded-lg transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                    >
                      {isProcessingPayment ? 'Processing...' : `Purchase ${pkg.name}`}
                    </button>
                  </div>
                ))}
              </div>

              {/* Payment Error */}
              {paymentError && (
                <div className="bg-red-50 border border-red-200 rounded-lg p-4">
                  <p className="text-red-600 text-sm">{paymentError}</p>
                </div>
              )}

              {/* Info */}
              <div className="bg-blue-50 border border-blue-200 rounded-lg p-4 mt-4">
                <p className="text-sm text-blue-800">
                  <strong>Secure Payment:</strong>{' '}
                  {paymentMethod === 'stripe'
                    ? 'Payments processed securely through Stripe. Your card information is never stored.'
                    : 'Payments processed through Plug Wallet. Transaction is recorded on the Internet Computer blockchain.'}
                </p>
              </div>
            </div>
          </div>
        );

      case 'tia-os':
        return (
          <div>
            <h3 className="text-xl font-bold mb-4">Tia OS</h3>
            <p className="text-gray-600 mb-6">
              Tia's core personality and behavioral patterns. Updates are automatic.
            </p>

            <div className="space-y-4">
              {/* Gospel */}
              <div className="card">
                <h4 className="font-bold text-lg mb-3 flex items-center gap-2">
                  📖 Gospel (Core Personality)
                </h4>
                <div className="space-y-2 text-sm">
                  <div className="flex justify-between">
                    <span className="text-gray-600">Version:</span>
                    <span className="font-semibold">v15</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">Last Updated:</span>
                    <span className="font-semibold">2025-11-20</span>
                  </div>
                </div>
              </div>

              {/* Scripture */}
              <div className="card">
                <h4 className="font-bold text-lg mb-3 flex items-center gap-2">
                  📜 Scripture (Active Improvements)
                </h4>
                <div className="space-y-2 text-sm">
                  <div className="flex justify-between">
                    <span className="text-gray-600">Version:</span>
                    <span className="font-semibold">v42</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-gray-600">Active Anchors:</span>
                    <span className="font-semibold">12</span>
                  </div>
                </div>
              </div>

              <div className="bg-blue-50 border border-blue-200 rounded-lg p-4">
                <p className="text-sm text-blue-800">
                  ℹ️ System updates are automatic. Your Tia is always up to date with the latest improvements!
                </p>
              </div>
            </div>
          </div>
        );

      case 'skills':
        return (
          <div>
            <h3 className="text-xl font-bold mb-4">Skills</h3>
            <p className="text-gray-600 mb-6">
              Enable domain-specific knowledge for Tia. Only enabled skills will be used in conversations.
            </p>

            <div className="space-y-4">
              {availableSkills.length === 0 && (
                <p className="text-sm text-gray-500">Loading the skill registry from the canister…</p>
              )}
              {availableSkills.map((skill) => (
                <div key={skill.id} className="card">
                  <div className="flex items-start justify-between">
                    <div className="flex-1">
                      <h4 className="font-bold text-lg">
                        {skill.name}
                        {skill.version ? <span className="ml-2 text-xs font-normal text-gray-400">v{skill.version}</span> : null}
                      </h4>
                      <p className="text-sm text-gray-600 mt-1">{skill.description}</p>
                    </div>
                    <label className="relative inline-flex items-center cursor-pointer ml-4">
                      <input
                        type="checkbox"
                        checked={enabledSkills.includes(skill.id)}
                        onChange={() => toggleSkill(skill.id)}
                        className="sr-only peer"
                      />
                      <div className="w-11 h-6 bg-gray-200 peer-focus:outline-none peer-focus:ring-4 peer-focus:ring-purple-300 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-purple-600"></div>
                    </label>
                  </div>
                </div>
              ))}
            </div>
          </div>
        );

      case 'capabilities':
        return (
          <div>
            <h3 className="text-xl font-bold mb-4">Capabilities</h3>
            <p className="text-gray-600 mb-6">
              Enable or disable Tia's capabilities. Premium features may require additional tokens.
            </p>

            {!VOICE_ENABLED && (
              <div className="card mb-4 bg-amber-50 border border-amber-200">
                <p className="text-sm text-amber-800">{VOICE_OFF_NOTE}</p>
              </div>
            )}

            <div className={VOICE_ENABLED ? 'space-y-4' : 'space-y-4 opacity-50 pointer-events-none'}>
              <div className="card flex items-center justify-between">
                <div>
                  <h4 className="font-bold">Voice Input</h4>
                  <p className="text-sm text-gray-600">Speak to Tia (Whisper STT)</p>
                </div>
                <label className="relative inline-flex items-center cursor-pointer">
                  <input type="checkbox" defaultChecked className="sr-only peer" />
                  <div className="w-11 h-6 bg-gray-200 peer-focus:outline-none peer-focus:ring-4 peer-focus:ring-purple-300 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-purple-600"></div>
                </label>
              </div>

              <div className="card flex items-center justify-between">
                <div>
                  <h4 className="font-bold">Voice Output (Standard)</h4>
                  <p className="text-sm text-gray-600">Free Edge TTS voice</p>
                </div>
                <label className="relative inline-flex items-center cursor-pointer">
                  <input type="checkbox" defaultChecked className="sr-only peer" />
                  <div className="w-11 h-6 bg-gray-200 peer-focus:outline-none peer-focus:ring-4 peer-focus:ring-purple-300 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-purple-600"></div>
                </label>
              </div>

              <div className="card flex items-center justify-between">
                <div>
                  <h4 className="font-bold">Premium Voice (ElevenLabs)</h4>
                  <p className="text-sm text-gray-600">Realistic voice (~300 tokens/1K chars)</p>
                </div>
                <label className="relative inline-flex items-center cursor-pointer">
                  <input type="checkbox" className="sr-only peer" />
                  <div className="w-11 h-6 bg-gray-200 peer-focus:outline-none peer-focus:ring-4 peer-focus:ring-purple-300 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-purple-600"></div>
                </label>
              </div>
            </div>
          </div>
        );

      case 'integrations':
        return (
          <div>
            <h3 className="text-xl font-bold mb-4">Integrations</h3>
            <p className="text-gray-600 mb-6">
              Connect Tia to your favorite services.
            </p>

            <div className="space-y-4">
              <div className="card">
                <h4 className="font-bold mb-2">Gmail</h4>
                <p className="text-sm text-gray-600 mb-3">Access and manage your emails</p>
                <button className="btn-primary">Connect Gmail</button>
              </div>

              <div className="card">
                <h4 className="font-bold mb-2">Google Drive</h4>
                <p className="text-sm text-gray-600 mb-3">Access files and documents</p>
                <button className="btn-primary">Connect Drive</button>
              </div>

              <div className="card">
                <h4 className="font-bold mb-2">Calendar</h4>
                <p className="text-sm text-gray-600 mb-3">Manage your schedule</p>
                <button className="btn-primary">Connect Calendar</button>
              </div>
            </div>
          </div>
        );

      case 'local-access':
        return (
          <div>
            <h3 className="text-xl font-bold mb-4">Local Access</h3>
            <p className="text-gray-600 mb-6">
              Grant Tia access to local folders and programs.
            </p>

            <div className="space-y-6">
              <div>
                <h4 className="font-semibold mb-3">Folder Access</h4>
                <button className="btn-primary">Add Folder</button>
                <p className="text-sm text-gray-500 mt-2">No folders granted yet</p>
              </div>

              <div>
                <h4 className="font-semibold mb-3">Program Access</h4>
                <button className="btn-primary">Add Program</button>
                <p className="text-sm text-gray-500 mt-2">No programs granted yet</p>
              </div>
            </div>
          </div>
        );

      case 'tia-memory':
        return (
          <div>
            <h3 className="text-xl font-bold mb-4">Tia Memory</h3>
            <p className="text-gray-600 mb-6">
              Manage Tia's memory of your conversations and context.
            </p>

            <div className="card mb-6">
              <h4 className="font-bold mb-3">Memory Usage</h4>
              <div className="space-y-2 text-sm">
                <div className="flex justify-between">
                  <span className="text-gray-600">Stored Memories:</span>
                  <span className="font-semibold">127</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-600">Storage Used:</span>
                  <span className="font-semibold">2.4 MB</span>
                </div>
              </div>
            </div>

            <div className="space-y-4">
              <button className="btn-secondary w-full">View All Memories</button>
              <button className="bg-red-600 hover:bg-red-700 text-white font-medium py-2 px-4 rounded-lg w-full transition-colors">
                Clear All Memories
              </button>
              <p className="text-sm text-gray-500 text-center">
                Clearing memories will reset Tia's context about you
              </p>
            </div>
          </div>
        );

      case 'account':
        return (
          <div>
            <h3 className="text-xl font-bold mb-4">Account</h3>

            <div className="space-y-6">
              <div>
                <h4 className="font-semibold mb-3">Export Data</h4>
                <p className="text-sm text-gray-600 mb-3">
                  Download all your data including conversations and settings
                </p>
                <button className="btn-secondary">Request Data Export</button>
              </div>

              <div className="border-t border-gray-200 pt-6">
                <h4 className="font-semibold mb-3 text-red-600">Danger Zone</h4>
                <button className="bg-red-600 hover:bg-red-700 text-white font-medium py-2 px-4 rounded-lg transition-colors">
                  Delete Account
                </button>
                <p className="text-sm text-gray-500 mt-2">
                  This action cannot be undone
                </p>
              </div>
            </div>
          </div>
        );

      default:
        return null;
    }
  };

  return (
    <div className="h-full flex flex-col">
      {/* Header */}
      <div className="flex items-center justify-between p-6 border-b border-gray-200">
        <h2 className="text-2xl font-bold">⚙️ Settings</h2>
        <button
          onClick={onClose}
          className="p-2 hover:bg-gray-100 rounded-lg transition-colors"
        >
          <FaTimes className="text-xl" />
        </button>
      </div>

      {/* Content */}
      <div className="flex-1 flex overflow-hidden">
        {/* Sidebar */}
        <div className="w-64 border-r border-gray-200 overflow-y-auto">
          <nav className="p-4 space-y-1">
            {sections.map((section) => {
              const Icon = section.icon;
              return (
                <button
                  key={section.id}
                  onClick={() => setActiveSection(section.id)}
                  className={`w-full flex items-center gap-3 px-4 py-3 rounded-lg text-left transition-all ${
                    activeSection === section.id
                      ? 'bg-purple-100 text-purple-700 font-medium'
                      : 'text-gray-700 hover:bg-gray-100'
                  }`}
                >
                  <Icon className="text-lg" />
                  <span className="text-sm">{section.name}</span>
                </button>
              );
            })}
          </nav>
        </div>

        {/* Main Content */}
        <div className="flex-1 overflow-y-auto p-6">
          {renderSection()}
        </div>
      </div>
    </div>
  );
};

export default Settings;
