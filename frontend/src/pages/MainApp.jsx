import React, { useEffect, useState } from 'react';
import { Routes, Route, useNavigate, useLocation } from 'react-router-dom';
import { useAuth } from '../contexts/AuthContext';
import { useUser } from '../contexts/UserContext';
import { FaGlobe, FaComments, FaFolder, FaCode, FaScroll, FaCog, FaSignOutAlt, FaCrown } from 'react-icons/fa';

// Tab Components (placeholder for now)
import BrowserTab from '../components/tabs/BrowserTab';
import ChatTab from '../components/tabs/ChatTab';
import FilesTab from '../components/tabs/FilesTab';
import SoftwareTab from '../components/tabs/SoftwareTab';
import ScriptureTab from '../components/tabs/ScriptureTab';
import Settings from '../components/Settings';

const MainApp = () => {
  const navigate = useNavigate();
  const location = useLocation();
  const { logout } = useAuth();
  const { user, tokenBalance, isAdmin } = useUser();

  const [showSettings, setShowSettings] = useState(false);

  useEffect(() => {
    const open = () => setShowSettings(true);
    window.addEventListener('tia-open-settings', open);
    return () => window.removeEventListener('tia-open-settings', open);
  }, []);

  const tabs = [
    { id: 'browser', name: 'Browser', icon: FaGlobe, path: '/app/browser' },
    { id: 'chat', name: 'Chat', icon: FaComments, path: '/app/chat' },
    { id: 'files', name: 'Files', icon: FaFolder, path: '/app/files' },
    { id: 'software', name: 'Software', icon: FaCode, path: '/app/software' },
  ];

  // Add Scripture tab for Admin
  if (isAdmin) {
    tabs.push({ id: 'scripture', name: 'Scripture', icon: FaScroll, path: '/app/scripture' });
  }

  const currentTab = tabs.find(tab => location.pathname.startsWith(tab.path))?.id || 'chat';

  const handleLogout = async () => {
    try {
      await logout();
      navigate('/login');
    } catch (error) {
      console.error('Logout failed:', error);
    }
  };

  return (
    <div className="h-screen flex flex-col bg-gray-50">
      {/* Header */}
      <header className="bg-white border-b border-gray-200 px-6 py-3 flex items-center justify-between shadow-sm">
        {/* Left: Logo */}
        <div className="flex items-center gap-3">
          <h1 className="text-2xl font-bold text-transparent bg-clip-text bg-gradient-to-r from-purple-600 to-pink-600">
            ✨💖 Tia
          </h1>
          {isAdmin && (
            <span className="bg-yellow-100 text-yellow-800 text-xs font-semibold px-2 py-1 rounded flex items-center gap-1">
              <FaCrown className="text-xs" />
              Admin
            </span>
          )}
        </div>

        {/* Center: Tabs */}
        <div className="flex items-center gap-2">
          {tabs.map((tab) => {
            const Icon = tab.icon;
            const isActive = currentTab === tab.id;

            return (
              <button
                key={tab.id}
                onClick={() => navigate(tab.path)}
                className={`flex items-center gap-2 px-4 py-2 rounded-lg font-medium transition-all ${
                  isActive
                    ? 'bg-gradient-to-r from-purple-600 to-pink-600 text-white shadow-md'
                    : 'text-gray-600 hover:bg-gray-100'
                }`}
              >
                <Icon className={isActive ? 'text-white' : 'text-gray-500'} />
                <span>{tab.name}</span>
              </button>
            );
          })}
        </div>

        {/* Right: Token Balance, Settings, Logout */}
        <div className="flex items-center gap-4">
          {/* Token Balance */}
          <div className="text-sm">
            <span className="text-gray-600">Tokens:</span>{' '}
            <span className="font-semibold text-purple-600">{tokenBalance.toLocaleString()}</span>
          </div>

          {/* Settings Button */}
          <button
            onClick={() => setShowSettings(!showSettings)}
            className="p-2 rounded-lg hover:bg-gray-100 text-gray-600 transition-colors"
            title="Settings"
          >
            <FaCog className="text-xl" />
          </button>

          {/* Logout Button */}
          <button
            onClick={handleLogout}
            className="p-2 rounded-lg hover:bg-gray-100 text-gray-600 transition-colors"
            title="Logout"
          >
            <FaSignOutAlt className="text-xl" />
          </button>
        </div>
      </header>

      {/* Main Content */}
      <main className="flex-1 overflow-hidden">
        <Routes>
          <Route path="/" element={<ChatTab />} />
          <Route path="/browser" element={<BrowserTab />} />
          <Route path="/chat" element={<ChatTab />} />
          <Route path="/files" element={<FilesTab />} />
          <Route path="/software" element={<SoftwareTab />} />
          {isAdmin && <Route path="/scripture" element={<ScriptureTab />} />}
        </Routes>
      </main>

      {/* Settings Panel (Slide-in) */}
      {showSettings && (
        <>
          {/* Backdrop */}
          <div
            className="fixed inset-0 bg-black bg-opacity-50 z-40"
            onClick={() => setShowSettings(false)}
          />

          {/* Settings Panel */}
          <div className="fixed top-0 right-0 h-full w-full max-w-2xl bg-white shadow-2xl z-50 overflow-y-auto">
            <Settings onClose={() => setShowSettings(false)} />
          </div>
        </>
      )}
    </div>
  );
};

export default MainApp;
