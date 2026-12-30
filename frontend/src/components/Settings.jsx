import React, { useEffect, useState } from 'react';
import { useAuth } from '../contexts/AuthContext';
import { useUser } from '../contexts/UserContext';
import { FaTimes, FaUser, FaDollarSign, FaBook, FaBrain, FaMicrophone, FaLink, FaFolderOpen, FaDatabase, FaUserCircle, FaCreditCard, FaWallet, FaRobot } from 'react-icons/fa';
import { TOKEN_PACKAGES, redirectToCheckout } from '../lib/stripe';
import { ICP_TOKEN_PACKAGES, purchaseWithICP, isPlugInstalled } from '../lib/plug';
import { getSkillsFromICP } from '../services/kipCanister';
import { myApps, connectApp, disconnectApp, memoryStats, memoryDetail, clearMemories, brainStatus, setBrainConfig } from '../services/tia';
import { VOICE_ENABLED, VOICE_OFF_NOTE } from '../config/features';
import { profileFromForm, timezoneChoices } from '../lib/profileForm';

// Folder handles for Local Access. File System Access handles cannot be stored in
// localStorage (they are not cloneable into a string), so they live in IndexedDB.
function idbOpen() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open('tia-local-access', 1);
    req.onupgradeneeded = () => req.result.createObjectStore('handles');
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function idbPut(key, value) {
  const db = await idbOpen();
  return new Promise((resolve, reject) => {
    const tx = db.transaction('handles', 'readwrite');
    tx.objectStore('handles').put(value, key);
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
  });
}

async function idbAll() {
  const db = await idbOpen();
  return new Promise((resolve, reject) => {
    const tx = db.transaction('handles', 'readonly');
    const store = tx.objectStore('handles');
    const req = store.getAll();
    const keys = store.getAllKeys();
    tx.oncomplete = () => resolve((keys.result || []).map((k, i) => ({ key: k, handle: req.result[i] })));
    tx.onerror = () => reject(tx.error);
  });
}

async function idbDelete(key) {
  const db = await idbOpen();
  return new Promise((resolve, reject) => {
    const tx = db.transaction('handles', 'readwrite');
    tx.objectStore('handles').delete(key);
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
  });
}

const Settings = ({ onClose }) => {
  const { principal, identity } = useAuth();
  const { user, tokenBalance, enabledSkills, isAdmin, toggleSkill, updateProfile } = useUser();
  const [activeSection, setActiveSection] = useState('profile');
  const [profileNote, setProfileNote] = useState('');
  const [profileSaving, setProfileSaving] = useState(false);
  const [paymentMethod, setPaymentMethod] = useState('stripe'); // 'stripe' or 'icp'
  const [isProcessingPayment, setIsProcessingPayment] = useState(false);
  const [paymentError, setPaymentError] = useState('');

  // Integrations: the real connection state, from the same app table the browser
  // tab uses. Local Access: real directory handles. Tia Memory: real counts.
  const [apps, setApps] = useState([]);
  const [appToken, setAppToken] = useState({});
  const [appNote, setAppNote] = useState('');
  const [folders, setFolders] = useState([]);
  const [localNote, setLocalNote] = useState('');
  const [memory, setMemory] = useState(null);
  const [memoryRows, setMemoryRows] = useState(null);
  const [memoryNote, setMemoryNote] = useState('');
  // The brain seam: provider config (admin) and the visible spend cap.
  const [brain, setBrain] = useState(null);
  const [brainNote, setBrainNote] = useState('');
  const [brainForm, setBrainForm] = useState({
    provider: 'openrouter',
    baseUrl: '',
    model: '',
    apiKey: '',
    keyMode: 'keep',
    maxTokens: '',
    dailyTokens: '',
    timeoutMs: '',
    tyCanister: '',
  });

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
    { id: 'brain', name: '10. Brain', icon: FaRobot },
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

  useEffect(() => {
    if (!identity) return;
    myApps(identity)
      .then((rows) => setApps(rows))
      .catch((e) => setAppNote(`Could not read your connections: ${e.message}`));
  }, [identity]);

  useEffect(() => {
    if (activeSection !== 'local-access') return;
    idbAll()
      .then((rows) => setFolders(rows))
      .catch(() => setFolders([]));
  }, [activeSection]);

  useEffect(() => {
    if (activeSection !== 'brain' || !identity) return;
    let live = true;
    brainStatus(identity)
      .then((status) => {
        if (!live) return;
        setBrain(status);
        setBrainNote('');
        setBrainForm((prev) => ({
          ...prev,
          provider: status.provider || 'openrouter',
          baseUrl: status.base_url || '',
          model: status.model || '',
          apiKey: '',
          keyMode: 'keep',
          maxTokens: String(status.max_tokens ?? ''),
          dailyTokens: String(status.daily_tokens_per_user ?? ''),
          timeoutMs: String(status.timeout_ms ?? ''),
          tyCanister: status.ty_canister?.[0] || '',
        }));
      })
      .catch((e) => setBrainNote(`Could not read the brain settings: ${e.message}`));
    return () => {
      live = false;
    };
  }, [activeSection, identity]);

  useEffect(() => {
    if (activeSection !== 'tia-memory' || !identity) return;
    memoryStats(identity)
      .then((stats) =>
        setMemory({
          turns: Number(stats.turns),
          characters: Number(stats.characters),
          digest: Number(stats.digest_lines),
          proposals: Number(stats.proposals),
          cap: Number(stats.short_term_cap),
        })
      )
      .catch((e) => setMemoryNote(`Could not read her memory counts: ${e.message}`));
  }, [activeSection, identity]);

  const connectService = async (service) => {
    const token = (appToken[service] || '').trim();
    if (token.length < 8) {
      setAppNote('Paste the service token first — OAuth client ids are not configured yet, so a token is the only path in.');
      return;
    }
    try {
      const message = await connectApp(identity, service, token);
      setAppNote(message);
      setAppToken((prev) => ({ ...prev, [service]: '' }));
      setApps(await myApps(identity));
    } catch (e) {
      setAppNote(`Could not connect ${service}: ${e.message}`);
    }
  };

  const disconnectService = async (service) => {
    try {
      await disconnectApp(identity, service);
      setAppNote(`${service} disconnected.`);
      setApps(await myApps(identity));
    } catch (e) {
      setAppNote(`Could not disconnect ${service}: ${e.message}`);
    }
  };

  const addFolder = async () => {
    if (!window.showDirectoryPicker) {
      setLocalNote('This browser cannot grant a folder (the File System Access API is Chrome and Edge only).');
      return;
    }
    try {
      const handle = await window.showDirectoryPicker({ mode: 'read' });
      await idbPut(`folder:${handle.name}`, handle);
      setFolders(await idbAll());
      setLocalNote(`“${handle.name}” is granted — Tia can see the files you open from it, and nothing outside it.`);
    } catch (e) {
      setLocalNote(e.name === 'AbortError' ? 'No folder chosen.' : `Could not grant that folder: ${e.message}`);
    }
  };

  const removeFolder = async (key) => {
    await idbDelete(key);
    setFolders(await idbAll());
  };

  const showMemories = async () => {
    try {
      const detail = await memoryDetail(identity);
      setMemoryRows(detail);
    } catch (e) {
      setMemoryNote(`Could not load them: ${e.message}`);
    }
  };

  const wipeMemories = async () => {
    if (!window.confirm('Clear the short-term context Tia carries for you? The archive in USER_DB stays.')) return;
    try {
      const cleared = await clearMemories(identity);
      setMemoryRows(null);
      setMemoryNote(`Cleared ${Number(cleared)} turns of context.`);
      const stats = await memoryStats(identity);
      setMemory({ turns: Number(stats.turns), characters: Number(stats.characters), digest: Number(stats.digest_lines), proposals: Number(stats.proposals), cap: Number(stats.short_term_cap) });
    } catch (e) {
      setMemoryNote(`Could not clear them: ${e.message}`);
    }
  };

  const saveProfile = async (event) => {
    event.preventDefault();
    setProfileNote('');
    if (!user) {
      setProfileNote('Sign in to save your profile.');
      return;
    }
    setProfileSaving(true);
    try {
      await updateProfile(profileFromForm(event.currentTarget, user.profile?.created_at));
      setProfileNote('Saved.');
    } catch (e) {
      setProfileNote(e.message || 'Could not save the profile.');
    } finally {
      setProfileSaving(false);
    }
  };

  const saveBrain = async () => {
    setBrainNote('');
    try {
      const saved = await setBrainConfig(identity, brainForm);
      setBrain(saved);
      setBrainForm((prev) => ({ ...prev, apiKey: '', keyMode: 'keep' }));
      setBrainNote('Saved. New turns that need a model use this provider now.');
    } catch (e) {
      setBrainNote(`Could not save: ${e.message}`);
    }
  };

  const clearBrainKey = async () => {
    setBrainNote('');
    try {
      const saved = await setBrainConfig(identity, { ...brainForm, keyMode: 'clear', apiKey: '' });
      setBrain(saved);
      setBrainNote('Key cleared. With no key set, Tia answers from her rules exactly as she did before.');
    } catch (e) {
      setBrainNote(`Could not clear the key: ${e.message}`);
    }
  };

  const renderSection = () => {
    switch (activeSection) {
      case 'profile':
        return (
          <div>
            <h3 className="text-xl font-bold mb-4">Profile</h3>
            <form className="space-y-4" onSubmit={saveProfile}>
              {/* Who the canister thinks you are. Needed the moment an
                  Internet Identity is replaced or a second admin is added: the
                  principal is the only name the chain knows, and it used to be
                  visible on no screen at all. */}
              <div className="rounded-lg border bg-gray-50 p-3">
                <div className="flex items-center justify-between mb-1">
                  <span className="text-sm font-medium text-gray-700">Signed in as</span>
                  <span
                    className={`text-xs px-2 py-0.5 rounded-full ${
                      isAdmin ? 'bg-purple-100 text-purple-800' : 'bg-gray-200 text-gray-700'
                    }`}
                  >
                    {isAdmin ? 'Admin' : 'User'}
                  </span>
                </div>
                <code className="block text-xs break-all text-gray-600">
                  {principal || 'not signed in'}
                </code>
                {principal ? (
                  <button
                    type="button"
                    onClick={() => navigator.clipboard?.writeText(principal)}
                    className="mt-2 text-xs text-purple-700 hover:underline"
                  >
                    Copy principal
                  </button>
                ) : null}
                <p className="text-xs text-gray-500 mt-2">
                  {isAdmin
                    ? 'This account can change the Gospel, manage users and add admins.'
                    : 'Send this principal to Spark or Brent to be made an admin.'}
                </p>
              </div>

              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">Name</label>
                <input
                  type="text"
                  name="name"
                  defaultValue={user?.profile?.name}
                  className="input-field"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">Email</label>
                <input
                  type="email"
                  name="email"
                  defaultValue={user?.profile?.email?.[0] || ''}
                  className="input-field"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">Timezone</label>
                <select name="timezone" defaultValue={user?.profile?.timezone} className="input-field">
                  {timezoneChoices(user?.profile?.timezone).map((row) => (
                    <option key={row.value} value={row.value}>{row.label}</option>
                  ))}
                </select>
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">Use Case</label>
                <textarea
                  name="use_case"
                  defaultValue={user?.profile?.use_case}
                  className="input-field"
                  rows="3"
                />
              </div>
              {profileNote ? (
                <div className={`text-sm rounded p-3 ${
                  profileNote === 'Saved.'
                    ? 'bg-green-50 border border-green-200 text-green-800'
                    : 'bg-red-50 border border-red-200 text-red-700'
                }`}>
                  {profileNote}
                </div>
              ) : null}
              <button type="submit" className="btn-primary" disabled={profileSaving}>
                {profileSaving ? 'Saving…' : 'Save Changes'}
              </button>
            </form>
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
            <h3 className="text-xl font-bold mb-2">Integrations</h3>
            <p className="text-gray-600 mb-4 text-sm">
              These are the services Tia can work through an API. Each row is live from the canister — connected or not,
              and what it still needs. OAuth client ids are not configured yet, so connecting takes an access token.
            </p>
            {appNote && <div className="mb-4 text-sm bg-blue-50 border border-blue-200 text-blue-800 rounded p-3">{appNote}</div>}
            <div className="space-y-3">
              {apps.map((app) => (
                <div key={app.service} className="card">
                  <div className="flex items-start justify-between gap-3">
                    <div className="flex-1">
                      <h4 className="font-bold flex items-center gap-2">
                        {app.label}
                        <span className={`text-[10px] px-2 py-0.5 rounded ${app.connected ? 'bg-green-100 text-green-800' : 'bg-gray-100 text-gray-600'}`}>
                          {app.connected ? 'connected' : 'not connected'}
                        </span>
                      </h4>
                      <p className="text-xs text-gray-500 mt-1">Needs: {app.needs}</p>
                      {!app.connected && (
                        <div className="flex gap-2 mt-2">
                          <input
                            type="password"
                            value={appToken[app.service] || ''}
                            onChange={(e) => setAppToken((prev) => ({ ...prev, [app.service]: e.target.value }))}
                            placeholder="access token"
                            className="input-field text-sm flex-1"
                          />
                          <button onClick={() => connectService(app.service)} className="btn-primary text-sm">Connect</button>
                        </div>
                      )}
                    </div>
                    {app.connected && (
                      <button onClick={() => disconnectService(app.service)} className="text-sm text-red-600 hover:underline">
                        Disconnect
                      </button>
                    )}
                  </div>
                </div>
              ))}
              {!apps.length && <p className="text-sm text-gray-500">Loading the app list…</p>}
            </div>
          </div>
        );

      case 'local-access':
        return (
          <div>
            <h3 className="text-xl font-bold mb-2">Local Access</h3>
            <p className="text-gray-600 mb-4 text-sm">
              Tia runs in a canister, so she has no disk of her own. A folder you grant here is read in this browser,
              and the grant is kept in this browser only — nothing is uploaded.
            </p>

            {localNote && <div className="mb-4 text-sm bg-blue-50 border border-blue-200 text-blue-800 rounded p-3">{localNote}</div>}

            <div className="space-y-4">
              <div>
                <h4 className="font-semibold mb-2">Folder Access</h4>
                <button onClick={addFolder} className="btn-primary">Add Folder</button>
                {!folders.length && <p className="text-sm text-gray-500 mt-2">No folders granted yet.</p>}
                <ul className="mt-2 space-y-1">
                  {folders.map((row) => (
                    <li key={row.key} className="flex items-center justify-between bg-gray-50 rounded px-3 py-2 text-sm">
                      <span>📁 {row.handle.name}</span>
                      <button onClick={() => removeFolder(row.key)} className="text-red-600 text-xs">Remove</button>
                    </li>
                  ))}
                </ul>
              </div>

              <div>
                <h4 className="font-semibold mb-2">Program Access</h4>
                <p className="text-sm text-gray-500">
                  Not available: a web app cannot launch programs on your machine, and this build has no local agent to do it.
                  Nothing here pretends otherwise.
                </p>
              </div>
            </div>
          </div>
        );

      case 'tia-memory':
        return (
          <div>
            <h3 className="text-xl font-bold mb-2">Tia Memory</h3>
            <p className="text-gray-600 mb-4 text-sm">
              What she is actually carrying: the recent turns, the digest of what fell off the end, and any rule she thinks
              is worth promoting.
            </p>

            {memoryNote && <div className="mb-4 text-sm bg-blue-50 border border-blue-200 text-blue-800 rounded p-3">{memoryNote}</div>}

            <div className="card mb-4">
              <h4 className="font-bold mb-3">Memory Usage</h4>
              {memory ? (
                <div className="space-y-2 text-sm">
                  <div className="flex justify-between"><span className="text-gray-600">Live turns:</span><span className="font-semibold">{memory.turns} / {memory.cap}</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">Characters in context:</span><span className="font-semibold">{memory.characters.toLocaleString()}</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">Digest lines:</span><span className="font-semibold">{memory.digest}</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">Promotion candidates:</span><span className="font-semibold">{memory.proposals}</span></div>
                </div>
              ) : (
                <p className="text-sm text-gray-500">Reading her memory counts…</p>
              )}
            </div>

            <div className="space-y-2">
              <button onClick={showMemories} className="btn-secondary w-full">View All Memories</button>
              <button onClick={wipeMemories} className="bg-red-600 hover:bg-red-700 text-white font-medium py-2 px-4 rounded-lg w-full transition-colors">
                Clear All Memories
              </button>
              <p className="text-xs text-gray-500 text-center">
                Clearing empties the short-term context she carries; the USER_DB archive is untouched.
              </p>
            </div>

            {memoryRows && (
              <div className="mt-4 card">
                <h4 className="font-bold mb-2">Carried right now ({memoryRows.turns.length})</h4>
                <div className="max-h-64 overflow-y-auto space-y-1 text-xs">
                  {memoryRows.turns.map((turn, i) => (
                    <div key={i} className={`rounded px-2 py-1 ${turn.role === 'user' ? 'bg-purple-50' : 'bg-gray-50'}`}>
                      <span className="font-semibold">{turn.role === 'user' ? 'You' : 'Tia'}: </span>{turn.text}
                    </div>
                  ))}
                  {!memoryRows.turns.length && <p className="text-gray-500">Nothing yet — say something and it appears here.</p>}
                </div>
                {memoryRows.digest.length > 0 && (
                  <>
                    <h5 className="font-semibold mt-3 mb-1 text-xs text-gray-600">Digest</h5>
                    <ul className="text-xs text-gray-600 space-y-0.5">
                      {memoryRows.digest.map((line, i) => <li key={i}>{line}</li>)}
                    </ul>
                  </>
                )}
              </div>
            )}
          </div>
        );

      case 'brain':
        return (
          <div>
            <h3 className="text-xl font-bold mb-2">Brain</h3>
            <p className="text-gray-600 mb-4 text-sm">
              Tia answers almost everything from her rules — Gospel, scripture, stores. What they cannot place goes to a
              model here. No key set means she keeps answering from her rules exactly as she does today.
            </p>

            {brainNote && <div className="mb-4 text-sm bg-blue-50 border border-blue-200 text-blue-800 rounded p-3">{brainNote}</div>}

            <div className="card mb-4">
              <h4 className="font-bold mb-3">Model path</h4>
              {brain ? (
                <div className="space-y-2 text-sm">
                  <div className="flex justify-between"><span className="text-gray-600">Status:</span><span className="font-semibold">{brain.configured ? `Wired (${brain.seam})` : 'Not wired — rules only'}</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">Provider:</span><span className="font-semibold">{brain.provider}</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">Model:</span><span className="font-semibold">{brain.model}</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">Endpoint:</span><span className="font-semibold text-xs break-all">{brain.base_url || '—'}</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">Key:</span><span className="font-semibold">{brain.key_set ? 'stored (never shown)' : 'not set'}</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">Spend today:</span><span className="font-semibold">{Number(brain.tokens_today).toLocaleString()} / {Number(brain.daily_tokens_per_user).toLocaleString()} tokens</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">Model calls today:</span><span className="font-semibold">{Number(brain.calls_today).toLocaleString()}</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">All-time:</span><span className="font-semibold">{Number(brain.calls_total).toLocaleString()} calls, {Number(brain.tokens_total).toLocaleString()} tokens</span></div>
                  <div className="flex justify-between"><span className="text-gray-600">Fallbacks (could not answer):</span><span className="font-semibold">{Number(brain.failures_total).toLocaleString()}</span></div>
                  {brain.last_error?.[0] && (
                    <div className="text-xs text-red-700 bg-red-50 border border-red-200 rounded p-2 mt-2">
                      Last error: {brain.last_error[0]}
                    </div>
                  )}
                </div>
              ) : (
                <p className="text-sm text-gray-500">Reading the model path…</p>
              )}
            </div>

            {isAdmin ? (
              <div className="card">
                <h4 className="font-bold mb-3">Provider (admin)</h4>
                <div className="space-y-3">
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-1">Provider</label>
                    <select
                      value={brainForm.provider}
                      onChange={(e) => setBrainForm((p) => ({ ...p, provider: e.target.value }))}
                      className="input-field"
                    >
                      <option value="openrouter">OpenRouter (OpenAI-compatible)</option>
                      <option value="ty_relay">Ty relay (our memoising relay)</option>
                      <option value="custom">Custom OpenAI-compatible URL</option>
                      <option value="ty">Ty canister (inter-canister)</option>
                    </select>
                  </div>
                  {brainForm.provider !== 'ty' && (
                    <>
                      <div>
                        <label className="block text-sm font-medium text-gray-700 mb-1">Base URL</label>
                        <input
                          type="text"
                          value={brainForm.baseUrl}
                          onChange={(e) => setBrainForm((p) => ({ ...p, baseUrl: e.target.value }))}
                          placeholder="https://openrouter.ai/api/v1"
                          className="input-field"
                        />
                      </div>
                      <div>
                        <label className="block text-sm font-medium text-gray-700 mb-1">Model</label>
                        <input
                          type="text"
                          value={brainForm.model}
                          onChange={(e) => setBrainForm((p) => ({ ...p, model: e.target.value }))}
                          placeholder="anthropic/claude-sonnet-4.5"
                          className="input-field"
                        />
                      </div>
                      <div>
                        <label className="block text-sm font-medium text-gray-700 mb-1">API key</label>
                        <input
                          type="password"
                          value={brainForm.apiKey}
                          onChange={(e) => setBrainForm((p) => ({ ...p, apiKey: e.target.value, keyMode: e.target.value ? 'set' : 'keep' }))}
                          placeholder={brain?.key_set ? 'Leave blank to keep the stored key' : 'Paste the key — it is stored in the canister and never shown again'}
                          className="input-field"
                          autoComplete="off"
                        />
                        <p className="text-xs text-gray-500 mt-1">
                          Stored in canister state, never in the repo or returned by any method.
                        </p>
                      </div>
                    </>
                  )}
                  {brainForm.provider === 'ty' && (
                    <div>
                      <label className="block text-sm font-medium text-gray-700 mb-1">Ty canister principal</label>
                      <input
                        type="text"
                        value={brainForm.tyCanister}
                        onChange={(e) => setBrainForm((p) => ({ ...p, tyCanister: e.target.value }))}
                        placeholder="aaaaa-aa"
                        className="input-field"
                      />
                    </div>
                  )}
                  <div className="grid grid-cols-3 gap-3">
                    <div>
                      <label className="block text-xs font-medium text-gray-700 mb-1">Max reply tokens</label>
                      <input
                        type="number"
                        value={brainForm.maxTokens}
                        onChange={(e) => setBrainForm((p) => ({ ...p, maxTokens: e.target.value }))}
                        className="input-field"
                      />
                    </div>
                    <div>
                      <label className="block text-xs font-medium text-gray-700 mb-1">Daily cap per user (tokens)</label>
                      <input
                        type="number"
                        value={brainForm.dailyTokens}
                        onChange={(e) => setBrainForm((p) => ({ ...p, dailyTokens: e.target.value }))}
                        className="input-field"
                      />
                    </div>
                    <div>
                      <label className="block text-xs font-medium text-gray-700 mb-1">Timeout (ms)</label>
                      <input
                        type="number"
                        value={brainForm.timeoutMs}
                        onChange={(e) => setBrainForm((p) => ({ ...p, timeoutMs: e.target.value }))}
                        className="input-field"
                      />
                    </div>
                  </div>
                  <div className="flex gap-2">
                    <button onClick={saveBrain} className="btn-primary">Save provider</button>
                    {brain?.key_set && (
                      <button onClick={clearBrainKey} className="btn-secondary">Clear stored key</button>
                    )}
                  </div>
                </div>
              </div>
            ) : (
              <p className="text-sm text-gray-500">Only an admin can change the model provider. You can see the spend cap above.</p>
            )}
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
