import React, { useState } from 'react';
import { useNavigate, useLocation } from 'react-router-dom';
import { useAuth } from '../../contexts/AuthContext';
import { useConversation } from '../../contexts/ConversationContext';
import { FaPaperPlane, FaArrowLeft, FaPlus, FaSearch } from 'react-icons/fa';
import VoiceInput from '../common/VoiceInput';
import { sendToTia, takeUiCommand } from '../../services/tia';
import { musicStudioBridge } from '../../lib/musicStudioBridge';
import { currentSurfaceContext } from '../../lib/surfaceContext';
import TiaVoiceOutput from '../common/TiaVoiceOutput';

const ChatTab = () => {
  const navigate = useNavigate();
  const location = useLocation();
  const { principal, identity } = useAuth();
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
  // The spec's game mode: her text gets its own colour while a game is running,
  // and the command that says so arrives through the same one-shot channel the
  // browser tab uses.
  const [gameKind, setGameKind] = useState(null);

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
      // Tia answers from the canister itself: `send_message` runs the ten
      // modules (gospel, scripture, safety, memories), so no bridge in between.
      // Pass the open tab/surface so `active` matches the chrome (#14).
      const reply = await sendToTia(
        identity,
        userMessage,
        currentSurfaceContext({ pathname: location.pathname })
      );
      try {
        const command = await takeUiCommand(identity);
        if (command && command.startsWith('game:')) {
          const kind = command.slice(5);
          setGameKind(kind === 'none' ? null : kind);
          if (kind && kind !== 'none') {
            try { localStorage.setItem('tia.software.open', 'games'); } catch (e) { /* storage blocked */ }
            window.dispatchEvent(new CustomEvent('tia-open-surface', { detail: 'games' }));
            navigate('/app/software');
          }
        }
        // Music Studio: beat:reload parks kits; vst:… already wrote the rack —
        // open the studio and fire the matching reload so Chat is not kit-only.
        const studio = musicStudioBridge(command);
        if (studio) {
          try { localStorage.setItem('tia.software.open', studio.open); } catch (e) { /* storage blocked */ }
          window.dispatchEvent(new CustomEvent('tia-open-surface', { detail: studio.open }));
          for (const name of studio.events) {
            window.dispatchEvent(
              name.startsWith('tia-vst')
                ? new CustomEvent(name, { detail: studio.command })
                : new Event(name)
            );
          }
          navigate('/app/software');
        } else if (command && command.startsWith('open:')) {
          // "open:<surface>:<what was said>" — move the real tab, not always Software.
          const surface = command.split(':')[1];
          const appTabs = {
            browser: '/app/browser',
            files: '/app/files',
            chat: '/app/chat',
            scripture: '/app/scripture',
          };
          if (surface === 'settings') {
            window.dispatchEvent(new Event('tia-open-settings'));
          } else if (surface && appTabs[surface]) {
            navigate(appTabs[surface]);
          } else if (surface) {
            try { localStorage.setItem('tia.software.open', surface); } catch (e) { /* storage blocked */ }
            window.dispatchEvent(new CustomEvent('tia-open-surface', { detail: surface }));
            navigate('/app/software');
          }
        }
      } catch (e) {
        /* a missing command is not an error */
      }

      // Add Tia's response
      const updatedMessages = [...newMessages, { role: 'assistant', content: reply }];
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

      {/* Game mode banner */}
      {gameKind && (
        <div className="px-4 py-2 text-xs bg-fuchsia-100 text-fuchsia-900 border-b border-fuchsia-200 flex items-center justify-between">
          <span>🎮 Game in progress — {gameKind === '20q' ? '20 Questions' : gameKind}. Say “stop” when you're done.</span>
          <button onClick={() => setGameKind(null)} className="text-fuchsia-700 hover:underline">dismiss</button>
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
                      : gameKind
                        ? 'bg-fuchsia-50 text-fuchsia-950 ring-1 ring-fuchsia-200'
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
