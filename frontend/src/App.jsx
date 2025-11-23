import React from 'react';
import { BrowserRouter as Router, Routes, Route, Navigate } from 'react-router-dom';
import { AuthProvider } from './contexts/AuthContext';
import { UserProvider } from './contexts/UserContext';
import { ConversationProvider } from './contexts/ConversationContext';
import Login from './pages/Login';
import Signup from './pages/Signup';
import MainApp from './pages/MainApp';
import ProtectedRoute from './components/ProtectedRoute';

function App() {
  return (
    <Router>
      <AuthProvider>
        <UserProvider>
          <ConversationProvider>
            <Routes>
              {/* Public Routes */}
              <Route path="/login" element={<Login />} />
              <Route path="/signup" element={<Signup />} />

              {/* Protected Routes */}
              <Route
                path="/app/*"
                element={
                  <ProtectedRoute>
                    <MainApp />
                  </ProtectedRoute>
                }
              />

              {/* Redirect root to app */}
              <Route path="/" element={<Navigate to="/app" replace />} />
            </Routes>
          </ConversationProvider>
        </UserProvider>
      </AuthProvider>
    </Router>
  );
}

export default App;
