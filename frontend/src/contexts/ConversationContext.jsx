import React, { createContext, useContext, useState, useEffect, useRef } from 'react';
import { useAuth } from './AuthContext';

const ConversationContext = createContext();

export const useConversation = () => {
  const context = useContext(ConversationContext);
  if (!context) {
    throw new Error('useConversation must be used within ConversationProvider');
  }
  return context;
};

export const ConversationProvider = ({ children }) => {
  const { principal, isDemoMode } = useAuth();

  const [currentConversation, setCurrentConversation] = useState({
    id: Date.now().toString(),
    title: 'New Conversation',
    messages: [],
    createdAt: Date.now(),
    updatedAt: Date.now()
  });
  const [conversations, setConversations] = useState([]);
  const messagesEndRef = useRef(null);

  // Get storage key based on principal (namespaced per user)
  const getStorageKey = () => {
    if (!principal) return null;
    return `tia_conversations_${principal}`;
  };

  // Load conversations for current principal
  useEffect(() => {
    const storageKey = getStorageKey();
    if (!storageKey) {
      // No principal yet, clear conversations
      setConversations([]);
      return;
    }

    const saved = localStorage.getItem(storageKey);
    if (saved) {
      try {
        const loadedConversations = JSON.parse(saved);
        setConversations(loadedConversations);
        console.log(`✅ Loaded ${loadedConversations.length} conversations for ${principal}`);
      } catch (e) {
        console.error('Failed to load conversations:', e);
        setConversations([]);
      }
    } else {
      // No saved conversations for this principal
      setConversations([]);
      console.log(`✅ No existing conversations for ${principal} (fresh start)`);
    }

    // Start fresh conversation when principal changes
    setCurrentConversation({
      id: Date.now().toString(),
      title: 'New Conversation',
      messages: [],
      createdAt: Date.now(),
      updatedAt: Date.now()
    });
  }, [principal]);

  // Save conversations to localStorage (namespaced by principal)
  useEffect(() => {
    const storageKey = getStorageKey();
    if (!storageKey) return;

    localStorage.setItem(storageKey, JSON.stringify(conversations));
  }, [conversations, principal]);

  const scrollToBottom = () => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  };

  useEffect(() => {
    scrollToBottom();
  }, [currentConversation.messages]);

  const addMessage = (message) => {
    setCurrentConversation(prev => ({
      ...prev,
      messages: [...prev.messages, message],
      updatedAt: Date.now()
    }));
  };

  const updateMessages = (messages) => {
    setCurrentConversation(prev => ({
      ...prev,
      messages: messages,
      updatedAt: Date.now()
    }));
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
  };

  const openConversation = (conv) => {
    setCurrentConversation(conv);
  };

  const saveCurrentConversation = () => {
    setConversations(prev => {
      const existing = prev.findIndex(c => c.id === currentConversation.id);
      if (existing >= 0) {
        const newList = [...prev];
        newList[existing] = currentConversation;
        return newList;
      }
      return [currentConversation, ...prev].slice(0, 10);
    });
  };

  const clearAllConversations = () => {
    // Clear from state
    setConversations([]);
    setCurrentConversation({
      id: Date.now().toString(),
      title: 'New Conversation',
      messages: [],
      createdAt: Date.now(),
      updatedAt: Date.now()
    });

    // Clear from localStorage for current principal
    const storageKey = getStorageKey();
    if (storageKey) {
      localStorage.removeItem(storageKey);
      console.log(`✅ Cleared conversations for ${principal}`);
    }
  };

  const value = {
    currentConversation,
    setCurrentConversation,
    conversations,
    setConversations,
    messagesEndRef,
    addMessage,
    updateMessages,
    startNewConversation,
    openConversation,
    saveCurrentConversation,
    clearAllConversations,
    scrollToBottom
  };

  return (
    <ConversationContext.Provider value={value}>
      {children}
    </ConversationContext.Provider>
  );
};
