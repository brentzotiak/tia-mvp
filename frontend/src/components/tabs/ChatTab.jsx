import React, { useState, useRef, useEffect } from 'react';
import { useAuth } from '../../contexts/AuthContext';
import { FaPaperPlane, FaArrowLeft, FaPlus, FaSearch } from 'react-icons/fa';
import axios from 'axios';

const ChatTab = () => {
  const { principal } = useAuth();
  const [view, setView] = useState('conversation'); // 'conversation' or 'history'
  const [currentConversation, setCurrentConversation] = useState({
    id: Date.now().toString(),
    title: 'New Conversation',
    messages: [],
    createdAt: Date.now(),
    updatedAt: Date.now()
  });
  const [conversations, setConversations] = useState([]);
  const [input, setInput] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const messagesEndRef = useRef(null);

  // Load conversations from localStorage
  useEffect(() => {
    const saved = localStorage.getItem('tia_conversations');
    if (saved) {
      try {
        setConversations(JSON.parse(saved));
      } catch (e) {
        console.error('Failed to load conversations:', e);
      }
    }
  }, []);

  // Save conversations to localStorage
  useEffect(() => {
    localStorage.setItem('tia_conversations', JSON.stringify(conversations));
  }, [conversations]);

  const scrollToBottom = () => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  };

  useEffect(() => {
    scrollToBottom();
  }, [currentConversation.messages]);

  const sendMessage = async (e) => {
    e.preventDefault();
    if (!input.trim() || isLoading) return;

    const userMessage = input.trim();
    setInput('');

    // Add user message
    const newMessages = [...currentConversation.messages, { role: 'user', content: userMessage }];
    setCurrentConversation(prev => ({ ...prev, messages: newMessages, updatedAt: Date.now() }));
    setIsLoading(true);

    try {
      // Build conversation history
      const history = currentConversation.messages.map(msg => ({
        role: msg.role,
        content: msg.content
      }));

      // Call backend
      const response = await axios.post(`${import.meta.env.VITE_BRIDGE_URL}/chat`, {
        principal,
        message: userMessage,
        history: history,
      });

      // Add Tia's response
      const updatedMessages = [...newMessages, { role: 'assistant', content: response.data.response }];
      const updatedConv = {
        ...currentConversation,
        messages: updatedMessages,
        updatedAt: Date.now(),
        title: currentConversation.messages.length === 0 ? userMessage.substring(0, 50) : currentConversation.title
      };
      setCurrentConversation(updatedConv);

      // Save to conversations list
      setConversations(prev => {
        const existing = prev.findIndex(c => c.id === updatedConv.id);
        if (existing >= 0) {
          const newList = [...prev];
          newList[existing] = updatedConv;
          return newList;
        }
        return [updatedConv, ...prev].slice(0, 10); // Keep only 10 most recent
      });
    } catch (error) {
      console.error('Chat error:', error);
      const errorMessages = [...newMessages, { role: 'assistant', content: 'Sorry, I encountered an error. Please try again.' }];
      setCurrentConversation(prev => ({ ...prev, messages: errorMessages }));
    } finally {
      setIsLoading(false);
    }
  };

  const startNewConversation = () => {
    // Save current conversation if it has messages
    if (currentConversation.messages.length > 0) {
      setConversations(prev => {
        const existing = prev.findIndex(c => c.id === currentConversation.id);
        if (existing >= 0) {
          const newList = [...prev];
          newList[existing] = currentConversation;
          return newList;
        }
        return [currentConversation, ...prev].slice(0, 10);
      });
    }

    // Start fresh
    setCurrentConversation({
      id: Date.now().toString(),
      title: 'New Conversation',
      messages: [],
      createdAt: Date.now(),
      updatedAt: Date.now()
    });
    setView('conversation');
  };

  const openConversation = (conv) => {
    setCurrentConversation(conv);
    setView('conversation');
  };

  const formatTimestamp = (timestamp) => {
    const date = new Date(timestamp);
    const now = new Date();
    const diffMs = now - date;
    const diffMins = Math.floor(diffMs / 60000);
    const diffHours = Math.floor(diffMs / 3600000);
    const diffDays = Math.floor(diffMs / 86400000);

    if (diffMins < 60) return `${diffMins} min${diffMins !== 1 ? 's' : ''} ago`;
    if (diffHours < 24) return `${diffHours} hour${diffHours !== 1 ? 's' : ''} ago`;
    if (diffDays === 1) return 'Yesterday';
    if (diffDays < 7) return `${diffDays} days ago`;
    return date.toLocaleDateString();
  };

  // History View
  if (view === 'history') {
    const filteredConvs = conversations.filter(c =>
      c.title.toLowerCase().includes(searchQuery.toLowerCase()) ||
      c.messages.some(m => m.content.toLowerCase().includes(searchQuery.toLowerCase()))
    );

    return (
      <div className="h-full flex flex-col bg-white">
        {/* Header */}
        <div className="p-4 border-b flex items-center justify-between">
          <div className="flex items-center gap-4 flex-1">
            <button
              onClick={() => setView('conversation')}
              className="flex items-center gap-2 text-gray-600 hover:text-purple-600"
            >
              <FaArrowLeft /> Back
            </button>
            <div className="flex-1 flex items-center gap-2 max-w-md">
              <FaSearch className="text-gray-400" />
              <input
                type="text"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="Search conversations..."
                className="flex-1 px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-600"
              />
            </div>
          </div>
          <button
            onClick={startNewConversation}
            className="flex items-center gap-2 bg-purple-600 text-white px-4 py-2 rounded-lg hover:bg-purple-700"
          >
            <FaPlus /> New
          </button>
        </div>

        {/* Conversations List */}
        <div className="flex-1 overflow-y-auto p-4">
          <h3 className="text-xl font-bold mb-4">💬 Recent Conversations</h3>
          {filteredConvs.length === 0 ? (
            <p className="text-gray-500 text-center py-8">No conversations yet. Start chatting with Tia!</p>
          ) : (
            <div className="space-y-3">
              {filteredConvs.map(conv => (
                <div
                  key={conv.id}
                  onClick={() => openConversation(conv)}
                  className="p-4 border rounded-lg hover:bg-purple-50 cursor-pointer transition-all"
                >
                  <h4 className="font-bold text-gray-800">📄 {conv.title}</h4>
                  <p className="text-sm text-gray-600 mt-1 truncate">
                    {conv.messages[conv.messages.length - 1]?.content || 'No messages'}
                  </p>
                  <p className="text-xs text-gray-400 mt-2">{formatTimestamp(conv.updatedAt)}</p>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    );
  }

  // Conversation View
  return (
    <div className="h-full flex flex-col bg-white">
      {/* Header - only show if has messages */}
      {currentConversation.messages.length > 0 && (
        <div className="p-3 border-b flex items-center justify-between">
          <button
            onClick={() => setView('history')}
            className="flex items-center gap-2 text-gray-600 hover:text-purple-600"
          >
            <FaArrowLeft /> Chats
          </button>
          <button
            onClick={startNewConversation}
            className="flex items-center gap-2 text-gray-600 hover:text-purple-600"
          >
            <FaPlus /> New
          </button>
        </div>
      )}

      {/* Messages Area */}
      <div className="flex-1 overflow-y-auto p-6 space-y-4">
        {currentConversation.messages.length === 0 ? (
          <div className="h-full flex items-center justify-center">
            <div className="text-center">
              <h2 className="text-3xl font-bold text-transparent bg-clip-text bg-gradient-to-r from-purple-600 to-pink-600 mb-2">
                Hi! I'm Tia ✨💖
              </h2>
              <p className="text-gray-600">How can I help you today?</p>
              {conversations.length > 0 && (
                <button
                  onClick={() => setView('history')}
                  className="mt-4 text-purple-600 hover:text-purple-700"
                >
                  View recent conversations →
                </button>
              )}
            </div>
          </div>
        ) : (
          <>
            {currentConversation.messages.map((msg, index) => (
              <div
                key={index}
                className={`flex ${msg.role === 'user' ? 'justify-end' : 'justify-start'}`}
              >
                <div
                  className={`max-w-3xl rounded-2xl px-6 py-3 ${
                    msg.role === 'user'
                      ? 'bg-gradient-to-r from-purple-600 to-pink-600 text-white'
                      : 'bg-gray-100 text-gray-800'
                  }`}
                >
                  <p className="whitespace-pre-wrap">{msg.content}</p>
                </div>
              </div>
            ))}

            {isLoading && (
              <div className="flex justify-start">
                <div className="bg-gray-100 rounded-2xl px-6 py-3">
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

      {/* Input Area */}
      <div className="border-t border-gray-200 p-4 bg-white">
        <form onSubmit={sendMessage} className="flex gap-3">
          <input
            type="text"
            value={input}
            onChange={(e) => setInput(e.target.value)}
            placeholder="Ask Tia anything..."
            className="flex-1 px-6 py-3 border border-gray-300 rounded-full focus:outline-none focus:ring-2 focus:ring-purple-600 focus:border-transparent"
            disabled={isLoading}
          />
          <button
            type="submit"
            disabled={!input.trim() || isLoading}
            className="bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700 text-white p-4 rounded-full transition-all disabled:opacity-50 disabled:cursor-not-allowed shadow-lg"
          >
            <FaPaperPlane />
          </button>
        </form>
      </div>
    </div>
  );
};

export default ChatTab;
