import React, { useCallback, useEffect, useState } from 'react';
import { FaPlus, FaCheck, FaTimes, FaSpinner } from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import { myReminders, createReminder, completeReminder, cancelReminder } from '../../services/tia';

/**
 * Task Manager — Software Center #8. These are the same reminders Tia creates
 * from chat ("remind me to …"), read back and worked here rather than a second
 * list that drifts from hers.
 */
const TasksSurface = () => {
  const { identity } = useAuth();
  const [tasks, setTasks] = useState([]);
  const [title, setTitle] = useState('');
  const [when, setWhen] = useState('');
  const [status, setStatus] = useState('Loading your tasks…');
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    try {
      const rows = await myReminders(identity);
      setTasks(rows);
      const open = rows.filter((r) => !r.done).length;
      setStatus(`${open} open, ${rows.length - open} done.`);
      return rows;
    } catch (e) {
      setStatus(`Could not load tasks: ${e.message}`);
      return [];
    }
  }, [identity]);

  useEffect(() => {
    load();
  }, [load]);

  const add = async () => {
    const text = title.trim();
    if (!text) return;
    setBusy(true);
    try {
      const at = when ? new Date(when).getTime() * 1_000_000 : (Date.now() + 24 * 3600 * 1000) * 1_000_000;
      const result = await createReminder(identity, text, at, 'once');
      if (result.Err) throw new Error(result.Err);
      setTitle('');
      setWhen('');
      await load();
      setStatus(`Added “${text}”.`);
    } catch (e) {
      setStatus(`Could not add it: ${e.message}`);
    } finally {
      setBusy(false);
    }
  };

  const complete = async (id) => {
    try {
      await completeReminder(identity, id);
      await load();
    } catch (e) {
      setStatus(`Could not complete it: ${e.message}`);
    }
  };

  const cancel = async (id) => {
    try {
      await cancelReminder(identity, id);
      await load();
    } catch (e) {
      setStatus(`Could not cancel it: ${e.message}`);
    }
  };

  return (
    <div className="h-full overflow-y-auto bg-slate-950 text-slate-100 p-5">
      <h2 className="text-xl font-bold mb-3">Task Manager</h2>

      <div className="flex flex-wrap gap-2 mb-4">
        <input
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          onKeyDown={(e) => e.key === 'Enter' && add()}
          placeholder="What needs doing?"
          className="flex-1 min-w-[200px] bg-slate-900 border border-slate-800 rounded px-3 py-2 text-sm"
        />
        <input
          type="datetime-local"
          value={when}
          onChange={(e) => setWhen(e.target.value)}
          className="bg-slate-900 border border-slate-800 rounded px-2 py-2 text-sm"
          title="When (optional, defaults to tomorrow)"
        />
        <button onClick={add} disabled={busy} className="flex items-center gap-2 bg-purple-700 hover:bg-purple-600 rounded px-3 py-2 text-sm disabled:opacity-50">
          {busy ? <FaSpinner className="animate-spin" size={10} /> : <FaPlus size={10} />} Add
        </button>
      </div>

      <div className="space-y-2">
        {tasks.length === 0 && <p className="text-sm text-slate-500">Nothing on the list. Add one above, or tell Tia “remind me to …”.</p>}
        {tasks.map((task) => (
          <div key={String(task.id)} className={`flex items-center justify-between rounded border px-3 py-2 ${task.done ? 'border-slate-800 opacity-50' : 'border-slate-700'}`}>
            <div>
              <div className={`text-sm ${task.done ? 'line-through' : ''}`}>{task.title}</div>
              <div className="text-[11px] text-slate-500">
                {new Date(Number(task.at) / 1e6).toLocaleString()}
                {task.recurrence && task.recurrence !== 'none' && task.recurrence !== 'once' ? ` · ${task.recurrence}` : ''}
              </div>
            </div>
            <div className="flex gap-2">
              {!task.done && (
                <button onClick={() => complete(task.id)} className="text-green-400 px-1" title="Complete">
                  <FaCheck size={12} />
                </button>
              )}
              <button onClick={() => cancel(task.id)} className="text-red-400 px-1" title="Cancel">
                <FaTimes size={12} />
              </button>
            </div>
          </div>
        ))}
      </div>

      <p className="mt-4 text-xs text-slate-500">{status}</p>
    </div>
  );
};

export default TasksSurface;
