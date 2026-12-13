import React, { useCallback, useEffect, useState } from 'react';
import { FaPlus, FaTrash, FaSave, FaSpinner } from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import { notesList, noteSave, noteDelete } from '../../services/tia';

/**
 * Notes — Software Center #6. Stored in the canister, so a note survives a
 * reload, another tab, and the browser being wiped.
 */
const NotesSurface = () => {
  const { identity } = useAuth();
  const [notes, setNotes] = useState([]);
  const [activeId, setActiveId] = useState(null);
  const [title, setTitle] = useState('');
  const [body, setBody] = useState('');
  const [status, setStatus] = useState('Loading your notes…');
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    try {
      const rows = await notesList(identity);
      setNotes(rows);
      setStatus(rows.length ? `${rows.length} note${rows.length === 1 ? '' : 's'} in your account.` : 'No notes yet — write one.');
      return rows;
    } catch (e) {
      setStatus(`Could not load notes: ${e.message}`);
      return [];
    }
  }, [identity]);

  useEffect(() => {
    load();
  }, [load]);

  const open = (note) => {
    setActiveId(note.id);
    setTitle(note.title);
    setBody(note.body);
  };

  const startNew = () => {
    setActiveId(null);
    setTitle('');
    setBody('');
  };

  const save = async () => {
    if (!body.trim() && !title.trim()) {
      setStatus('Nothing to save yet.');
      return;
    }
    setBusy(true);
    try {
      const note = await noteSave(identity, activeId || '', title, body);
      setActiveId(note.id);
      await load();
      setStatus('Saved to the canister.');
    } catch (e) {
      setStatus(`Save failed: ${e.message}`);
    } finally {
      setBusy(false);
    }
  };

  const remove = async (id) => {
    try {
      await noteDelete(identity, id);
      if (activeId === id) startNew();
      await load();
      setStatus('Note deleted.');
    } catch (e) {
      setStatus(`Could not delete: ${e.message}`);
    }
  };

  return (
    <div className="h-full overflow-hidden bg-slate-950 text-slate-100 p-5 flex flex-col">
      <header className="flex items-center justify-between mb-3">
        <h2 className="text-xl font-bold">Notes</h2>
        <button onClick={startNew} className="flex items-center gap-2 bg-purple-700 hover:bg-purple-600 rounded px-3 py-1 text-sm">
          <FaPlus size={10} /> New note
        </button>
      </header>

      <div className="flex-1 grid grid-cols-1 md:grid-cols-3 gap-4 overflow-hidden">
        <aside className="md:col-span-1 overflow-y-auto space-y-1">
          {notes.map((note) => (
            <div
              key={note.id}
              className={`group flex items-center justify-between rounded px-2 py-2 cursor-pointer ${
                activeId === note.id ? 'bg-purple-900/50' : 'bg-slate-900 hover:bg-slate-800'
              }`}
              onClick={() => open(note)}
            >
              <div className="min-w-0">
                <div className="text-sm truncate">{note.title}</div>
                <div className="text-[11px] text-slate-500">
                  {new Date(Number(note.updated_at) / 1e6).toLocaleString()}
                </div>
              </div>
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  remove(note.id);
                }}
                className="text-red-400 opacity-0 group-hover:opacity-100 px-1"
                title="Delete"
              >
                <FaTrash size={10} />
              </button>
            </div>
          ))}
        </aside>

        <section className="md:col-span-2 flex flex-col">
          <input
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="Title"
            className="bg-slate-900 border border-slate-800 rounded px-3 py-2 mb-2"
          />
          <textarea
            value={body}
            onChange={(e) => setBody(e.target.value)}
            placeholder="Write it down…"
            className="flex-1 bg-slate-900 border border-slate-800 rounded px-3 py-2 font-mono text-sm resize-none"
          />
          <div className="flex items-center justify-between mt-2 text-xs text-slate-500">
            <span>{status}</span>
            <button onClick={save} disabled={busy} className="flex items-center gap-2 bg-slate-800 hover:bg-slate-700 rounded px-3 py-1 disabled:opacity-50">
              {busy ? <FaSpinner className="animate-spin" size={10} /> : <FaSave size={10} />} Save
            </button>
          </div>
        </section>
      </div>
    </div>
  );
};

export default NotesSurface;
