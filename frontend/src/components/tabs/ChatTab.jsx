import React, { useState } from 'react';
import { useAuth } from '../../contexts/AuthContext';
import { useConversation } from '../../contexts/ConversationContext';
import { FaPaperPlane, FaArrowLeft, FaPlus, FaSearch } from 'react-icons/fa';
import axios from 'axios';
import VoiceInput from '../common/VoiceInput';
import TiaVoiceOutput from '../common/TiaVoiceOutput';

const ChatTab = () => {
  const { principal } = useAuth();
  const {
    currentConversation,
    setCurrentConversation,
    conversations,
    setConversations,
    messagesEndRef,
    startNewConversation,
    openConversation,
    saveCurrentConversation
  } = useConversation();

  const [view, setView] = useState('conversation'); // 'conversation' or 'history'
  const [input, setInput] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [voiceOutputEnabled, setVoiceOutputEnabled] = useState(false);

  const handleVoiceTranscription = (text) => {
    // Insert transcribed text into input
    setInput(text);
  };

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
      console.log('Gospel loaded:', gospel ? 'YES (' + gospel.length + ' chars)' : 'NO');

      // Build conversation history
      const history = currentConversation.messages.map(msg => ({
        role: msg.role,
        content: msg.content
      }));

      // Call backend API with Gospel
      console.log('Sending to:', `${import.meta.env.VITE_BRIDGE_URL}/api/chat`);
      const response = await axios.post(`${import.meta.env.VITE_BRIDGE_URL}/api/chat`, {
        principal,
        message: userMessage,
        history: history,
        system_prompt: gospel  // TIA'S GOSPEL - her core identity!
      });
      console.log('Response:', response.data);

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
      saveCurrentConversation();
    } catch (error) {
      console.error('Chat error:', error);
      const errorMessages = [...newMessages, { role: 'assistant', content: 'Sorry, I encountered an error. Please try again.' }];
      setCurrentConversation(prev => ({ ...prev, messages: errorMessages }));
    } finally {
      setIsLoading(false);
    }
  };

  const handleStartNewConversation = () => {
    startNewConversation();
    setView('conversation');
  };

  const handleOpenConversation = (conv) => {
    openConversation(conv);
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
            onClick={handleStartNewConversation}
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
                  onClick={() => handleOpenConversation(conv)}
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
            onClick={handleStartNewConversation}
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
        {/* Voice Output Toggle */}
        <div className="mb-3 flex justify-end">
          <TiaVoiceOutput
            enabled={voiceOutputEnabled}
            onToggle={setVoiceOutputEnabled}
            latestMessage={currentConversation.messages[currentConversation.messages.length - 1]}
          />
        </div>

        <form onSubmit={sendMessage} className="flex gap-3">
          {/* Voice Input Button */}
          <VoiceInput
            onTranscription={handleVoiceTranscription}
            disabled={isLoading}
          />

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
