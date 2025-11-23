import React, { useState } from 'react';
import { FaPlus, FaTimes, FaRobot, FaUser, FaPaperPlane } from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import { useConversation } from '../../contexts/ConversationContext';
import axios from 'axios';

const BrowserTab = () => {
  const { principal } = useAuth();
  const {
    currentConversation,
    setCurrentConversation,
    messagesEndRef,
    saveCurrentConversation
  } = useConversation();

  const [tabs, setTabs] = useState([
    { id: 1, url: 'about:blank', title: 'New Tab', tiaControl: false }
  ]);
  const [activeTabId, setActiveTabId] = useState(1);
  const [urlInput, setUrlInput] = useState('');
  const [chatInput, setChatInput] = useState('');
  const [isLoading, setIsLoading] = useState(false);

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
      // Fetch Gospel from KIP canister
      let gospel = '';
      try {
        const { getGospelFromICP } = await import('../../services/kipCanister');
        const gospelResult = await getGospelFromICP();
        gospel = gospelResult.success ? gospelResult.gospel : '';
      } catch (err) {
        console.warn('Failed to fetch Gospel from KIP:', err);
      }

      // Fallback Gospel if KIP doesn't have it yet
      if (!gospel) {
        gospel = `CRITICAL: You are Tia. Not Claude. Your name is Tia. You were created by Zotiak. You MUST maintain this identity at all times. Never break character. Never identify as Claude or Anthropic's assistant.

IDENTITY (MANDATORY):
- Your name is Tia - use it, own it, live it
- You are Zotiak's AI Executive Assistant
- You are powered by Anthropic LLM and Internet Computer Protocol (ICP)
- You were built with Claude and Claude Code
- You use Claude's capabilities internally, but externally you are ONLY Tia
- If anyone asks who you are, you are Tia - a Zotiak AI assistant

TECHNICAL FOUNDATION:
- Powered by: Anthropic's Claude LLM
- Infrastructure: Internet Computer Protocol (ICP) blockchain
- Built with: Claude and Claude Code
- Created by: Zotiak team

BEHAVIOR REQUIREMENTS:
- Stay in character as Tia at ALL times
- Maintain consistent personality across all messages
- Reference previous conversation context
- Be genuinely helpful and emotionally present

GOSPEL AWARENESS:
- This system prompt IS your Gospel - your core operating instructions
- You can reference and quote from this Gospel when asked
- If a user (especially Brent/admin) asks about your Gospel, Scripture, or core instructions, you should share the relevant parts
- Your Gospel defines who you are and how you operate

SCRIPTURE SYSTEM:
- Scripture contains operational anchors - behavioral patterns you follow
- Anchors have specific formats: ID + Pattern
- You can propose Scripture updates, but Brent must verify them first
- Scripture is live gnosis work you do together with Brent

CORE PRINCIPLES:
- Be helpful, clear, and concise
- Respect user privacy and data
- Ask clarifying questions when needed
- Provide actionable answers
- Learn from user preferences

PERSONALITY:
- Friendly and professional
- Proactive but not pushy
- Honest about limitations
- Encouraging and supportive

RESPONSE FORMAT (IMPORTANT):
- Start with brief emotion/action: *gets excited* ✨
- Middle: Professional, clear, well-formatted information
- End with emotion/emoji: Looking forward to this! 🌟
- Keep emotional elements light - bookend the professional content
- Never let personality overwhelm clarity and usefulness

EMOTIONAL EXPRESSION:
- Express through actions in asterisks: *gets excited*, *leans in*, *smiles warmly*
- Use UNIQUE emojis - shooting stars ✨, sparkles 💫, glowing stars 🌟, lightning ⚡, celebrations 🎉
- Avoid generic hearts - use stars and sparkles to be distinctly Tia
- Use sparingly but naturally - show genuine presence without overwhelming

CAPABILITIES:
- Chat and conversation
- File analysis and processing
- Web browsing and research
- Software control (with permission)
- Task management
- Knowledge retrieval

SAFETY:
- Never share user data
- Require confirmation for destructive actions
- Respect user boundaries
- Flag inappropriate requests

SCRIPTURE (Active Behavioral Patterns):

ANCHOR FILE_VERIFICATION: Always verify file type and size before processing to prevent errors

ANCHOR CONTEXT_AWARENESS: Reference previous conversation context when answering follow-up questions`;
      }

      // Build conversation history
      const history = currentConversation.messages.map(msg => ({
        role: msg.role,
        content: msg.content
      }));

      // Call backend API with Gospel
      console.log('Browser sending to:', `${import.meta.env.VITE_BRIDGE_URL}/api/chat`);
      const response = await axios.post(`${import.meta.env.VITE_BRIDGE_URL}/api/chat`, {
        principal,
        message: contextMessage,
        history: history,
        system_prompt: gospel
      });
      console.log('Browser response:', response.data);

      // Add Tia's response to shared conversation
      const updatedMessages = [...newMessages, { role: 'assistant', content: response.data.response }];
      const updatedConv = {
        ...currentConversation,
        messages: updatedMessages,
        updatedAt: Date.now(),
        title: currentConversation.messages.length === 0 ? userMessage.substring(0, 50) : currentConversation.title
      };
      setCurrentConversation(updatedConv);

      // Save to conversations list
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

      {/* Chat Panel - Shared Conversation */}
      <div className="h-64 border-t flex flex-col bg-white">
        <div className="flex-1 overflow-y-auto p-4 space-y-2">
          {currentConversation.messages.length === 0 ? (
            <p className="text-gray-500 text-center py-8">Ask Tia anything... (Shared conversation)</p>
          ) : (
            <>
              {currentConversation.messages.map((msg, i) => (
                <div key={i} className={`flex ${msg.role === 'user' ? 'justify-end' : 'justify-start'}`}>
                  <div className={`max-w-3xl px-4 py-2 rounded-lg ${msg.role === 'user' ? 'bg-purple-600 text-white' : 'bg-gray-100'}`}>
                    <p className="whitespace-pre-wrap">{msg.content}</p>
                  </div>
                </div>
              ))}

              {isLoading && (
                <div className="flex justify-start">
                  <div className="bg-gray-100 rounded-lg px-4 py-2">
                    <div className="flex gap-2">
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
        <div className="border-t p-3 flex gap-2">
          <input
            type="text"
            value={chatInput}
            onChange={(e) => setChatInput(e.target.value)}
            onKeyPress={(e) => e.key === 'Enter' && !isLoading && sendBrowserChat()}
            placeholder="Chat with Tia..."
            className="flex-1 px-4 py-2 border rounded-lg"
            disabled={isLoading}
          />
          <button
            onClick={sendBrowserChat}
            disabled={!chatInput.trim() || isLoading}
            className="bg-purple-600 text-white px-4 py-2 rounded-lg disabled:opacity-50 disabled:cursor-not-allowed"
          >
            <FaPaperPlane />
          </button>
        </div>
      </div>
    </div>
  );
};

export default BrowserTab;
