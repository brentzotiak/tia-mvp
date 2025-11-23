import React, { useState, useEffect, useRef } from 'react';
import { FaPlus, FaTimes, FaRobot, FaUser, FaPaperPlane, FaExternalLinkAlt } from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import { useConversation } from '../../contexts/ConversationContext';
import VoiceInput from '../common/VoiceInput';
import TiaVoiceOutput from '../common/TiaVoiceOutput';
import axios from 'axios';
import DOMPurify from 'dompurify';

const BrowserTab = () => {
  const { principal } = useAuth();
  const {
    currentConversation,
    setCurrentConversation,
    messagesEndRef,
    saveCurrentConversation
  } = useConversation();

  const [tabs, setTabs] = useState([
    { id: 1, url: 'about:blank', title: 'New Tab', html: '', tiaControl: false, loading: false, error: null }
  ]);
  const [activeTabId, setActiveTabId] = useState(1);
  const [urlInput, setUrlInput] = useState('');
  const [chatInput, setChatInput] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [voiceOutputEnabled, setVoiceOutputEnabled] = useState(false);
  const browserFrameRef = useRef(null);

  const activeTab = tabs.find(t => t.id === activeTabId);

  const addTab = () => {
    if (tabs.length >= 5) {
      alert('Maximum 5 tabs allowed');
      return;
    }
    const newTab = {
      id: Date.now(),
      url: 'about:blank',
      title: 'New Tab',
      html: '',
      tiaControl: false,
      loading: false,
      error: null
    };
    setTabs([...tabs, newTab]);
    setActiveTabId(newTab.id);
  };

  const closeTab = (id) => {
    if (tabs.length === 1) return;
    const newTabs = tabs.filter(t => t.id !== id);
    setTabs(newTabs);
    if (activeTabId === id) setActiveTabId(newTabs[0].id);
  };

  const fetchPageHTML = async (url) => {
    // Set loading state
    setTabs(tabs.map(t => t.id === activeTabId ? { ...t, loading: true, error: null } : t));

    try {
      // Try CORS proxy methods in order
      const proxies = [
        `https://api.allorigins.win/raw?url=${encodeURIComponent(url)}`,
        `https://corsproxy.io/?${encodeURIComponent(url)}`,
      ];

      let html = null;
      let lastError = null;

      for (const proxyUrl of proxies) {
        try {
          const response = await axios.get(proxyUrl, { timeout: 10000 });
          html = response.data;
          break;
        } catch (err) {
          lastError = err;
          console.warn(`Proxy failed: ${proxyUrl}`, err);
        }
      }

      if (!html) {
        throw lastError || new Error('All proxies failed');
      }

      // Sanitize HTML
      const sanitized = DOMPurify.sanitize(html, {
        ADD_ATTR: ['target'],
        ALLOW_DATA_ATTR: true,
      });

      // Extract title
      const titleMatch = html.match(/<title>(.*?)<\/title>/i);
      const pageTitle = titleMatch ? titleMatch[1] : new URL(url).hostname;

      // Update tab with HTML
      setTabs(tabs.map(t =>
        t.id === activeTabId
          ? { ...t, html: sanitized, title: pageTitle, loading: false, error: null }
          : t
      ));

      console.log(`✅ Page loaded: ${url}`);
    } catch (error) {
      console.error('Failed to fetch page:', error);

      // Set error state with fallback option
      setTabs(tabs.map(t =>
        t.id === activeTabId
          ? { ...t, loading: false, error: 'This site blocks direct access. Click to open in new tab.' }
          : t
      ));
    }
  };

  const navigateTo = () => {
    if (!urlInput) return;
    let url = urlInput;
    if (!url.startsWith('http')) url = 'https://' + url;

    setTabs(tabs.map(t => t.id === activeTabId ? { ...t, url } : t));
    fetchPageHTML(url);
  };

  const toggleTiaControl = () => {
    setTabs(tabs.map(t => t.id === activeTabId ? { ...t, tiaControl: !t.tiaControl } : t));
  };

  const handleLinkClick = (e) => {
    // Intercept all link clicks
    const target = e.target.closest('a');
    if (!target) return;

    e.preventDefault();
    const href = target.getAttribute('href');

    if (!href || href.startsWith('#')) return;

    if (activeTab?.tiaControl) {
      // Tia mode: Ask Tia about the link
      setChatInput(`I clicked on: ${href}. What should I do?`);
    } else {
      // User mode: Navigate normally
      let fullUrl = href;
      if (href.startsWith('/') || !href.startsWith('http')) {
        // Relative URL
        const currentUrl = new URL(activeTab.url);
        fullUrl = new URL(href, currentUrl.origin).toString();
      }

      setUrlInput(fullUrl);
      setTabs(tabs.map(t => t.id === activeTabId ? { ...t, url: fullUrl } : t));
      fetchPageHTML(fullUrl);
    }
  };

  const handleFormSubmit = (e) => {
    e.preventDefault();

    if (activeTab?.tiaControl) {
      // Tia mode: Ask Tia to help with form
      const form = e.target;
      const formData = new FormData(form);
      const data = Object.fromEntries(formData.entries());

      setChatInput(`I'm submitting a form with: ${JSON.stringify(data)}. Can you help?`);
    } else {
      // User mode: Let form submit normally (blocked by CORS anyway)
      alert('Form submission in browser mode is limited. Please open in new tab or ask Tia for help.');
    }
  };

  const openInNewTab = () => {
    if (activeTab?.url && activeTab.url !== 'about:blank') {
      window.open(activeTab.url, '_blank', 'noopener,noreferrer');
    }
  };

  const handleVoiceTranscription = (text) => {
    setChatInput(text);
  };

  const sendBrowserChat = async () => {
    if (!chatInput.trim() || isLoading) return;

    const userMessage = chatInput.trim();
    const contextMessage = activeTab?.url !== 'about:blank'
      ? `[Browsing: ${activeTab.url}] ${userMessage}`
      : userMessage;

    setChatInput('');

    // Add user message to shared conversation
    const newMessages = [...currentConversation.messages, { role: 'user', content: contextMessage }];
    setCurrentConversation(prev => ({ ...prev, messages: newMessages, updatedAt: Date.now() }));
    setIsLoading(true);

    try {
      // Fetch Gospel
      let gospel = '';
      try {
        const { getGospelFromICP } = await import('../../services/kipCanister');
        const gospelResult = await getGospelFromICP();
        gospel = gospelResult.success ? gospelResult.gospel : '';
      } catch (err) {
        console.warn('Failed to fetch Gospel from KIP:', err);
      }

      if (!gospel) {
        gospel = `You are Tia, Zotiak's AI Executive Assistant. Help the user with browsing and web research.`;
      }

      // Build conversation history
      const history = currentConversation.messages.map(msg => ({
        role: msg.role,
        content: msg.content
      }));

      // Call backend API
      const response = await axios.post(`${import.meta.env.VITE_BRIDGE_URL}/api/chat`, {
        principal,
        message: contextMessage,
        history: history,
        system_prompt: gospel
      });

      // Add Tia's response
      const updatedMessages = [...newMessages, { role: 'assistant', content: response.data.response }];
      setCurrentConversation(prev => ({
        ...prev,
        messages: updatedMessages,
        updatedAt: Date.now(),
        title: currentConversation.messages.length === 0 ? userMessage.substring(0, 50) : currentConversation.title
      }));

      saveCurrentConversation();
    } catch (error) {
      console.error('Browser chat error:', error);
      const errorMessages = [...newMessages, { role: 'assistant', content: 'Sorry, I encountered an error. Please try again.' }];
      setCurrentConversation(prev => ({ ...prev, messages: errorMessages }));
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <div className="h-full flex flex-col">
      {/* Tabs */}
      <div className="flex items-center gap-1 bg-gray-100 p-2 border-b">
        {tabs.map(tab => (
          <div
            key={tab.id}
            onClick={() => setActiveTabId(tab.id)}
            className={`flex items-center gap-2 px-3 py-2 rounded-t cursor-pointer ${activeTabId === tab.id ? 'bg-white' : 'bg-gray-200 hover:bg-gray-300'}`}
          >
            {tab.tiaControl && <FaRobot className="text-purple-600" size={12} />}
            {tab.loading && <span className="animate-spin">⏳</span>}
            <span className="text-sm truncate max-w-[120px]">{tab.title}</span>
            {tabs.length > 1 && (
              <button
                onClick={(e) => { e.stopPropagation(); closeTab(tab.id); }}
                className="hover:text-red-600"
              >
                <FaTimes size={10} />
              </button>
            )}
          </div>
        ))}
        {tabs.length < 5 && (
          <button onClick={addTab} className="px-3 py-2 hover:bg-gray-300 rounded">
            <FaPlus size={12} />
          </button>
        )}
      </div>

      {/* URL Bar */}
      <div className="flex items-center gap-2 p-3 bg-white border-b">
        <input
          type="text"
          value={urlInput}
          onChange={(e) => setUrlInput(e.target.value)}
          onKeyPress={(e) => e.key === 'Enter' && navigateTo()}
          placeholder="Enter URL... (try wikipedia.org, github.com)"
          className="flex-1 px-4 py-2 border rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-600"
        />
        <button
          onClick={navigateTo}
          className="px-4 py-2 bg-purple-600 text-white rounded-lg hover:bg-purple-700 disabled:opacity-50"
          disabled={activeTab?.loading}
        >
          Go
        </button>
        <button
          onClick={openInNewTab}
          className="px-3 py-2 bg-gray-200 rounded-lg hover:bg-gray-300"
          title="Open in new tab"
        >
          <FaExternalLinkAlt />
        </button>
        <button
          onClick={toggleTiaControl}
          className={`flex items-center gap-2 px-4 py-2 rounded-lg transition-all ${activeTab?.tiaControl ? 'bg-purple-600 text-white' : 'bg-gray-200 hover:bg-gray-300'}`}
        >
          {activeTab?.tiaControl ? <FaRobot /> : <FaUser />}
          {activeTab?.tiaControl ? 'Tia' : 'You'}
        </button>
      </div>

      {/* Browser Content */}
      <div className="flex-1 relative overflow-hidden">
        {activeTab?.url === 'about:blank' ? (
          <div className="h-full flex items-center justify-center bg-gray-50">
            <div className="text-center text-gray-500 max-w-md">
              <p className="text-lg mb-2">🌐 Enter a URL to browse</p>
              <p className="text-sm mb-4">Powered by Tia's CORS proxy - access any site!</p>
              <div className="text-sm space-y-1">
                <p><strong>Try:</strong></p>
                <p>• wikipedia.org (full access)</p>
                <p>• github.com (full access)</p>
                <p>• news sites (most work)</p>
                <p>• google.com (may need new tab)</p>
              </div>
            </div>
          </div>
        ) : activeTab?.error ? (
          <div className="h-full flex items-center justify-center bg-gray-50">
            <div className="text-center">
              <p className="text-red-600 mb-4">⚠️ {activeTab.error}</p>
              <button
                onClick={openInNewTab}
                className="px-6 py-3 bg-purple-600 text-white rounded-lg hover:bg-purple-700"
              >
                Open in New Tab
              </button>
            </div>
          </div>
        ) : (
          <div
            ref={browserFrameRef}
            className="h-full overflow-auto bg-white p-4"
            onClick={handleLinkClick}
            onSubmit={handleFormSubmit}
            dangerouslySetInnerHTML={{ __html: activeTab?.html || '' }}
          />
        )}
      </div>

      {/* Chat Panel - Shared Conversation */}
      <div className="h-64 border-t flex flex-col bg-white">
        {/* Voice Output Toggle */}
        <div className="px-4 pt-2 flex justify-end">
          <TiaVoiceOutput
            enabled={voiceOutputEnabled}
            onToggle={setVoiceOutputEnabled}
            latestMessage={currentConversation.messages[currentConversation.messages.length - 1]}
          />
        </div>

        <div className="flex-1 overflow-y-auto p-4 space-y-2">
          {currentConversation.messages.length === 0 ? (
            <p className="text-gray-500 text-center py-8">Ask Tia about this page... (Shared conversation)</p>
          ) : (
            <>
              {currentConversation.messages.slice(-5).map((msg, index) => (
                <div key={index} className={`flex gap-2 ${msg.role === 'user' ? 'justify-end' : 'justify-start'}`}>
                  <div className={`max-w-[80%] rounded-lg px-3 py-2 ${msg.role === 'user' ? 'bg-purple-600 text-white' : 'bg-gray-100'}`}>
                    <p className="text-sm whitespace-pre-wrap">{msg.content}</p>
                  </div>
                </div>
              ))}
              {isLoading && (
                <div className="flex gap-2">
                  <div className="bg-gray-100 rounded-lg px-3 py-2">
                    <div className="flex gap-1">
                      <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce"></div>
                      <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '0.1s' }}></div>
                      <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '0.2s' }}></div>
                    </div>
                  </div>
                </div>
              )}
            </>
          )}
          <div ref={messagesEndRef} />
        </div>

        <div className="border-t p-3">
          <div className="flex gap-2">
            <VoiceInput
              onTranscription={handleVoiceTranscription}
              disabled={isLoading}
            />
            <input
              type="text"
              value={chatInput}
              onChange={(e) => setChatInput(e.target.value)}
              onKeyPress={(e) => e.key === 'Enter' && sendBrowserChat()}
              placeholder="Ask Tia about this page..."
              className="flex-1 px-4 py-2 border rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-600"
              disabled={isLoading}
            />
            <button
              onClick={sendBrowserChat}
              disabled={!chatInput.trim() || isLoading}
              className="bg-purple-600 text-white px-4 py-2 rounded-lg hover:bg-purple-700 disabled:opacity-50 disabled:cursor-not-allowed"
            >
              <FaPaperPlane />
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};

export default BrowserTab;
