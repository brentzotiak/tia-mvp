import React, { useCallback, useEffect, useState } from 'react';
import { FaPlus, FaSpinner } from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import { myEvents, createEvent } from '../../services/tia';

/**
 * Calendar — Software Center #9. Events come from the same store Tia writes when
 * you say "put it on my calendar", grouped by day.
 */
const CalendarSurface = () => {
  const { identity } = useAuth();
  const [events, setEvents] = useState([]);
  const [title, setTitle] = useState('');
  const [start, setStart] = useState('');
  const [status, setStatus] = useState('Loading your calendar…');
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    try {
      const rows = await myEvents(identity);
      setEvents([...rows].sort((a, b) => Number(a.start) - Number(b.start)));
      setStatus(rows.length ? `${rows.length} event${rows.length === 1 ? '' : 's'}.` : 'Nothing on the calendar yet.');
      return rows;
    } catch (e) {
      setStatus(`Could not load the calendar: ${e.message}`);
      return [];
    }
  }, [identity]);

  useEffect(() => {
    load();
  }, [load]);

  const add = async () => {
    const text = title.trim();
    if (!text || !start) {
      setStatus('A title and a start time, and I can put it in.');
      return;
    }
    setBusy(true);
    try {
      const from = new Date(start).getTime() * 1_000_000;
      const result = await createEvent(identity, text, from, from + 3600 * 1_000_000_000, '', '');
      if (result.Err) throw new Error(result.Err);
      setTitle('');
      setStart('');
      await load();
      setStatus(`Added “${text}”.`);
    } catch (e) {
      setStatus(`Could not add it: ${e.message}`);
    } finally {
      setBusy(false);
    }
  };

  const byDay = events.reduce((acc, event) => {
    const day = new Date(Number(event.start) / 1e6).toLocaleDateString(undefined, {
      weekday: 'long',
      month: 'short',
      day: 'numeric',
    });
    acc[day] = acc[day] || [];
    acc[day].push(event);
    return acc;
  }, {});

  return (
    <div className="h-full overflow-y-auto bg-slate-950 text-slate-100 p-5">
      <h2 className="text-xl font-bold mb-3">Calendar</h2>

      <div className="flex flex-wrap gap-2 mb-4">
        <input
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          placeholder="What is it?"
          className="flex-1 min-w-[200px] bg-slate-900 border border-slate-800 rounded px-3 py-2 text-sm"
        />
        <input
          type="datetime-local"
          value={start}
          onChange={(e) => setStart(e.target.value)}
          className="bg-slate-900 border border-slate-800 rounded px-2 py-2 text-sm"
        />
        <button onClick={add} disabled={busy} className="flex items-center gap-2 bg-purple-700 hover:bg-purple-600 rounded px-3 py-2 text-sm disabled:opacity-50">
          {busy ? <FaSpinner className="animate-spin" size={10} /> : <FaPlus size={10} />} Add
        </button>
      </div>

      {!events.length && (
        <p className="text-sm text-slate-500">No events. Say “put lunch with Sam on my calendar Friday at noon” in chat and it lands here.</p>
      )}

      <div className="space-y-4">
        {Object.entries(byDay).map(([day, rows]) => (
          <section key={day}>
            <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-1">{day}</h3>
            <div className="space-y-1">
              {rows.map((event) => (
                <div key={String(event.id)} className="flex items-center gap-3 rounded border border-slate-800 bg-slate-900 px-3 py-2">
                  <span className="text-sm text-purple-300 w-16">
                    {new Date(Number(event.start) / 1e6).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
                  </span>
                  <span className="text-sm flex-1">{event.title}</span>
                  {event.location && <span className="text-[11px] text-slate-500">{event.location}</span>}
                </div>
              ))}
            </div>
          </section>
        ))}
      </div>

      <p className="mt-4 text-xs text-slate-500">{status}</p>
    </div>
  );
};

export default CalendarSurface;
