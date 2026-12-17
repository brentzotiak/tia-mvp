import React, { useState, useEffect, useRef, useCallback } from 'react';
import {
  FaPlus, FaTimes, FaRobot, FaUser, FaPaperPlane, FaExternalLinkAlt,
  FaLock, FaGlobe, FaSyncAlt, FaBookOpen, FaLink, FaClipboardList,
} from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import { useConversation } from '../../contexts/ConversationContext';
import VoiceInput from '../common/VoiceInput';
import TiaVoiceOutput from '../common/TiaVoiceOutput';
import { parsePageCommands } from '../../lib/pageCommands';
import { htmlToText, isRelayable, relayEnabled, relayFetch, relayUrl, titleOf } from '../../lib/relay';
import { readStoredWidth, storeWidth, widthFromPointer } from '../../lib/chatPanel';
import {
  sendToTia, takeUiCommand, readPage, myApps, connectApp, disconnectApp,
  openTabs, saveOpenTabs, cacheStats,
} from '../../services/tia';

/**
 * Two kinds of tab, and the app sorts them out — the person never has to choose:
 *
 * - A READ tab is a public page. The canister fetched it, extracted the main
 *   content, and kept the links and forms. What is shown is the article, not a
 *   frame: nav bars, cookie banners and footers are already gone.
 * - An APP tab is an account surface (Gmail, X, Slack, a dashboard). The canister
 *   cannot read those — they answer strangers with an empty shell — so the tab
 *   says which service it is, what it needs, and offers to connect. Once connected
 *   Tia works it through the service's API instead of scraping a page.
 *
 * The ceiling is honest: an outcall returns bytes, and the page's JavaScript never
 * runs. When a page is a shell nobody can read, the tab says so and offers a real
 * tab, instead of showing a blank frame.
 */

const MAX_TABS = 5;
const emptyTab = (id) => ({
  id,
  kind: 'read',
  url: 'about:blank',
  title: 'New tab',
  page: null,
  service: null,
  label: null,
  loading: false,
  error: null,
});

const tabsFromStorage = () => {
  try {
    const saved = JSON.parse(localStorage.getItem('tia.browser.tabs') || 'null');
    if (Array.isArray(saved) && saved.length) {
      return saved.map((t) => ({ ...emptyTab(t.id), ...t, page: null, loading: false }));
    }
  } catch (e) {
    /* ignore a corrupt strip */
  }
  return [emptyTab(1)];
};

const BrowserTab = () => {
  const { principal, identity } = useAuth();
  const { currentConversation, setCurrentConversation, messagesEndRef, saveCurrentConversation } = useConversation();

  const [tabs, setTabs] = useState(tabsFromStorage);
  const [activeId, setActiveId] = useState(() => tabsFromStorage()[0]?.id ?? 1);
  const [urlInput, setUrlInput] = useState('');
  const [chatInput, setChatInput] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [voiceOutputEnabled, setVoiceOutputEnabled] = useState(false);
  const [apps, setApps] = useState([]);
  const [connectFor, setConnectFor] = useState(null);
  const [tokenInput, setTokenInput] = useState('');
  const [connectError, setConnectError] = useState('');
  const [stats, setStats] = useState(null);
  const [systemLine, setSystemLine] = useState('');
  const [showInventory, setShowInventory] = useState(false);

  const active = tabs.find((t) => t.id === activeId) || tabs[0];
  const nextId = useRef(Date.now());

  const patch = useCallback((id, changes) => {
    setTabs((prev) => prev.map((t) => (t.id === id ? { ...t, ...changes } : t)));
  }, []);

  // Remember the strip and load the app catalog once the person is known.
  useEffect(() => {
    const strip = tabs.map(({ id, kind, url, title, service, label }) => ({ id, kind, url, title, service, label }));
    localStorage.setItem('tia.browser.tabs', JSON.stringify(strip));
    if (identity) saveOpenTabs(identity, JSON.stringify(strip)).catch(() => {});
  }, [tabs, identity]);

  // The catalog is public information (what can be connected and what it needs),
  // so it loads even before a person signs in — demo mode included.
  useEffect(() => {
    myApps(identity).then(setApps).catch(() => setApps([]));
    cacheStats(identity).then(setStats).catch(() => setStats(null));
  }, [identity]);

  const refreshApps = useCallback(() => {
    myApps(identity).then(setApps).catch(() => {});
  }, [identity]);

  // --- tabs ---------------------------------------------------------------

  const addTab = () => {
    if (tabs.length >= MAX_TABS) {
      setSystemLine('Five tabs is the ceiling — close one first.');
      return;
    }
    nextId.current += 1;
    const tab = emptyTab(nextId.current);
    setTabs((prev) => [...prev, tab]);
    setActiveId(tab.id);
    setUrlInput('');
    setSystemLine('');
  };

  const closeTab = (id) => {
    if (tabs.length === 1) return;
    const rest = tabs.filter((t) => t.id !== id);
    setTabs(rest);
    if (activeId === id) setActiveId(rest[0].id);
  };

  // --- reading a page ------------------------------------------------------

  const load = async (id, rawUrl) => {
    const url = /^https?:\/\//i.test(rawUrl) ? rawUrl : `https://${rawUrl}`;
    patch(id, { loading: true, error: null, url });

    // Through the relay the page is fetched once by one server and rendered by this
    // browser in a frame — images, scripts, links and all — instead of being
    // flattened by the canister into text that half the time never arrives.
    if (relayEnabled() && isRelayable(url)) {
      try {
        const { html } = await relayFetch(url);
        const title = titleOf(html) || url;
        patch(id, {
          loading: false,
          kind: 'web',
          url,
          title,
          page: { title, text: htmlToText(html) },
          service: null,
          label: null,
        });
        return;
      } catch (relayError) {
        // The relay is one more server that can be down; the canister read is the
        // fallback, and its failure is the one worth showing.
        console.warn('Relay could not fetch the page, falling back to the canister:', relayError.message);
      }
    }

    try {
      const page = await readPage(identity, url);
      // Candid `opt text` arrives as [] or [value] in JS — never a bare string.
      const service = page.app_service?.[0] || null;
      if (page.mode === 'app') {
        const known = apps.find((a) => a.service === service);
        const label = known?.label || page.title || url;
        patch(id, {
          loading: false,
          kind: 'app',
          url: page.url,
          title: label,
          page,
          service,
          label,
        });
      } else {
        patch(id, {
          loading: false,
          kind: 'read',
          url: page.url,
          title: page.title || url,
          page,
          service: null,
          label: null,
        });
      }
      if (identity) cacheStats(identity).then(setStats).catch(() => {});
    } catch (err) {
      patch(id, { loading: false, error: err.message || 'That page could not be read.', url });
    }
  };

  // Google answers a bare fetch with a consent wall or an empty shell, so a
  // search goes to DuckDuckGo's server-rendered page instead: it returns real
  // links the reader can show. Anything with a dot and no space is a URL.
  const toTarget = (raw) => {
    const text = raw.trim();
    const looksLikeUrl = /^https?:\/\//i.test(text) || (/^[^\s]+\.[a-z]{2,}(\/|$)/i.test(text) && !text.includes(' '));
    if (looksLikeUrl) return /^https?:\/\//i.test(text) ? text : `https://${text}`;
    return `https://html.duckduckgo.com/html/?q=${encodeURIComponent(text)}`;
  };

  const navigate = (e) => {
    e?.preventDefault();
    if (!urlInput.trim() || !active) return;
    load(active.id, toTarget(urlInput));
    setUrlInput('');
  };

  const followLink = (href) => {
    if (!active) return;
    setUrlInput('');
    load(active.id, href);
  };

  // --- app tabs -----------------------------------------------------------

  const serviceFor = (service) => apps.find((a) => a.service === service) || null;
  const appConnected = (tab) => serviceFor(tab.service)?.connected;

  const submitToken = async () => {
    if (!connectFor || !tokenInput.trim()) return;
    setConnectError('');
    try {
      await connectApp(identity, connectFor, tokenInput.trim());
      setTokenInput('');
      setConnectFor(null);
      refreshApps();
      setSystemLine(`Connected — Tia can work ${serviceFor(connectFor)?.label || connectFor} through its API now.`);
    } catch (err) {
      setConnectError(err.message || 'That token was refused.');
    }
  };

  const dropConnection = async (service) => {
    try {
      await disconnectApp(identity, service);
      refreshApps();
      setSystemLine(`${serviceFor(service)?.label || service} disconnected.`);
    } catch (err) {
      setSystemLine(err.message || 'Could not disconnect.');
    }
  };

  // --- Tia ----------------------------------------------------------------

  const applyDirectives = (replyText, tabId) => {
    const actions = [];
    const re = /\[\[(open|tab|close):\s*([^\]]+)\]\]/gi;
    let m;
    while ((m = re.exec(replyText)) !== null) actions.push([m[1].toLowerCase(), m[2].trim()]);
    if (!actions.length) return 0;

    let target = tabId;
    for (const [kind, value] of actions) {
      if (kind === 'open') {
        // Nowhere open yet: use this tab. Otherwise open a new one, like a link.
        if (tabs.find((t) => t.id === target)?.url === 'about:blank') {
          load(target, value);
        } else if (tabs.length < MAX_TABS) {
          nextId.current += 1;
          const tab = { ...emptyTab(nextId.current), url: value, title: value };
          setTabs((prev) => [...prev, tab]);
          setActiveId(tab.id);
          target = tab.id;
          load(tab.id, value);
        } else {
          load(target, value);
        }
      } else if (kind === 'tab') {
        const idx = parseInt(value, 10);
        if (!Number.isNaN(idx) && tabs[idx - 1]) {
          setActiveId(tabs[idx - 1].id);
          target = tabs[idx - 1].id;
        }
      } else if (kind === 'close') {
        const idx = parseInt(value, 10);
        if (!Number.isNaN(idx) && tabs[idx - 1]) closeTab(tabs[idx - 1].id);
      }
    }
    return actions.length;
  };

  // Commands she can act on without a model. The parsing lives in
  // lib/pageCommands.js so it can be tested without a browser; this only carries
  // each request out on the tab that is in front of the person, in order.
  // Her column beside the page, resizable: the page keeps the space, this only
  // decides how much of it she takes. Remembered between visits.
  const [chatWidth, setChatWidth] = useState(() => readStoredWidth());
  const startResize = (e) => {
    e.preventDefault();
    const onMove = (ev) => {
      const next = widthFromPointer(ev.clientX, window.innerWidth);
      setChatWidth(next);
    };
    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      setChatWidth((w) => {
        storeWidth(w);
        return w;
      });
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  };

  const runPageCommand = (text) => {
    if (!active) return null;
    const cmds = parsePageCommands(text);
    if (!cmds.length) return null;
    const lines = [];
    for (const cmd of cmds) {
      if (cmd.kind === 'control') {
        if (!active.tiaMode) patch(active.id, { tiaMode: true });
        lines.push('Taken over — this tab is mine now.');
      } else if (cmd.kind === 'open') {
        load(active.id, cmd.target);
        lines.push(`Pulling up ${cmd.target.replace(/^https?:\/\//i, '')}. 💙`);
      } else if (cmd.kind === 'nextTab' && tabs.length > 1) {
        const i = tabs.findIndex((t) => t.id === activeId);
        const next = tabs[(i + 1) % tabs.length];
        setActiveId(next.id);
        lines.push(`Switched to ${next.title || 'the next tab'}.`);
      } else if (cmd.kind === 'closeTab' && tabs.length > 1) {
        closeTab(activeId);
        lines.push('Closed that tab.');
      } else if (cmd.kind === 'newTab') {
        addTab();
        lines.push('New tab.');
      }
    }
    return lines.length ? lines.join(' ') : null;
  };

  const sendChat = async () => {
    if (!chatInput.trim() || isLoading) return;
    const text = chatInput.trim();
    const acted = runPageCommand(text);
    // A page or tab command is answered here, in her voice, because the page is
    // what she is answering about. Sending it on to the canister only produced a
    // canned "not model-grounded yet" line beside a page that had already moved —
    // or, worse, beside a page that had not.
    if (acted) {
      const withUser = [...currentConversation.messages, { role: 'user', content: text }];
      setCurrentConversation((prev) => ({
        ...prev,
        messages: [...withUser, { role: 'assistant', content: acted }],
        updatedAt: Date.now(),
        title: prev.messages.length === 0 ? text.slice(0, 50) : prev.title,
      }));
      setChatInput('');
      setSystemLine(acted);
      saveCurrentConversation();
      return;
    }
    // With the frame, the page itself is not sent anywhere: her context is the URL,
    // the title and the words on it, cut to something a canister turn can carry.
    const pageText = active?.page?.text ? `\n\nPage text:\n${active.page.text}` : '';
    const context = active && active.url !== 'about:blank'
      ? `[On the page ${active.url}${active.page?.title ? ` — "${active.page.title}"` : ''}] ${text}${pageText}`
      : text;

    const withUser = [...currentConversation.messages, { role: 'user', content: context }];
    setCurrentConversation((prev) => ({ ...prev, messages: withUser, updatedAt: Date.now() }));
    setChatInput('');
    setIsLoading(true);
    try {
      const reply = await sendToTia(identity, context, {
        tab: 'browser',
        surface: '',
        page: active && active.url !== 'about:blank' ? active.url : '',
      });
      // A command the turn produced ("open:<workstation>:<argument>") is taken
      // once and turned into the same directive her words would carry.
      let command = null;
      try {
        const cmd = await takeUiCommand(identity);
        if (cmd && cmd.startsWith('open:')) {
          const rest = cmd.slice(5);
          const idx = rest.indexOf(':');
          const arg = idx >= 0 ? rest.slice(idx + 1) : '';
          if (/^https?:\/\//i.test(arg)) command = `open: ${arg}`;
        }
      } catch (e) {
        /* a missing command is not an error */
      }
      setCurrentConversation((prev) => ({
        ...prev,
        messages: [...withUser, { role: 'assistant', content: reply }],
        updatedAt: Date.now(),
        title: prev.messages.length === 0 ? text.slice(0, 50) : prev.title,
      }));
      saveCurrentConversation();
      // Tia drives only when this tab is hers. In USER mode her words never move
      // the page; the log says she wanted to, so it is not a silent surprise.
      const wantsMove = /\[\[(open|tab|close):/i.test(reply);
      if (active?.tiaMode) {
        const moved =
          applyDirectives(reply, active.id) +
          (command ? applyDirectives(`[[${command}]]`, active.id) : 0);
        if (moved) setSystemLine('Tia moved the page.');
      } else if (wantsMove || command) {
        setSystemLine('She moved to act on the page. Switch this tab to TIA to let her drive it.');
      }
    } catch (err) {
      setCurrentConversation((prev) => ({
        ...prev,
        messages: [...withUser, { role: 'assistant', content: `I couldn't reach the canister. ${err.message || ''}` }],
      }));
    } finally {
      setIsLoading(false);
    }
  };

  const openInRealTab = () => {
    if (active?.url && active.url !== 'about:blank') {
      window.open(active.url, '_blank', 'noopener,noreferrer');
    }
  };

  const toggleDriver = () => {
    if (!active) return;
    patch(active.id, { tiaMode: !active.tiaMode });
  };

  // --- rendering ----------------------------------------------------------

  const readerParagraphs = (text) => (text || '')
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line.length > 0)
    .map((line, i) => (
      <p key={i} className={line.length < 90 && /^[A-Z0-9]/.test(line) ? 'font-semibold text-lg mt-4' : 'leading-relaxed my-2'}>
        {line}
      </p>
    ));

  const appView = (tab) => {
    const known = serviceFor(tab.service);
    const label = known?.label || tab.label || tab.title || 'This app';
    const connected = known?.connected;
    const needs = known?.needs || 'an integration this canister does not have an adapter for yet';

    return (
      <div className="h-full overflow-auto bg-gray-50 p-8">
        <div className="max-w-xl mx-auto bg-white rounded-xl shadow-sm p-8">
          <div className="flex items-center gap-3 mb-4">
            <div className="w-10 h-10 rounded-lg bg-purple-100 flex items-center justify-center">
              <FaLock className="text-purple-600" />
            </div>
            <div>
              <h2 className="text-xl font-semibold">{label}</h2>
              <p className="text-sm text-gray-500 truncate max-w-sm">{tab.url}</p>
            </div>
          </div>

          <p className="text-sm text-gray-600 mb-4">
            This one is an app, not a page. It answers strangers with an empty shell, so
            reading the HTML would show you nothing — it needs your account, and it is
            worked through its API instead.
          </p>

          {connected ? (
            <div className="space-y-3">
              <div className="flex items-center gap-2 text-green-700 bg-green-50 rounded-lg p-3 text-sm">
                <FaCheck /> Connected
                {known?.connected_at ? (
                  <span className="text-green-600">
                    {' '}
                    {new Date(Number(known.connected_at) / 1e6).toLocaleDateString()}
                  </span>
                ) : null}
              </div>
              <p className="text-sm text-gray-600">
                Tia can read and act on {label} for you. Ask her in the box below.
              </p>
              <button
                onClick={() => dropConnection(tab.service)}
                className="text-sm text-red-600 hover:underline"
              >
                Disconnect {label}
              </button>
            </div>
          ) : (
            <div className="space-y-3">
              <p className="text-sm text-gray-700">
                <span className="font-medium">To turn this on:</span> {needs}.
              </p>
              {tab.service ? (
                connectFor === tab.service ? (
                  <div className="space-y-2">
                    <input
                      type="password"
                      value={tokenInput}
                      onChange={(e) => setTokenInput(e.target.value)}
                      placeholder={`Paste your ${label} token`}
                      className="w-full px-3 py-2 border rounded-lg text-sm"
                      autoComplete="off"
                    />
                    {connectError ? <p className="text-xs text-red-600">{connectError}</p> : null}
                    <p className="text-xs text-gray-500">
                      Stored in the canister for your account only. It is never shown again or
                      written to a log.
                    </p>
                    <div className="flex gap-2">
                      <button
                        onClick={submitToken}
                        className="px-4 py-2 bg-purple-600 text-white rounded-lg text-sm hover:bg-purple-700"
                      >
                        Connect
                      </button>
                      <button
                        onClick={() => { setConnectFor(null); setTokenInput(''); setConnectError(''); }}
                        className="px-4 py-2 bg-gray-100 rounded-lg text-sm"
                      >
                        Cancel
                      </button>
                    </div>
                  </div>
                ) : (
                  <button
                    onClick={() => { setConnectFor(tab.service); setConnectError(''); }}
                    className="px-4 py-2 bg-purple-600 text-white rounded-lg text-sm hover:bg-purple-700"
                  >
                    Connect {label}
                  </button>
                )
              ) : (
                <p className="text-sm text-gray-500">
                  No adapter for this host yet — it needs {needs}. The real-tab button still works.
                </p>
              )}
              <button
                onClick={openInRealTab}
                className="flex items-center gap-2 text-sm text-purple-700 hover:underline"
              >
                <FaExternalLinkAlt size={11} /> Open in a real tab
              </button>
            </div>
          )}
        </div>
      </div>
    );
  };

  const readView = (tab) => {
    if (tab.kind === 'web' && !tab.loading && !tab.error) {
      return (
        <div className="h-full bg-white flex flex-col">
          <div className="flex items-center gap-3 px-3 py-1.5 border-b bg-gray-50 text-xs">
            <span className="truncate font-medium text-gray-700">{tab.title}</span>
            <span className="ml-auto truncate text-gray-400 max-w-[40%]">{tab.url}</span>
            <button onClick={openInRealTab} className="text-purple-700 hover:underline whitespace-nowrap">
              Open in a real tab
            </button>
          </div>
          <iframe
            key={tab.url}
            title={tab.title || tab.url}
            src={relayUrl(tab.url)}
            className="flex-1 w-full border-0 bg-white"
            sandbox="allow-scripts allow-same-origin allow-forms allow-popups allow-popups-to-escape-sandbox"
            referrerPolicy="no-referrer"
          />
        </div>
      );
    }
    if (tab.loading) {
      return (
        <div className="h-full flex items-center justify-center bg-white">
          <div className="text-center text-gray-500">
            <FaSyncAlt className="animate-spin mx-auto mb-3" size={20} />
            <p className="text-sm">Reading {tab.url}…</p>
            <p className="text-xs text-gray-400 mt-1">The canister fetches it; nothing runs on your machine.</p>
          </div>
        </div>
      );
    }
    if (tab.error) {
      return (
        <div className="h-full flex items-center justify-center bg-white p-8">
          <div className="max-w-md text-center">
            <p className="text-gray-800 mb-2">{tab.error}</p>
            <p className="text-sm text-gray-500 mb-4">
              Some sites refuse a canister's request or need your account. A real tab will
              always work.
            </p>
            <button
              onClick={openInRealTab}
              className="px-5 py-2 bg-purple-600 text-white rounded-lg text-sm hover:bg-purple-700"
            >
              Open in a real tab
            </button>
          </div>
        </div>
      );
    }
    if (!tab.page) {
      return (
        <div className="h-full flex items-center justify-center bg-white p-8">
          <div className="max-w-md text-center text-gray-500">
            <FaGlobe className="mx-auto mb-3 text-purple-400" size={26} />
            <p className="text-lg mb-1">Where to?</p>
            <p className="text-sm">
              Type an address above. Public pages open as a clean read; apps that need your
              account become app tabs on their own.
            </p>
          </div>
        </div>
      );
    }

    const page = tab.page;
    return (
      <div className="h-full overflow-auto bg-white">
        <div className="max-w-3xl mx-auto px-8 py-6">
          <div className="flex items-center gap-2 text-xs text-gray-500 mb-2">
            {page.from_cache ? (
              <span className="bg-amber-50 text-amber-700 px-2 py-0.5 rounded">cached · no cycles spent</span>
            ) : (
              <span className="bg-green-50 text-green-700 px-2 py-0.5 rounded">fetched just now</span>
            )}
            <span>{Number(page.words)} words</span>
            <span className="truncate">{page.url}</span>
          </div>
          <h1 className="text-2xl font-semibold mb-1">{page.title}</h1>
          {page.note ? <p className="text-sm text-gray-600 mb-4">{page.note}</p> : null}

          <div className="text-gray-800 text-[15px]">{readerParagraphs(page.text)}</div>

          {(page.links?.length || page.forms?.length) ? (
            <div className="mt-8 border-t pt-4">
              <button
                onClick={() => setShowInventory((v) => !v)}
                className="flex items-center gap-2 text-sm text-purple-700"
              >
                <FaClipboardList size={12} />
                {showInventory ? 'Hide' : 'What can I click / what do these forms want'}
                <span className="text-gray-400">
                  ({page.links?.length || 0} links, {page.forms?.length || 0} forms)
                </span>
              </button>

              {showInventory ? (
                <div className="mt-4 grid gap-6 md:grid-cols-2">
                  <div>
                    <h3 className="text-xs uppercase tracking-wide text-gray-500 mb-2 flex items-center gap-1">
                      <FaLink size={10} /> Links
                    </h3>
                    <ul className="space-y-1 text-sm">
                      {(page.links || []).slice(0, 40).map((l, i) => (
                        <li key={i}>
                          <button
                            onClick={() => followLink(l.href)}
                            className="text-left text-purple-700 hover:underline truncate max-w-full"
                            title={l.href}
                          >
                            {l.text || l.href}
                          </button>
                        </li>
                      ))}
                    </ul>
                  </div>
                  <div>
                    <h3 className="text-xs uppercase tracking-wide text-gray-500 mb-2 flex items-center gap-1">
                      <FaBookOpen size={10} /> Forms
                    </h3>
                    {(page.forms || []).length === 0 ? (
                      <p className="text-sm text-gray-500">No forms on this page.</p>
                    ) : (
                      (page.forms || []).map((f, i) => (
                        <div key={i} className="mb-3 text-sm">
                          <p className="text-gray-600">
                            {f.method} {f.action || '(same page)'}
                          </p>
                          <ul className="list-disc ml-5 text-gray-700">
                            {f.fields.map((field, j) => (
                              <li key={j}>
                                <span className="font-mono text-xs">{field.name}</span>{' '}
                                <span className="text-gray-500">
                                  {field.kind}
                                  {field.placeholder ? ` · “${field.placeholder}”` : ''}
                                  {field.required ? ' · required' : ''}
                                </span>
                              </li>
                            ))}
                          </ul>
                          <p className="text-xs text-gray-400 mt-1">
                            A canister can't submit this — ask Tia, or use a real tab.
                          </p>
                        </div>
                      ))
                    )}
                  </div>
                </div>
              ) : null}
            </div>
          ) : null}
        </div>
      </div>
    );
  };

  return (
    <div className="h-full flex flex-col">
      {/* Tab strip: what Tia did is visible here as titles change */}
      <div className="flex items-center gap-1 bg-gray-100 px-2 pt-2 border-b overflow-x-auto">
        {tabs.map((tab) => (
          <div
            key={tab.id}
            onClick={() => setActiveId(tab.id)}
            className={`flex items-center gap-2 px-3 py-2 rounded-t cursor-pointer whitespace-nowrap ${
              activeId === tab.id ? 'bg-white shadow-sm' : 'bg-gray-200 hover:bg-gray-300'
            }`}
          >
            {tab.kind === 'app' ? <FaLock className="text-purple-600" size={10} /> : <FaGlobe className="text-gray-400" size={10} />}
            {tab.tiaMode ? <FaRobot className="text-purple-600" size={11} /> : null}
            {tab.loading ? <span className="animate-spin text-xs">⏳</span> : null}
            <span className="text-sm truncate max-w-[140px]">
              {tab.kind === 'app' ? tab.label || tab.title : tab.title}
            </span>
            {tabs.length > 1 ? (
              <button onClick={(e) => { e.stopPropagation(); closeTab(tab.id); }} className="hover:text-red-600">
                <FaTimes size={10} />
              </button>
            ) : null}
          </div>
        ))}
        {tabs.length < MAX_TABS ? (
          <button onClick={addTab} className="px-3 py-2 hover:bg-gray-300 rounded" title="New tab">
            <FaPlus size={11} />
          </button>
        ) : null}
      </div>

      {/* Address bar */}
      <form onSubmit={navigate} className="flex items-center gap-2 px-3 py-2 bg-white border-b">
        <input
          type="text"
          value={urlInput}
          onChange={(e) => setUrlInput(e.target.value)}
          placeholder="Enter an address — a page to read, or an app to connect"
          className="flex-1 px-4 py-2 border rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-600 text-sm"
        />
        <button
          type="submit"
          disabled={active?.loading}
          className="px-4 py-2 bg-purple-600 text-white rounded-lg hover:bg-purple-700 disabled:opacity-50 text-sm"
        >
          Go
        </button>
        <button
          type="button"
          onClick={openInRealTab}
          className="px-3 py-2 bg-gray-100 rounded-lg hover:bg-gray-200"
          title="Open in a real tab"
        >
          <FaExternalLinkAlt size={12} />
        </button>
        <button
          type="button"
          onClick={toggleDriver}
          className={`flex items-center gap-1 px-3 py-2 rounded-lg text-sm ${
            active?.tiaMode ? 'bg-purple-600 text-white' : 'bg-gray-100 hover:bg-gray-200'
          }`}
          title={active?.tiaMode ? 'Tia drives this tab' : 'You drive this tab'}
        >
          {active?.tiaMode ? <FaRobot size={11} /> : <FaUser size={11} />}
          {active?.tiaMode ? 'TIA' : 'USER'}
        </button>
      </form>

      {systemLine ? (
        <div className="px-4 py-1.5 bg-purple-50 text-purple-800 text-xs border-b">{systemLine}</div>
      ) : null}

      {/* Page and chat side by side: the page gets the width, Tia keeps a column */}
      <div className="flex-1 flex overflow-hidden">
        <div className="flex-1 overflow-hidden">
          {active?.kind === 'app' ? appView(active) : readView(active)}
        </div>

        {/* Drag to resize: the page keeps the space, she takes what is dragged. */}
        <div
          role="separator"
          aria-orientation="vertical"
          title="Drag to resize"
          onPointerDown={startResize}
          onDoubleClick={() => {
            setChatWidth(320);
            storeWidth(320);
          }}
          className="w-1.5 flex-shrink-0 cursor-col-resize bg-gray-100 hover:bg-purple-300 active:bg-purple-400 transition-colors"
        />

        {/* Chat: the same conversation as the chat tab, with this page in context */}
        <div className="flex-shrink-0 border-l flex flex-col bg-white" style={{ width: chatWidth }}>
        <div className="px-4 pt-2 flex items-center justify-between">
          <span className="text-xs text-gray-400">
            {stats ? `${stats.pages} page(s) cached · ${Number(stats.hits)} served from cache · ${Number(stats.miss)} fetched` : ''}
          </span>
          <TiaVoiceOutput
            enabled={voiceOutputEnabled}
            onToggle={setVoiceOutputEnabled}
            latestMessage={currentConversation.messages[currentConversation.messages.length - 1]}
          />
        </div>

        <div className="flex-1 overflow-y-auto px-4 py-2 space-y-2">
          {currentConversation.messages.length === 0 ? (
            <p className="text-gray-500 text-center py-6 text-sm">
              Ask Tia about this page — “what does this form want”, “open the third link”.
            </p>
          ) : (
            <>
              {currentConversation.messages.slice(-5).map((msg, i) => (
                <div key={i} className={`flex gap-2 ${msg.role === 'user' ? 'justify-end' : 'justify-start'}`}>
                  <div
                    className={`max-w-[80%] rounded-lg px-3 py-2 text-sm whitespace-pre-wrap ${
                      msg.role === 'user' ? 'bg-purple-600 text-white' : 'bg-gray-100'
                    }`}
                  >
                    {msg.content}
                  </div>
                </div>
              ))}
              {isLoading ? (
                <div className="flex gap-1 px-2">
                  <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" />
                  <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '0.1s' }} />
                  <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '0.2s' }} />
                </div>
              ) : null}
            </>
          )}
          <div ref={messagesEndRef} />
        </div>

        <div className="border-t p-3">
          <div className="flex gap-2">
            <VoiceInput onTranscription={setChatInput} disabled={isLoading} />
            <input
              type="text"
              value={chatInput}
              onChange={(e) => setChatInput(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && sendChat()}
              placeholder="Ask Tia about this page…"
              className="flex-1 px-4 py-2 border rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-600 text-sm"
              disabled={isLoading}
            />
            <button
              onClick={sendChat}
              disabled={!chatInput.trim() || isLoading}
              className="bg-purple-600 text-white px-4 py-2 rounded-lg hover:bg-purple-700 disabled:opacity-50"
            >
              <FaPaperPlane size={13} />
            </button>
          </div>
        </div>
      </div>
      </div>
    </div>
  );
};

const FaCheck = () => <span className="text-green-600">✓</span>;

export default BrowserTab;
