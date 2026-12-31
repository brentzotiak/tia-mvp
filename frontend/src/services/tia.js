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
  const Reminder = IDL.Record({
    id: IDL.Nat64,
    owner: IDL.Text,
    title: IDL.Text,
    at: IDL.Nat64,
    recurrence: IDL.Text,
    created_at: IDL.Nat64,
    done: IDL.Bool,
    fired_at: IDL.Opt(IDL.Nat64),
  });
  const CalendarEvent = IDL.Record({
    id: IDL.Nat64,
    owner: IDL.Text,
    title: IDL.Text,
    start: IDL.Nat64,
    end: IDL.Nat64,
    location: IDL.Text,
    notes: IDL.Text,
    created_at: IDL.Nat64,
  });
  const Note = IDL.Record({
    id: IDL.Text,
    title: IDL.Text,
    body: IDL.Text,
    updated_at: IDL.Nat64,
  });
  const FileInfo = IDL.Record({
    id: IDL.Text,
    name: IDL.Text,
    content_type: IDL.Text,
    bytes: IDL.Nat64,
    uploaded_at: IDL.Nat64,
    stored_in: IDL.Text,
  });
  const FileListing = IDL.Record({
    files: IDL.Vec(FileInfo),
    bytes_used: IDL.Nat64,
    bytes_limit: IDL.Nat64,
  });
  const WorkstationInfo = IDL.Record({
    id: IDL.Text,
    label: IDL.Text,
    requires: IDL.Opt(IDL.Text),
    cues: IDL.Vec(IDL.Text),
    opens: IDL.Nat64,
    section: IDL.Text,
    status: IDL.Text,
    note: IDL.Text,
  });
  const MemoryStats = IDL.Record({
    turns: IDL.Nat64,
    characters: IDL.Nat64,
    digest_lines: IDL.Nat64,
    proposals: IDL.Nat64,
    short_term_cap: IDL.Nat64,
  });
  const Proposal = IDL.Record({
    turn: IDL.Nat64,
    text: IDL.Text,
    score: IDL.Nat8,
    reason: IDL.Text,
  });
  const MemoryDetail = IDL.Record({
    turns: IDL.Vec(Turn),
    digest: IDL.Vec(IDL.Text),
    proposals: IDL.Vec(Proposal),
  });
  const CacheStats = IDL.Record({
    pages: IDL.Nat64,
    bytes: IDL.Nat64,
    oldest_at: IDL.Nat64,
    hits: IDL.Nat64,
    miss: IDL.Nat64,
  });
  // The brain seam's provider config and the visible spend cap.
  const BrainStatus = IDL.Record({
    configured: IDL.Bool,
    provider: IDL.Text,
    base_url: IDL.Text,
    model: IDL.Text,
    key_set: IDL.Bool,
    max_tokens: IDL.Nat32,
    daily_tokens_per_user: IDL.Nat64,
    timeout_ms: IDL.Nat32,
    max_input_chars: IDL.Nat32,
    ty_canister: IDL.Opt(IDL.Text),
    tokens_today: IDL.Nat64,
    calls_today: IDL.Nat64,
    tokens_total: IDL.Nat64,
    calls_total: IDL.Nat64,
    failures_total: IDL.Nat64,
    last_error: IDL.Opt(IDL.Text),
    seam: IDL.Text,
  });
  const BrainResult = IDL.Variant({ Ok: BrainStatus, Err: IDL.Text });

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

    // Music Studio: the saved rack
    vst_load: IDL.Func([], [IDL.Text], ['query']),
    vst_save: IDL.Func([IDL.Text], [IDL.Variant({ Ok: IDL.Text, Err: IDL.Text })], []),
    vst_command: IDL.Func([IDL.Text], [IDL.Variant({ Ok: IDL.Text, Err: IDL.Text })], []),

    // Notes
    notes_list: IDL.Func([], [IDL.Vec(Note)], ['query']),
    note_save: IDL.Func(
      [IDL.Text, IDL.Text, IDL.Text],
      [IDL.Variant({ Ok: Note, Err: IDL.Text })],
      []
    ),
    note_delete: IDL.Func([IDL.Text], [IDL.Variant({ Ok: IDL.Null, Err: IDL.Text })], []),

    // Tasks and Calendar (the events module)
    my_reminders: IDL.Func([], [IDL.Vec(Reminder)], ['query']),
    create_reminder: IDL.Func(
      [IDL.Text, IDL.Nat64, IDL.Text],
      [IDL.Variant({ Ok: Reminder, Err: IDL.Text })],
      []
    ),
    complete_reminder: IDL.Func(
      [IDL.Nat64],
      [IDL.Variant({ Ok: Reminder, Err: IDL.Text })],
      []
    ),
    cancel_reminder: IDL.Func([IDL.Nat64], [IDL.Variant({ Ok: IDL.Null, Err: IDL.Text })], []),
    my_events: IDL.Func([], [IDL.Vec(CalendarEvent)], ['query']),
    create_event: IDL.Func(
      [IDL.Text, IDL.Nat64, IDL.Nat64, IDL.Text, IDL.Text],
      [IDL.Variant({ Ok: CalendarEvent, Err: IDL.Text })],
      []
    ),

    // Game Station
    game_line: IDL.Func([IDL.Text, IDL.Text], [IDL.Text], ['query']),
    game_load: IDL.Func([], [IDL.Opt(IDL.Text)], ['query']),
    game_save: IDL.Func([IDL.Text, IDL.Text], [IDL.Variant({ Ok: IDL.Text, Err: IDL.Text })], []),
    game_record_result: IDL.Func(
      [IDL.Text, IDL.Text],
      [IDL.Variant({ Ok: IDL.Text, Err: IDL.Text })],
      []
    ),
    game_stats: IDL.Func([], [IDL.Text], ['query']),
    game_in_progress: IDL.Func([], [IDL.Opt(IDL.Vec(IDL.Text))], ['query']),

    // Files
    files_list: IDL.Func([], [FileListing], ['query']),
    upload_file: IDL.Func(
      [IDL.Text, IDL.Text, IDL.Vec(IDL.Nat8)],
      [IDL.Variant({ Ok: FileInfo, Err: IDL.Text })],
      []
    ),
    read_file: IDL.Func([IDL.Text], [IDL.Opt(IDL.Vec(IDL.Nat8))], ['query']),
    read_stored_file: IDL.Func(
      [IDL.Text],
      [IDL.Variant({ Ok: IDL.Vec(IDL.Nat8), Err: IDL.Text })],
      []
    ),
    delete_file: IDL.Func([IDL.Text], [IDL.Variant({ Ok: IDL.Null, Err: IDL.Text })], []),

    // Workstations and memory
    workstation_catalog: IDL.Func([], [IDL.Vec(WorkstationInfo)], ['query']),
    memory_stats: IDL.Func([], [MemoryStats], ['query']),
    memory_detail: IDL.Func([], [MemoryDetail], ['query']),
    clear_memories: IDL.Func([], [IDL.Variant({ Ok: IDL.Nat64, Err: IDL.Text })], []),

    recall_history: IDL.Func(
      [IDL.Text, IDL.Nat64],
      [IDL.Variant({ Ok: IDL.Vec(ArchivedTurn), Err: IDL.Text })],
      []
    ),
    archive_history: IDL.Func([IDL.Opt(IDL.Nat64)], [IDL.Variant({ Ok: IDL.Text, Err: IDL.Text })], []),

    // The brain seam (task #24): provider config + visible spend cap
    brain_status: IDL.Func([], [BrainStatus], ['query']),
    set_brain_config: IDL.Func(
      [
        IDL.Text,
        IDL.Text,
        IDL.Text,
        IDL.Opt(IDL.Text),
        IDL.Opt(IDL.Nat32),
        IDL.Opt(IDL.Nat64),
        IDL.Opt(IDL.Nat32),
        IDL.Opt(IDL.Text),
      ],
      [BrainResult],
      []
    ),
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

// --- Music Studio, Notes, Games, Files, Memory -----------------------------

export async function vstLoad(identity) {
  const actor = await getActor(identity);
  return actor.vst_load();
}

export async function vstSave(identity, state) {
  const actor = await getActor(identity);
  return unwrap(await actor.vst_save(typeof state === 'string' ? state : JSON.stringify(state)));
}

export async function vstCommand(identity, command) {
  const actor = await getActor(identity);
  return unwrap(await actor.vst_command(command));
}

export async function notesList(identity) {
  const actor = await getActor(identity);
  return actor.notes_list();
}

export async function noteSave(identity, id, title, body) {
  const actor = await getActor(identity);
  return unwrap(await actor.note_save(id, title, body));
}

export async function noteDelete(identity, id) {
  const actor = await getActor(identity);
  return unwrap(await actor.note_delete(id));
}

/** Tia's line for a board game event, from the canister's own table. */
export async function myReminders(identity) {
  const actor = await getActor(identity);
  return actor.my_reminders();
}

export async function createReminder(identity, title, at, recurrence = 'once') {
  const actor = await getActor(identity);
  return actor.create_reminder(title, BigInt(at), recurrence);
}

export async function completeReminder(identity, id) {
  const actor = await getActor(identity);
  return actor.complete_reminder(BigInt(id));
}

export async function cancelReminder(identity, id) {
  const actor = await getActor(identity);
  return actor.cancel_reminder(BigInt(id));
}

export async function myEvents(identity) {
  const actor = await getActor(identity);
  return actor.my_events();
}

export async function createEvent(identity, title, start, end, location = '', notes = '') {
  const actor = await getActor(identity);
  return actor.create_event(title, BigInt(start), BigInt(end), location, notes);
}

export async function gameLine(identity, kind, situation) {
  const actor = await getActor(identity);
  return actor.game_line(kind, situation);
}

export async function gameLoad(identity) {
  const actor = await getActor(identity);
  const saved = await actor.game_load();
  return saved.length ? saved[0] : null;
}

export async function gameSave(identity, kind, state) {
  const actor = await getActor(identity);
  return unwrap(await actor.game_save(kind, typeof state === 'string' ? state : JSON.stringify(state)));
}

export async function gameRecordResult(identity, kind, result) {
  const actor = await getActor(identity);
  return unwrap(await actor.game_record_result(kind, result));
}

export async function gameStats(identity) {
  const actor = await getActor(identity);
  return actor.game_stats();
}

export async function gameInProgress(identity) {
  const actor = await getActor(identity);
  const row = await actor.game_in_progress();
  return row.length ? row[0] : null;
}

export async function filesList(identity) {
  const actor = await getActor(identity);
  return actor.files_list();
}

export async function uploadFile(identity, name, contentType, bytes) {
  const actor = await getActor(identity);
  return unwrap(await actor.upload_file(name, contentType, bytes));
}

export async function readFile(identity, id, storedIn) {
  const actor = await getActor(identity);
  if (storedIn === 'file storage') {
    return unwrap(await actor.read_stored_file(id));
  }
  const data = await actor.read_file(id);
  return data.length ? data[0] : null;
}

export async function deleteFile(identity, id) {
  const actor = await getActor(identity);
  return unwrap(await actor.delete_file(id));
}

export async function workstationCatalog(identity) {
  const actor = await getActor(identity);
  return actor.workstation_catalog();
}

export async function memoryStats(identity) {
  const actor = await getActor(identity);
  return actor.memory_stats();
}

export async function memoryDetail(identity) {
  const actor = await getActor(identity);
  return actor.memory_detail();
}

export async function clearMemories(identity) {
  const actor = await getActor(identity);
  return unwrap(await actor.clear_memories());
}

// --- the brain seam: provider config and the visible spend cap --------------

export async function brainStatus(identity) {
  const actor = await getActor(identity);
  return actor.brain_status();
}

/**
 * Save the model provider (admin only). Empty optional fields are left out of
 * the update; an empty apiKey keeps the stored key, "clear" removes it.
 */
export async function setBrainConfig(identity, cfg) {
  const actor = await getActor(identity);
  const opt = (v, map = (x) => x) => (v === '' || v === null || v === undefined ? [] : [map(v)]);
  const keyMode = cfg.apiKeyMode || 'keep';
  const keyArg = keyMode === 'clear' ? [''] : keyMode === 'set' ? opt(cfg.apiKey) : [];
  const result = await actor.set_brain_config(
    cfg.provider || '',
    cfg.baseUrl || '',
    cfg.model || '',
    keyArg,
    opt(cfg.maxTokens, (v) => Number(v)),
    opt(cfg.dailyTokens, (v) => BigInt(v)),
    opt(cfg.timeoutMs, (v) => Number(v)),
    opt(cfg.tyCanister)
  );
  return unwrap(result);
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
  vstLoad,
  vstSave,
  vstCommand,
  notesList,
  noteSave,
  noteDelete,
  myReminders,
  createReminder,
  completeReminder,
  cancelReminder,
  myEvents,
  createEvent,
  gameLine,
  gameLoad,
  gameSave,
  gameRecordResult,
  gameStats,
  gameInProgress,
  filesList,
  uploadFile,
  readFile,
  deleteFile,
  workstationCatalog,
  memoryStats,
  memoryDetail,
  clearMemories,
  brainStatus,
  setBrainConfig,
};
