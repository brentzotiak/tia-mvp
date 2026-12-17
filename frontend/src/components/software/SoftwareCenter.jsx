import React, { useEffect, useState } from 'react';
import { FaArrowLeft, FaLock } from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import { workstationCatalog } from '../../services/tia';
import { writeSoftwareSurface } from '../../lib/surfaceContext';
import { honourSoftwareOpen } from '../../lib/softwareOpen';
import MusicStudio from './MusicStudio';
import GameStation from './GameStation';
import NotesSurface from './NotesSurface';
import TasksSurface from './TasksSurface';
import CalendarSurface from './CalendarSurface';

/**
 * The Software Center — the spec's ten workstations (`ui-flows-archive-2.txt`
 * line 4682). The grid is served by the canister's own catalog, so what it says
 * about a surface (ready, or what it would need) is the same answer Tia gives
 * when you ask her to open it. A tile that is not ready says so and does nothing;
 * there are no dead Play buttons. Chat open commands always clear/replace: a
 * gated Excel or Image Editor ask returns to the grid instead of leaking the
 * previous studio.
 */

const ICONS = {
  music_studio: '🎹',
  excel: '📊',
  pdf: '📄',
  image: '🎨',
  vector: '✏️',
  notes: '📝',
  drawing: '🖌️',
  tasks: '✅',
  calendar: '📅',
  games: '🎮',
};

const FALLBACK = [
  { id: 'music_studio', label: 'Music Studio', status: 'ready', note: 'The WebAudio rack.' },
  { id: 'excel', label: 'Excel', status: 'needs', note: 'Needs a spreadsheet engine.' },
  { id: 'pdf', label: 'PDF Tools', status: 'needs', note: 'Needs a PDF library.' },
  { id: 'image', label: 'Image Editor', status: 'needs', note: 'Not built.' },
  { id: 'vector', label: 'Vector Generator', status: 'needs', note: 'Not built.' },
  { id: 'notes', label: 'Notes', status: 'ready', note: 'Notes in the canister.' },
  { id: 'drawing', label: 'Drawing', status: 'needs', note: 'Not built.' },
  { id: 'tasks', label: 'Task Manager', status: 'ready', note: 'Your reminders.' },
  { id: 'calendar', label: 'Calendar', status: 'ready', note: 'Your events.' },
  { id: 'games', label: 'Game Station', status: 'ready', note: 'Games with Tia.' },
];

const SURFACES = {
  music_studio: MusicStudio,
  games: GameStation,
  notes: NotesSurface,
  tasks: TasksSurface,
  calendar: CalendarSurface,
};

const SoftwareCenter = () => {
  const { identity } = useAuth();
  const [tiles, setTiles] = useState([]);
  const [open, setOpen] = useState(null);
  const [source, setSource] = useState('loading');

  // Tia can open a surface from the chat: her reply comes with `open:<surface>`,
  // the chat tab parks it here, and this tab honours it on arrival. Without this
  // she could say "Game Station is open" while the screen never moved.
  // Keep `tia.software.surface` in sync so chat turns report the open tile (#14).
  // Always clear the parked key — even for excel/image — so a needs tile cannot
  // leave Music Studio (or the previous take) stuck on screen.
  useEffect(() => {
    const honour = (id) => {
      try {
        localStorage.removeItem('tia.software.open');
      } catch (e) {
        /* storage blocked */
      }
      const next = honourSoftwareOpen(id, SURFACES);
      setOpen(next);
      writeSoftwareSurface(next);
    };
    try {
      const requested = localStorage.getItem('tia.software.open');
      if (requested) honour(requested);
    } catch (e) {
      /* storage blocked: nothing to honour */
    }
    const onOpen = (event) => honour(event.detail);
    window.addEventListener('tia-open-surface', onOpen);
    return () => window.removeEventListener('tia-open-surface', onOpen);
  }, []);

  useEffect(() => {
    writeSoftwareSurface(open);
  }, [open]);

  useEffect(() => {
    let live = true;
    (async () => {
      try {
        const rows = await workstationCatalog(identity);
        if (!live) return;
        setTiles(rows.filter((r) => r.section === 'software'));
        setSource('canister');
      } catch (e) {
        if (live) {
          setTiles(FALLBACK);
          setSource('fallback');
        }
      }
    })();
    return () => {
      live = false;
    };
  }, [identity]);

  if (open && SURFACES[open]) {
    const Surface = SURFACES[open];
    return (
      <div className="h-full flex flex-col">
        <div className="flex items-center gap-3 px-4 py-2 bg-slate-900 border-b border-slate-800 text-slate-300">
          <button onClick={() => setOpen(null)} className="flex items-center gap-2 text-sm hover:text-purple-300">
            <FaArrowLeft size={11} /> Software Center
          </button>
          <span className="text-sm text-slate-500">
            {tiles.find((t) => t.id === open)?.label}
          </span>
        </div>
        <div className="flex-1 min-h-0">
          <Surface />
        </div>
      </div>
    );
  }

  return (
    <div className="h-full overflow-y-auto bg-slate-950 text-slate-100 p-6">
      <header className="mb-6">
        <h1 className="text-2xl font-bold bg-gradient-to-r from-purple-400 to-pink-400 bg-clip-text text-transparent">
          Software Center
        </h1>
        <p className="text-sm text-slate-400 mt-1">
          Ten workstations. The ones that work open; the rest say what they need.
        </p>
      </header>

      <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-5 gap-3">
        {tiles.map((tile) => {
          const ready = tile.status === 'ready' && SURFACES[tile.id];
          return (
            <button
              key={tile.id}
              onClick={() => ready && setOpen(tile.id)}
              disabled={!ready}
              title={tile.note}
              className={`text-left rounded-xl border p-4 transition ${
                ready
                  ? 'bg-slate-900 border-slate-700 hover:border-purple-500 hover:bg-slate-800'
                  : 'bg-slate-900/50 border-slate-800 cursor-not-allowed'
              }`}
            >
              <div className="text-3xl">{ICONS[tile.id] || '🧩'}</div>
              <div className="font-semibold mt-2 flex items-center gap-1">
                {tile.label}
                {!ready && <FaLock size={9} className="text-slate-600" />}
              </div>
              <div className={`text-[11px] mt-1 ${ready ? 'text-slate-400' : 'text-slate-600'}`}>
                {ready ? tile.note : `Needs work — ${tile.note}`}
              </div>
              {ready && (
                <div className="text-[11px] text-purple-400 mt-2">
                  {tile.opens ? `opened ${tile.opens}×` : 'open'}
                </div>
              )}
            </button>
          );
        })}
      </div>

      <p className="mt-6 text-xs text-slate-500">
        {source === 'canister'
          ? 'This list comes from the canister, so it matches what Tia will open when you ask her.'
          : 'Showing the built-in list — the canister could not be reached from this tab.'}
      </p>
    </div>
  );
};

export default SoftwareCenter;
