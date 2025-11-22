import React, { useState } from 'react';
import { FaPlus, FaTimes, FaRobot, FaUser, FaPaperPlane } from 'react-icons/fa';

const BrowserTab = () => {
  const [tabs, setTabs] = useState([
    { id: 1, url: 'about:blank', title: 'New Tab', tiaControl: false }
  ]);
  const [activeTabId, setActiveTabId] = useState(1);
  const [urlInput, setUrlInput] = useState('');
  const [chatInput, setChatInput] = useState('');
  const [chatMessages, setChatMessages] = useState([]);

  const activeTab = tabs.find(t => t.id === activeTabId);

  const addTab = () => {
    if (tabs.length >= 5) {
      alert('Maximum 5 tabs allowed');
      return;
    }
    const newTab = { id: Date.now(), url: 'about:blank', title: 'New Tab', tiaControl: false };
    setTabs([...tabs, newTab]);
    setActiveTabId(newTab.id);
  };

  const closeTab = (id) => {
    if (tabs.length === 1) return;
    const newTabs = tabs.filter(t => t.id !== id);
    setTabs(newTabs);
    if (activeTabId === id) setActiveTabId(newTabs[0].id);
  };

  const navigateTo = () => {
    if (!urlInput) return;
    let url = urlInput;
    if (!url.startsWith('http')) url = 'https://' + url;
    setTabs(tabs.map(t => t.id === activeTabId ? { ...t, url } : t));
  };

  const toggleTiaControl = () => {
    setTabs(tabs.map(t => t.id === activeTabId ? { ...t, tiaControl: !t.tiaControl } : t));
  };

  const sendBrowserChat = async () => {
    if (!chatInput.trim()) return;
    const userMsg = chatInput.trim();
    setChatInput('');
    const newMsg = { role: 'user', content: userMsg };
    setChatMessages(prev => [...prev, newMsg]);

    try {
      const response = await fetch(`${import.meta.env.VITE_BRIDGE_URL}/chat`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          principal: 'browser-user',
          message: userMsg,
          history: chatMessages
        })
      });
      const data = await response.json();
      setChatMessages(prev => [...prev, { role: 'assistant', content: data.response }]);
    } catch (error) {
      console.error('Chat error:', error);
      setChatMessages(prev => [...prev, { role: 'assistant', content: 'Sorry, error occurred.' }]);
    }
  };

  return (
    <div className="h-full flex flex-col">
      {/* Tabs */}
      <div className="flex items-center gap-1 bg-gray-100 p-2 border-b">
        {tabs.map(tab => (
          <div key={tab.id} onClick={() => setActiveTabId(tab.id)} className={`flex items-center gap-2 px-3 py-2 rounded-t cursor-pointer ${activeTabId === tab.id ? 'bg-white' : 'bg-gray-200 hover:bg-gray-300'}`}>
            {tab.tiaControl && <FaRobot className="text-purple-600" size={12} />}
            <span className="text-sm">{tab.title}</span>
            {tabs.length > 1 && <button onClick={(e) => { e.stopPropagation(); closeTab(tab.id); }}><FaTimes size={10} /></button>}
          </div>
        ))}
        {tabs.length < 5 && <button onClick={addTab} className="px-3 py-2 hover:bg-gray-300 rounded"><FaPlus size={12} /></button>}
      </div>

      {/* URL Bar */}
      <div className="flex items-center gap-2 p-3 bg-white border-b">
        <input type="text" value={urlInput} onChange={(e) => setUrlInput(e.target.value)} onKeyPress={(e) => e.key === 'Enter' && navigateTo()} placeholder="Enter URL..." className="flex-1 px-4 py-2 border rounded-lg" />
        <button onClick={navigateTo} className="px-4 py-2 bg-purple-600 text-white rounded-lg">Go</button>
        <button onClick={toggleTiaControl} className={`flex items-center gap-2 px-4 py-2 rounded-lg ${activeTab?.tiaControl ? 'bg-purple-600 text-white' : 'bg-gray-200'}`}>
          {activeTab?.tiaControl ? <FaRobot /> : <FaUser />}
          {activeTab?.tiaControl ? 'Tia' : 'You'}
        </button>
      </div>

      {/* Browser Content */}
      <div className="flex-1 relative">
        {activeTab?.url === 'about:blank' ? (
          <div className="h-full flex items-center justify-center bg-gray-50">
            <div className="text-center text-gray-500">
              <p className="text-lg mb-2">Enter a URL above to browse</p>
              <p className="text-sm">Powered by Tia's browser proxy - no CORS restrictions!</p>
              <p className="text-sm">Try: wikipedia.org, github.com, google.com, or any site</p>
            </div>
          </div>
        ) : (
          <iframe
            src={`${import.meta.env.VITE_BRIDGE_URL}/api/browse?url=${encodeURIComponent(activeTab?.url)}`}
            className="w-full h-full border-none"
            title="browser"
          />
        )}
      </div>

      {/* Chat Panel */}
      <div className="h-64 border-t flex flex-col bg-white">
        <div className="flex-1 overflow-y-auto p-4 space-y-2">
          {chatMessages.length === 0 ? (
            <p className="text-gray-500 text-center py-8">Ask Tia about this page...</p>
          ) : (
            chatMessages.map((msg, i) => (
              <div key={i} className={`flex ${msg.role === 'user' ? 'justify-end' : 'justify-start'}`}>
                <div className={`px-4 py-2 rounded-lg ${msg.role === 'user' ? 'bg-purple-600 text-white' : 'bg-gray-100'}`}>
                  {msg.content}
                </div>
              </div>
            ))
          )}
        </div>
        <div className="border-t p-3 flex gap-2">
          <input
            type="text"
            value={chatInput}
            onChange={(e) => setChatInput(e.target.value)}
            onKeyPress={(e) => e.key === 'Enter' && sendBrowserChat()}
            placeholder="Chat with Tia..."
            className="flex-1 px-4 py-2 border rounded-lg"
          />
          <button
            onClick={sendBrowserChat}
            className="bg-purple-600 text-white px-4 py-2 rounded-lg"
          >
            <FaPaperPlane />
          </button>
        </div>
      </div>
    </div>
  );
};

export default BrowserTab;
