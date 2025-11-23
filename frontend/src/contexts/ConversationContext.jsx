import React, { createContext, useContext, useState, useEffect, useRef } from 'react';

const ConversationContext = createContext();

export const useConversation = () => {
  const context = useContext(ConversationContext);
  if (!context) {
    throw new Error('useConversation must be used within ConversationProvider');
  }
  return context;
};

export const ConversationProvider = ({ children }) => {
  const [currentConversation, setCurrentConversation] = useState({
    id: Date.now().toString(),
    title: 'New Conversation',
    messages: [],
    createdAt: Date.now(),
    updatedAt: Date.now()
  });
  const [conversations, setConversations] = useState([]);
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
    scrollToBottom
  };

  return (
    <ConversationContext.Provider value={value}>
      {children}
    </ConversationContext.Provider>
  );
};
