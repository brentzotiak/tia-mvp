/**
 * The app's single door to the Tia canister.
 *
 * The old tabs reached a Flask bridge over HTTP (`VITE_BRIDGE_URL`); that host is
 * gone, and the canister answers for itself now — `send_message` runs the ten
 * modules, `read_page` is the browser's reader fetch, `my_apps`/`connect_app` are
 * the account-bound surfaces. Every call here goes to khojj with the signed-in
 * identity, so a reply is Tia's and not a proxy's.
 */

import { Actor, HttpAgent } from '@dfinity/agent';

export const KIP_CANISTER_ID = 'khojj-syaaa-aaaao-a4uja-cai';
const HOST = 'https://ic0.app';

const idlFactory = ({ IDL }) => {
  const Modality = IDL.Variant({
    Text: IDL.Null,
    Voice: IDL.Null,
    Image: IDL.Null,
    File: IDL.Null,
    Command: IDL.Null,
  });
  const ChatMessage = IDL.Record({ content: IDL.Text, timestamp: IDL.Nat64 });

  const Turn = IDL.Record({ role: IDL.Text, text: IDL.Text, at: IDL.Nat64 });
  const ArchivedTurn = IDL.Record({ role: IDL.Text, text: IDL.Text, at: IDL.Nat64 });

  const PageLink = IDL.Record({ text: IDL.Text, href: IDL.Text });
  const FormField = IDL.Record({
    name: IDL.Text,
    kind: IDL.Text,
    placeholder: IDL.Text,
    required: IDL.Bool,
  });
  const PageForm = IDL.Record({
    action: IDL.Text,
    method: IDL.Text,
    fields: IDL.Vec(FormField),
    submit: IDL.Text,
  });
  const PageRead = IDL.Record({
    url: IDL.Text,
    title: IDL.Text,
    mode: IDL.Text,
    text: IDL.Text,
    words: IDL.Nat64,
    links: IDL.Vec(PageLink),
    forms: IDL.Vec(PageForm),
    app_service: IDL.Opt(IDL.Text),
    from_cache: IDL.Bool,
    fetched_at: IDL.Nat64,
    status: IDL.Nat16,
    note: IDL.Text,
  });
  const AppStatus = IDL.Record({
    service: IDL.Text,
    label: IDL.Text,
    connected: IDL.Bool,
    connected_at: IDL.Nat64,
    needs: IDL.Text,
  });
  const CacheStats = IDL.Record({
    pages: IDL.Nat64,
    bytes: IDL.Nat64,
    oldest_at: IDL.Nat64,
    hits: IDL.Nat64,
    miss: IDL.Nat64,
  });

  return IDL.Service({
    send_message: IDL.Func(
      [IDL.Text, Modality, IDL.Vec(IDL.Record({}))],
      [IDL.Variant({ Ok: ChatMessage, Err: IDL.Text })],
      []
    ),
    get_history: IDL.Func([], [IDL.Vec(Turn)], ['query']),
    get_gospel_version: IDL.Func([], [IDL.Text], ['query']),

    read_page: IDL.Func([IDL.Text], [IDL.Variant({ Ok: PageRead, Err: IDL.Text })], []),
    take_ui_command: IDL.Func([], [IDL.Opt(IDL.Text)], []),
    page_inventory: IDL.Func([IDL.Text], [IDL.Opt(PageRead)], ['query']),
    browser_cache_stats: IDL.Func([], [CacheStats], ['query']),
    browser_clear_cache: IDL.Func([], [IDL.Nat64], []),
    my_apps: IDL.Func([], [IDL.Vec(AppStatus)], ['query']),
    connect_app: IDL.Func([IDL.Text, IDL.Text], [IDL.Variant({ Ok: IDL.Text, Err: IDL.Text })], []),
    disconnect_app: IDL.Func([IDL.Text], [IDL.Variant({ Ok: IDL.Text, Err: IDL.Text })], []),
    open_tabs: IDL.Func([], [IDL.Text], ['query']),
    save_open_tabs: IDL.Func([IDL.Text], [IDL.Variant({ Ok: IDL.Null, Err: IDL.Text })], []),

    recall_history: IDL.Func(
      [IDL.Text, IDL.Nat64],
      [IDL.Variant({ Ok: IDL.Vec(ArchivedTurn), Err: IDL.Text })],
      []
    ),
    archive_history: IDL.Func([IDL.Opt(IDL.Nat64)], [IDL.Variant({ Ok: IDL.Text, Err: IDL.Text })], []),
  });
};

let cached = { actor: null, principal: null };

/** One actor per signed-in principal — the agent holds the identity. */
export async function getActor(identity) {
  const principalKey = identity ? identity.getPrincipal().toText() : 'anonymous';
  if (cached.actor && cached.principal === principalKey) return cached.actor;
  const agent = new HttpAgent({ host: HOST, identity });
  // Never fetch a root key against mainnet: it would trust the wrong replica.
  const actor = Actor.createActor(idlFactory, { agent, canisterId: KIP_CANISTER_ID });
  cached = { actor, principal: principalKey };
  return actor;
}

function unwrap(result) {
  if (!result) throw new Error('No answer from the canister.');
  if ('Err' in result) throw new Error(result.Err);
  return result.Ok;
}

/** Tia's reply to one message. Same call the live app makes. */
export async function sendToTia(identity, text) {
  const actor = await getActor(identity);
  const reply = unwrap(await actor.send_message(text, { Text: null }, []));
  return reply.content;
}

/** The browser's reader fetch: text, links, forms, mode, cache flag. */
export async function readPage(identity, url) {
  const actor = await getActor(identity);
  return unwrap(await actor.read_page(url));
}

/** The UI command her last reply produced, if any: one-shot. */
export async function takeUiCommand(identity) {
  const actor = await getActor(identity);
  const cmd = await actor.take_ui_command();
  return cmd.length ? cmd[0] : null;
}

export async function cachedPage(identity, url) {
  const actor = await getActor(identity);
  const page = await actor.page_inventory(url);
  return page.length ? page[0] : null;
}

export async function myApps(identity) {
  const actor = await getActor(identity);
  return actor.my_apps();
}

export async function connectApp(identity, service, token) {
  const actor = await getActor(identity);
  return unwrap(await actor.connect_app(service, token));
}

export async function disconnectApp(identity, service) {
  const actor = await getActor(identity);
  return unwrap(await actor.disconnect_app(service));
}

export async function openTabs(identity) {
  const actor = await getActor(identity);
  return actor.open_tabs();
}

export async function saveOpenTabs(identity, tabsJson) {
  const actor = await getActor(identity);
  return actor.save_open_tabs(tabsJson);
}

export async function cacheStats(identity) {
  const actor = await getActor(identity);
  return actor.browser_cache_stats();
}

export async function clearCache(identity) {
  const actor = await getActor(identity);
  return actor.browser_clear_cache();
}

export async function recallHistory(identity, needle, limit = 20) {
  const actor = await getActor(identity);
  return unwrap(await actor.recall_history(needle, limit));
}

export default {
  sendToTia,
  takeUiCommand,
  readPage,
  cachedPage,
  myApps,
  connectApp,
  disconnectApp,
  openTabs,
  saveOpenTabs,
  cacheStats,
  clearCache,
  recallHistory,
};
