# REACT FRONTEND ARCHITECTURE

**Version:** 1.0
**Created:** 2025-11-22

---

## OVERVIEW

Complete specification for TIA's React frontend - the user-facing web application.

**Tech Stack:**
- React 18+
- React Router v6
- Context API (state management)
- Tailwind CSS (styling)
- Internet Identity (@dfinity/auth-client)
- @dfinity/agent (canister calls)
- PWA configuration

---

## APPLICATION STRUCTURE

### Directory Layout

```
frontend/
├── public/
│   ├── manifest.json         # PWA manifest
│   ├── service-worker.js     # PWA offline support
│   └── icons/               # App icons (various sizes)
│
├── src/
│   ├── components/          # Reusable UI components
│   │   ├── common/
│   │   │   ├── Button.jsx
│   │   │   ├── Input.jsx
│   │   │   ├── Modal.jsx
│   │   │   └── LoadingSpinner.jsx
│   │   │
│   │   ├── auth/
│   │   │   ├── InternetIdentityLogin.jsx
│   │   │   ├── EmailPasswordLogin.jsx
│   │   │   └── AuthProvider.jsx
│   │   │
│   │   ├── settings/
│   │   │   ├── SettingsPanel.jsx
│   │   │   ├── ProfileSettings.jsx
│   │   │   ├── TokenSettings.jsx
│   │   │   ├── SkillsSettings.jsx
│   │   │   ├── CapabilitiesSettings.jsx
│   │   │   ├── IntegrationsSettings.jsx
│   │   │   ├── LocalAccessSettings.jsx
│   │   │   ├── MemorySettings.jsx
│   │   │   └── AccountSettings.jsx
│   │   │
│   │   ├── tabs/
│   │   │   ├── BrowserTab.jsx
│   │   │   ├── ChatTab.jsx
│   │   │   ├── FilesTab.jsx
│   │   │   └── SoftwareTab.jsx
│   │   │
│   │   └── ui/
│   │       ├── TokenBalance.jsx
│   │       ├── StatusIndicator.jsx
│   │       ├── WorkflowProgress.jsx
│   │       └── VoiceControls.jsx
│   │
│   ├── contexts/
│   │   ├── AuthContext.jsx       # User authentication state
│   │   ├── UserContext.jsx       # User data, settings, balance
│   │   ├── ChatContext.jsx       # Chat history, active conversation
│   │   └── CanisterContext.jsx   # ICP canister connections
│   │
│   ├── hooks/
│   │   ├── useAuth.js            # Authentication logic
│   │   ├── useCanister.js        # Canister communication
│   │   ├── useTokenBalance.js    # Token management
│   │   ├── useVoice.js           # Voice input/output
│   │   └── useFileUpload.js      # File handling
│   │
│   ├── pages/
│   │   ├── Landing.jsx           # Public landing page
│   │   ├── Login.jsx             # Auth page
│   │   ├── App.jsx               # Main app (4 tabs)
│   │   ├── Settings.jsx          # Settings panel
│   │   └── NotFound.jsx          # 404 page
│   │
│   ├── services/
│   │   ├── canisterService.js    # ICP canister calls
│   │   ├── bridgeService.js      # Digital Ocean bridge
│   │   ├── authService.js        # Authentication
│   │   ├── stripeService.js      # Payment integration
│   │   └── storageService.js     # Local/cloud storage
│   │
│   ├── utils/
│   │   ├── encryption.js         # Encryption helpers
│   │   ├── validation.js         # Form validation
│   │   ├── formatting.js         # Data formatting
│   │   └── constants.js          # App constants
│   │
│   ├── styles/
│   │   ├── tailwind.css          # Tailwind imports
│   │   └── custom.css            # Custom styles
│   │
│   ├── App.jsx                   # Root component
│   ├── main.jsx                  # Entry point
│   └── router.jsx                # Route configuration
│
├── package.json
├── vite.config.js
├── tailwind.config.js
└── postcss.config.js
```

---

## ROUTING STRUCTURE

### Routes

```javascript
// src/router.jsx
import { createBrowserRouter } from 'react-router-dom';

const router = createBrowserRouter([
  {
    path: '/',
    element: <Landing />,
  },
  {
    path: '/login',
    element: <Login />,
  },
  {
    path: '/app',
    element: <ProtectedRoute><MainApp /></ProtectedRoute>,
    children: [
      {
        path: 'browser',
        element: <BrowserTab />,
      },
      {
        path: 'chat',
        element: <ChatTab />,
      },
      {
        path: 'files',
        element: <FilesTab />,
      },
      {
        path: 'software',
        element: <SoftwareTab />,
      },
    ],
  },
  {
    path: '/settings',
    element: <ProtectedRoute><Settings /></ProtectedRoute>,
  },
  {
    path: '*',
    element: <NotFound />,
  },
]);
```

---

## STATE MANAGEMENT

### Context Architecture

#### AuthContext

```javascript
// src/contexts/AuthContext.jsx
const AuthContext = createContext();

export const AuthProvider = ({ children }) => {
  const [user, setUser] = useState(null);
  const [principal, setPrincipal] = useState(null);
  const [isAuthenticated, setIsAuthenticated] = useState(false);
  const [authMethod, setAuthMethod] = useState(null); // 'ii' or 'email'

  const loginWithII = async () => {
    // Internet Identity login
  };

  const loginWithEmail = async (email, password) => {
    // Email/password login
  };

  const logout = async () => {
    // Logout and clear state
  };

  return (
    <AuthContext.Provider value={{
      user,
      principal,
      isAuthenticated,
      authMethod,
      loginWithII,
      loginWithEmail,
      logout,
    }}>
      {children}
    </AuthContext.Provider>
  );
};
```

#### UserContext

```javascript
// src/contexts/UserContext.jsx
const UserContext = createContext();

export const UserProvider = ({ children }) => {
  const [userData, setUserData] = useState(null);
  const [tokenBalance, setTokenBalance] = useState(0);
  const [settings, setSettings] = useState({
    profile: {},
    skills: [],
    capabilities: {},
    integrations: [],
  });

  const fetchUserData = async (principal) => {
    // Load from KIP WASM canister
  };

  const updateProfile = async (profile) => {
    // Update profile in canister
  };

  const updateSettings = async (newSettings) => {
    // Update settings in canister
  };

  return (
    <UserContext.Provider value={{
      userData,
      tokenBalance,
      settings,
      fetchUserData,
      updateProfile,
      updateSettings,
    }}>
      {children}
    </UserContext.Provider>
  );
};
```

#### ChatContext

```javascript
// src/contexts/ChatContext.jsx
const ChatContext = createContext();

export const ChatProvider = ({ children }) => {
  const [messages, setMessages] = useState([]);
  const [isLoading, setIsLoading] = useState(false);
  const [activeConversation, setActiveConversation] = useState(null);

  const sendMessage = async (text, voiceEnabled, videoEnabled) => {
    // Send to Manager canister
    // Get response
    // Update messages
  };

  const loadConversationHistory = async () => {
    // Load from KIP Memory
  };

  return (
    <ChatContext.Provider value={{
      messages,
      isLoading,
      activeConversation,
      sendMessage,
      loadConversationHistory,
    }}>
      {children}
    </ChatContext.Provider>
  );
};
```

---

## MAIN APPLICATION LAYOUT

### MainApp Component

```javascript
// src/pages/App.jsx
import { Outlet } from 'react-router-dom';

function MainApp() {
  return (
    <div className="h-screen flex flex-col">
      {/* Header */}
      <header className="bg-white border-b px-6 py-4 flex items-center justify-between">
        <div className="flex items-center gap-4">
          <button onClick={() => navigate('/settings')}>⚙️ Settings</button>
          <h1 className="text-2xl">✨💖 Tia ⭐✨</h1>
          <SearchBar />
          <StatusIndicator />
        </div>
        <div className="flex items-center gap-4">
          <TokenBalance />
          <button onClick={logout}>🚪 Logout</button>
        </div>
      </header>

      {/* Tab Navigation */}
      <nav className="bg-gray-100 px-6 py-2 flex gap-4">
        <TabButton to="/app/browser">Browser</TabButton>
        <TabButton to="/app/chat">Chat</TabButton>
        <TabButton to="/app/files">Files</TabButton>
        <TabButton to="/app/software">Software</TabButton>
      </nav>

      {/* Active Workflow Indicator (if any) */}
      {activeWorkflow && <WorkflowProgress workflow={activeWorkflow} />}

      {/* Tab Content */}
      <main className="flex-1 overflow-hidden">
        <Outlet /> {/* Renders active tab */}
      </main>
    </div>
  );
}
```

---

## TAB COMPONENTS

### 1. Browser Tab

```javascript
// src/components/tabs/BrowserTab.jsx
function BrowserTab() {
  const [tabs, setTabs] = useState([
    { id: 1, url: '', mode: 'user' }, // 🤖 Tia or 👤 You
  ]);
  const [activeTabId, setActiveTabId] = useState(1);

  return (
    <div className="h-full flex flex-col">
      {/* Sub-tabs (max 5) */}
      <div className="flex gap-2 p-2 border-b">
        {tabs.map(tab => (
          <div key={tab.id} className="flex items-center gap-2 px-3 py-1 bg-white border rounded">
            <button onClick={() => setActiveTabId(tab.id)}>
              Tab {tab.id}
            </button>
            <button onClick={() => toggleMode(tab.id)}>
              {tab.mode === 'tia' ? '🤖' : '👤'}
            </button>
            <button onClick={() => closeTab(tab.id)}>×</button>
          </div>
        ))}
        {tabs.length < 5 && (
          <button onClick={addTab}>+ New Tab</button>
        )}
      </div>

      {/* Browser View */}
      <div className="flex-1 relative">
        {/* If Tia mode: Show Tia working */}
        {/* If User mode: Normal browser */}
        <BrowserView tab={tabs.find(t => t.id === activeTabId)} />

        {/* Mini chat window (adjustable) */}
        <MiniChat className="absolute bottom-4 right-4 w-80 h-96" />
      </div>
    </div>
  );
}
```

### 2. Chat Tab

```javascript
// src/components/tabs/ChatTab.jsx
function ChatTab() {
  const { messages, sendMessage } = useContext(ChatContext);
  const [input, setInput] = useState('');

  return (
    <div className="h-full flex flex-col">
      {/* Search bar */}
      <div className="p-4 border-b">
        <input
          type="search"
          placeholder="🔍 Search conversations..."
          className="w-full px-4 py-2 border rounded"
        />
      </div>

      {/* Messages */}
      <div className="flex-1 overflow-y-auto p-4">
        {messages.map(msg => (
          <MessageBubble key={msg.id} message={msg} />
        ))}
      </div>

      {/* Input */}
      <div className="p-4 border-t">
        <div className="flex gap-2">
          <VoiceInputButton />
          <input
            type="text"
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyPress={(e) => e.key === 'Enter' && handleSend()}
            placeholder="Type a message..."
            className="flex-1 px-4 py-2 border rounded"
          />
          <FileUploadButton />
          <button onClick={handleSend}>Send</button>
        </div>
      </div>
    </div>
  );
}
```

### 3. Files Tab

```javascript
// src/components/tabs/FilesTab.jsx
function FilesTab() {
  const [activeSubTab, setActiveSubTab] = useState('local'); // local, cloud, kip

  return (
    <div className="h-full flex flex-col">
      {/* Sub-tabs */}
      <div className="flex gap-4 p-4 border-b">
        <button
          onClick={() => setActiveSubTab('local')}
          className={activeSubTab === 'local' ? 'font-bold' : ''}
        >
          Local Storage
        </button>
        <button
          onClick={() => setActiveSubTab('cloud')}
          className={activeSubTab === 'cloud' ? 'font-bold' : ''}
        >
          Cloud Storage
        </button>
        <button
          onClick={() => setActiveSubTab('kip')}
          className={activeSubTab === 'kip' ? 'font-bold' : ''}
        >
          KIP Memory
        </button>
      </div>

      {/* Content */}
      <div className="flex-1 overflow-y-auto p-4">
        {activeSubTab === 'local' && <LocalStorageView />}
        {activeSubTab === 'cloud' && <CloudStorageView />}
        {activeSubTab === 'kip' && <KIPMemoryView />}
      </div>
    </div>
  );
}
```

### 4. Software Tab

```javascript
// src/components/tabs/SoftwareTab.jsx
function SoftwareTab() {
  const [connectedPrograms, setConnectedPrograms] = useState([]);
  const [activeProgram, setActiveProgram] = useState(null);

  return (
    <div className="h-full flex">
      {/* Sidebar: Connected programs */}
      <div className="w-64 border-r p-4">
        <h3 className="font-bold mb-4">Connected Programs</h3>
        {connectedPrograms.map(program => (
          <div
            key={program.id}
            onClick={() => setActiveProgram(program)}
            className="p-2 hover:bg-gray-100 cursor-pointer"
          >
            {program.name}
          </div>
        ))}
      </div>

      {/* Main: Program view + chat */}
      <div className="flex-1 flex flex-col">
        {activeProgram ? (
          <>
            {/* Program window (screen capture or API) */}
            <div className="flex-1 bg-gray-50">
              <ProgramView program={activeProgram} />
            </div>

            {/* Chat below (adjustable divider) */}
            <Resizable defaultHeight="30%">
              <ChatInterface program={activeProgram} />
            </Resizable>
          </>
        ) : (
          <div className="flex-1 flex items-center justify-center text-gray-400">
            Select a program to begin
          </div>
        )}
      </div>
    </div>
  );
}
```

---

## SETTINGS PANEL

### Settings Layout

```javascript
// src/pages/Settings.jsx
function Settings() {
  const [activeSection, setActiveSection] = useState('profile');

  const sections = [
    'profile',
    'buy-tia',
    'skills',
    'capabilities',
    'integrations',
    'local-access',
    'tia-memory',
    'account',
  ];

  return (
    <div className="h-screen flex">
      {/* Sidebar */}
      <div className="w-64 bg-gray-100 p-4">
        <h2 className="text-2xl font-bold mb-6">⚙️ Settings</h2>
        {sections.map(section => (
          <button
            key={section}
            onClick={() => setActiveSection(section)}
            className={`w-full text-left px-4 py-2 rounded mb-2 ${
              activeSection === section ? 'bg-blue-500 text-white' : 'hover:bg-gray-200'
            }`}
          >
            {formatSectionName(section)}
          </button>
        ))}
      </div>

      {/* Content */}
      <div className="flex-1 p-8 overflow-y-auto">
        {activeSection === 'profile' && <ProfileSettings />}
        {activeSection === 'buy-tia' && <TokenSettings />}
        {activeSection === 'skills' && <SkillsSettings />}
        {activeSection === 'capabilities' && <CapabilitiesSettings />}
        {activeSection === 'integrations' && <IntegrationsSettings />}
        {activeSection === 'local-access' && <LocalAccessSettings />}
        {activeSection === 'tia-memory' && <MemorySettings />}
        {activeSection === 'account' && <AccountSettings />}
      </div>
    </div>
  );
}
```

---

## KEY FEATURES

### Token Balance Display

```javascript
// src/components/ui/TokenBalance.jsx
function TokenBalance() {
  const { tokenBalance } = useContext(UserContext);

  return (
    <div className="flex items-center gap-2 px-4 py-2 bg-blue-100 rounded">
      <span className="font-bold">{tokenBalance} TIA</span>
      <button onClick={() => navigate('/settings/buy-tia')}>+</button>
    </div>
  );
}
```

### Voice Controls

```javascript
// src/components/ui/VoiceControls.jsx
function VoiceControls() {
  const { startRecording, stopRecording, isRecording } = useVoice();

  return (
    <button
      onClick={isRecording ? stopRecording : startRecording}
      className={`p-3 rounded-full ${isRecording ? 'bg-red-500' : 'bg-blue-500'}`}
    >
      {isRecording ? '🔴' : '🎤'}
    </button>
  );
}
```

### Workflow Progress

```javascript
// src/components/ui/WorkflowProgress.jsx
function WorkflowProgress({ workflow }) {
  return (
    <div className="bg-yellow-100 px-6 py-2 flex items-center gap-4">
      <span>📋 {workflow.name}</span>
      <span>(Step {workflow.currentStep}/{workflow.totalSteps})</span>
      <div className="flex-1 bg-gray-200 rounded-full h-2">
        <div
          className="bg-blue-500 h-2 rounded-full"
          style={{ width: `${(workflow.currentStep / workflow.totalSteps) * 100}%` }}
        />
      </div>
    </div>
  );
}
```

---

## PWA CONFIGURATION

### manifest.json

```json
{
  "name": "Tia - AI Executive Assistant",
  "short_name": "Tia",
  "description": "Your AI executive assistant",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#ffffff",
  "theme_color": "#3b82f6",
  "icons": [
    {
      "src": "/icons/icon-192.png",
      "sizes": "192x192",
      "type": "image/png"
    },
    {
      "src": "/icons/icon-512.png",
      "sizes": "512x512",
      "type": "image/png"
    }
  ]
}
```

---

## RESPONSIVE DESIGN

### Mobile First

```css
/* Default: Mobile */
.main-app {
  flex-direction: column;
}

/* Tablet: 768px+ */
@media (min-width: 768px) {
  .main-app {
    /* Adjust layout */
  }
}

/* Desktop: 1024px+ */
@media (min-width: 1024px) {
  .main-app {
    /* Full desktop layout */
  }
}
```

---

## ERROR HANDLING

### Error Boundary

```javascript
// src/components/common/ErrorBoundary.jsx
class ErrorBoundary extends React.Component {
  state = { hasError: false, error: null };

  static getDerivedStateFromError(error) {
    return { hasError: true, error };
  }

  render() {
    if (this.state.hasError) {
      return (
        <div className="p-8 text-center">
          <h1>Something went wrong</h1>
          <button onClick={() => window.location.reload()}>
            Reload App
          </button>
        </div>
      );
    }

    return this.props.children;
  }
}
```

---

## NEXT STEPS

1. Set up Vite + React project
2. Install dependencies
3. Configure Tailwind CSS
4. Implement AuthContext
5. Integrate Internet Identity
6. Build main app layout
7. Implement 4 tabs
8. Build settings panel
9. Test canister connections
10. Deploy frontend

---

*Ready to build a beautiful, functional TIA frontend!*
