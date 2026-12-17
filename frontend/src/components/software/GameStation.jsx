import React, { useCallback, useEffect, useRef, useState } from 'react';
import { FaChessKnight, FaPlay, FaSpinner, FaRedo, FaLightbulb, FaPaperPlane, FaTrophy } from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import {
  newGame, movesFrom, playMove, chooseMove as chooseChess, restore as restoreChess,
  serialize as serializeChess, situationFor, hintFor, LEVELS,
} from '../../lib/chessEngine';
import {
  RED, BLACK, initialBoard, legalMoves, applyMove, winner, chooseMove as chooseCheckers,
  serialize as serializeCheckers, restore as restoreCheckers, squareName,
} from '../../lib/checkers';
import {
  sendToTia, takeUiCommand, gameLine, gameLoad, gameSave, gameRecordResult, gameStats,
} from '../../services/tia';
import { requestSoftwareOpen, surfaceFromOpenCommand } from '../../lib/softwareOpen';

/**
 * Game Station — Software Center #10.
 *
 * Two kinds of game, both real:
 *  - Tia-led chat games, which are state machines in the canister, so the same
 *    round continues in the Chat tab and here;
 *  - Chess and Checkers on a board, legal moves only (chess.js / `lib/checkers`),
 *    with her commentary taken from the canister's own table.
 *
 * Nothing that does not work gets a tile: DOS/Doom, A Dark Room and `.ink` stories
 * need assets or a runtime that is not in this build, so they are named in the
 * status doc, not offered here.
 */

const CHAT_GAMES = [
  { id: '20q', name: '20 Questions', icon: '❓', trigger: "let's play 20 questions", blurb: 'She guesses, you answer yes or no.' },
  { id: 'trivia', name: 'Trivia', icon: '🧠', trigger: 'quiz me', blurb: 'Five questions, a score, and the fact behind each.' },
  { id: 'wyr', name: 'Would You Rather', icon: '🤔', trigger: 'would you rather', blurb: 'Impossible choices, five rounds.' },
  { id: 'madlibs', name: 'Mad Libs', icon: '📝', trigger: 'mad libs', blurb: 'You give the words, she reads the mess back.' },
  { id: 'adventure', name: 'Text Adventure', icon: '🏚️', trigger: 'text adventure', blurb: 'A house that should not be empty. Real rooms, real exits.' },
  { id: 'story', name: 'Story Collab', icon: '📖', trigger: "let's write a story", blurb: 'Alternate lines until it gets strange.' },
  { id: 'dnd', name: 'D&D Lite', icon: '🎲', trigger: 'be my dungeon master', blurb: 'A class, three scenes, and a roll each turn.' },
];

const PIECE_GLYPHS = {
  wp: '♙', wn: '♘', wb: '♗', wr: '♖', wq: '♕', wk: '♔',
  bp: '♟', bn: '♞', bb: '♝', br: '♜', bq: '♛', bk: '♚',
};

const FILES = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];

function useTiaLine(identity) {
  return useCallback(
    async (kind, situation, fallback) => {
      try {
        const line = await gameLine(identity, kind, situation);
        return line || fallback;
      } catch (e) {
        return fallback;
      }
    },
    [identity]
  );
}

// ---------------------------------------------------------------------------
// Chess
// ---------------------------------------------------------------------------

function ChessBoard({ identity, onExit }) {
  const [game, setGame] = useState(() => newGame());
  const [level, setLevel] = useState('medium');
  const [selected, setSelected] = useState(null);
  const [legal, setLegal] = useState([]);
  const [said, setSaid] = useState('Pick a piece. You are white; I am black.');
  const [thinking, setThinking] = useState(false);
  const [saved, setSaved] = useState(false);
  const line = useTiaLine(identity);
  const recorded = useRef(false);

  // Restore a saved game, if the canister has one.
  useEffect(() => {
    let live = true;
    (async () => {
      try {
        const raw = await gameLoad(identity);
        if (!raw || !live) return;
        const parsed = JSON.parse(raw);
        if (parsed.kind !== 'chess') return;
        const state = typeof parsed.state === 'string' ? JSON.parse(parsed.state) : parsed.state;
        setSaved(true);
        setGame(restoreChess(state));
        setSaid('Picked up where we left off.');
      } catch (e) {
        /* a missing save is not an error */
      }
    })();
    return () => {
      live = false;
    };
  }, [identity]);

  const persist = useCallback(
    async (nextGame) => {
      try {
        await gameSave(identity, 'chess', serializeChess(nextGame));
      } catch (e) {
        /* the game still plays; the save is best effort */
      }
    },
    [identity]
  );

  const finish = useCallback(
    async (finished) => {
      if (!finished.isGameOver() || recorded.current) return;
      recorded.current = true;
      const situation = situationFor(finished, null);
      const result = situation === 'win' ? 'win' : situation === 'lose' ? 'loss' : 'draw';
      try {
        await gameRecordResult(identity, 'chess', result);
      } catch (e) {
        /* counters are best effort */
      }
      setSaid(await line('chess', situation, result === 'win' ? 'GG! You got me this time 😤' : 'Checkmate! Better luck next time 😏'));
    },
    [identity, line]
  );

  const tiaMove = useCallback(
    async (current) => {
      setThinking(true);
      try {
        const move = chooseChess(current, level);
        if (!move) {
          await finish(current);
          return current;
        }
        const applied = playMove(current, move.from, move.to, move.promotion || 'q');
        const next = applied ? current : current;
        if (!applied) {
          setSaid('I could not find a legal move — that should not happen. Say reset and we start again.');
          return current;
        }
        await persist(current);
        const situation = situationFor(current, applied);
        const spoken = await line(
          'chess',
          situation,
          situation === 'capture' ? "Ooh nice! Didn't see that coming 👀" : 'Okay. Your move — I\'m watching 😏'
        );
        setSaid(spoken);
        if (current.isGameOver()) await finish(current);
        return next;
      } finally {
        setThinking(false);
      }
    },
    [finish, level, line, persist]
  );

  const onSquare = async (square) => {
    if (thinking || game.isGameOver()) return;
    const piece = game.get(square);
    if (selected) {
      const candidate = legal.find((m) => m.to === square);
      if (candidate) {
        setSelected(null);
        setLegal([]);
        const moved = playMove(game, selected, square, 'q');
        if (!moved) {
          setSaid('That move is not legal — nothing changed.');
          return;
        }
        setGame(game);
        const situation = situationFor(game, moved);
        setSaid(
          await line(
            'chess',
            situation,
            situation === 'capture' ? 'Ooh nice! Didn\'t see that coming 👀' : 'Your move 😏'
          )
        );
        await persist(game);
        if (game.isGameOver()) {
          await finish(game);
          return;
        }
        if (game.turn() === 'b') {
          // A short pause so her reply does not appear before the piece lands.
          setTimeout(() => tiaMove(game), 250);
        }
        return;
      }
      if (piece && piece.color === 'w') {
        setSelected(square);
        setLegal(movesFrom(game, square));
        return;
      }
      setSelected(null);
      setLegal([]);
      return;
    }
    if (piece && piece.color === 'w' && game.turn() === 'w') {
      setSelected(square);
      setLegal(movesFrom(game, square));
    }
  };

  const reset = async () => {
    recorded.current = false;
    const fresh = newGame();
    setGame(fresh);
    setSelected(null);
    setLegal([]);
    setSaid('New game. You are white — go on then 😏');
    setSaved(false);
    await persist(fresh);
  };

  const hint = async () => {
    const text = hintFor(game) || 'Nothing to suggest right now.';
    setSaid(text);
    await line('chess', 'hint', text);
  };

  const boardRows = game.board();
  const status = game.isCheckmate()
    ? game.turn() === 'w' ? 'Checkmate — Tia wins.' : 'Checkmate — you win!'
    : game.isDraw()
      ? 'Draw.'
      : game.isCheck()
        ? 'Check.'
        : `${game.turn() === 'w' ? 'Your' : "Tia's"} move`;

  return (
    <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div>
        <div className="grid grid-cols-8 rounded overflow-hidden border border-slate-700 select-none">
          {boardRows.map((row, r) =>
            row.map((piece, c) => {
              const square = `${FILES[c]}${8 - r}`;
              const dark = (r + c) % 2 === 1;
              const isSelected = selected === square;
              const isTarget = legal.some((m) => m.to === square);
              return (
                <button
                  key={square}
                  onClick={() => onSquare(square)}
                  className={`aspect-square flex items-center justify-center text-2xl md:text-3xl relative ${
                    dark ? 'bg-slate-700' : 'bg-slate-500'
                  } ${isSelected ? 'ring-2 ring-inset ring-purple-400' : ''}`}
                  title={square}
                >
                  <span className={piece?.color === 'w' ? 'text-white' : 'text-slate-950'}>
                    {piece ? PIECE_GLYPHS[`${piece.color}${piece.type}`] : ''}
                  </span>
                  {isTarget && <span className="absolute w-2 h-2 rounded-full bg-purple-400/80" />}
                </button>
              );
            })
          )}
        </div>
        <div className="flex items-center justify-between mt-2 text-xs text-slate-400">
          <span>{status}{saved ? ' · saved' : ''}</span>
          <div className="flex gap-2">
            <button onClick={hint} className="flex items-center gap-1 px-2 py-1 rounded bg-slate-800"><FaLightbulb size={10} /> Hint</button>
            <button onClick={reset} className="flex items-center gap-1 px-2 py-1 rounded bg-slate-800"><FaRedo size={10} /> Reset</button>
          </div>
        </div>
      </div>
      <div>
        <div className="flex items-center gap-2 mb-2 text-xs">
          <span className="text-slate-500">Tia:</span>
          {LEVELS.map((l) => (
            <button
              key={l}
              onClick={() => setLevel(l)}
              className={`px-2 py-1 rounded capitalize ${level === l ? 'bg-purple-700' : 'bg-slate-800'}`}
            >
              {l}
            </button>
          ))}
          {thinking && <FaSpinner className="animate-spin text-purple-400" />}
        </div>
        <div className="rounded-lg bg-slate-900 border border-slate-800 p-3 min-h-[92px] text-sm text-slate-200 whitespace-pre-wrap">
          {said}
        </div>
        <p className="text-[11px] text-slate-500 mt-2">
          Every move is checked against chess.js's legal move list, so she cannot play an illegal one. The position is saved to your account after each move.
        </p>
        <button onClick={onExit} className="mt-2 text-xs text-slate-400 hover:text-purple-300">← back to the Game Station</button>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Checkers
// ---------------------------------------------------------------------------

function CheckersBoard({ identity, onExit }) {
  const [state, setState] = useState(() => ({ board: initialBoard(), turn: RED }));
  const [level, setLevel] = useState('medium');
  const [selected, setSelected] = useState(null);
  const [legal, setLegal] = useState([]);
  const [said, setSaid] = useState('You are red, at the bottom. Captures are compulsory.');
  const [thinking, setThinking] = useState(false);
  const line = useTiaLine(identity);
  const recorded = useRef(false);

  useEffect(() => {
    let live = true;
    (async () => {
      try {
        const raw = await gameLoad(identity);
        if (!raw || !live) return;
        const parsed = JSON.parse(raw);
        if (parsed.kind !== 'checkers') return;
        const saved = typeof parsed.state === 'string' ? JSON.parse(parsed.state) : parsed.state;
        setState(restoreCheckers(saved));
        setSaid('Picked up where we left off.');
      } catch (e) {
        /* fine */
      }
    })();
    return () => {
      live = false;
    };
  }, [identity]);

  const persist = useCallback(
    async (next) => {
      try {
        await gameSave(identity, 'checkers', serializeCheckers(next.board, next.turn));
      } catch (e) {
        /* best effort */
      }
    },
    [identity]
  );

  const settle = useCallback(
    async (next) => {
      const won = winner(next.board, next.turn);
      if (!won) return false;
      if (recorded.current) return true;
      recorded.current = true;
      const result = won === RED ? 'win' : won === BLACK ? 'loss' : 'draw';
      try {
        await gameRecordResult(identity, 'checkers', result);
      } catch (e) {
        /* best effort */
      }
      setSaid(await line('checkers', result === 'win' ? 'win' : 'lose', result === 'win' ? 'GG! You got me this time 😤' : 'Got you 😏 Rematch?'));
      return true;
    },
    [identity, line]
  );

  const tiaTurn = useCallback(
    async (current) => {
      setThinking(true);
      try {
        const move = chooseCheckers(current.board, BLACK, level);
        if (!move) {
          await settle(current);
          return current;
        }
        const next = { board: applyMove(current.board, move), turn: RED };
        setState(next);
        await persist(next);
        setSaid(
          await line(
            'checkers',
            move.captured.length ? 'capture' : 'move',
            move.captured.length ? "Ooh, taking pieces. Didn't see that coming 👀" : 'Okay, your move. I\'m watching 😏'
          )
        );
        await settle(next);
        return next;
      } finally {
        setThinking(false);
      }
    },
    [level, line, persist, settle]
  );

  const onSquare = async ([r, c]) => {
    if (thinking || state.turn !== RED) return;
    if (selected) {
      const move = legal.find((m) => m.to[0] === r && m.to[1] === c);
      if (move) {
        setSelected(null);
        setLegal([]);
        const next = { board: applyMove(state.board, move), turn: BLACK };
        setState(next);
        await persist(next);
        setSaid(move.captured.length ? `You took ${move.captured.length}.` : 'Okay.');
        if (await settle(next)) return;
        setTimeout(() => tiaTurn(next), 200);
        return;
      }
      setSelected(null);
      setLegal([]);
      return;
    }
    const piece = state.board[r][c];
    if (piece && piece.color === RED) {
      setSelected([r, c]);
      setLegal(legalMoves(state.board, RED).filter((m) => m.from[0] === r && m.from[1] === c));
    }
  };

  const reset = async () => {
    recorded.current = false;
    const fresh = { board: initialBoard(), turn: RED };
    setState(fresh);
    setSelected(null);
    setLegal([]);
    setSaid('Fresh board. You are red.');
    await persist(fresh);
  };

  return (
    <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div>
        <div className="grid grid-cols-8 rounded overflow-hidden border border-slate-700 select-none">
          {state.board.map((row, r) =>
            row.map((piece, c) => {
              const dark = (r + c) % 2 === 1;
              const isSelected = selected && selected[0] === r && selected[1] === c;
              const isTarget = legal.some((m) => m.to[0] === r && m.to[1] === c);
              return (
                <button
                  key={`${r}-${c}`}
                  onClick={() => onSquare([r, c])}
                  className={`aspect-square flex items-center justify-center relative ${
                    dark ? 'bg-slate-700' : 'bg-slate-500'
                  } ${isSelected ? 'ring-2 ring-inset ring-purple-400' : ''}`}
                  title={squareName([r, c])}
                >
                  {piece && (
                    <span
                      className={`w-3/4 h-3/4 rounded-full border-2 ${
                        piece.color === RED
                          ? 'bg-red-600 border-red-300'
                          : 'bg-slate-950 border-slate-400'
                      } ${piece.king ? 'ring-2 ring-yellow-400' : ''}`}
                    />
                  )}
                  {isTarget && <span className="absolute w-2 h-2 rounded-full bg-purple-400/80" />}
                </button>
              );
            })
          )}
        </div>
        <div className="flex items-center justify-between mt-2 text-xs text-slate-400">
          <span>{state.turn === RED ? 'Your move' : "Tia's move"}</span>
          <button onClick={reset} className="flex items-center gap-1 px-2 py-1 rounded bg-slate-800"><FaRedo size={10} /> Reset</button>
        </div>
      </div>
      <div>
        <div className="flex items-center gap-2 mb-2 text-xs">
          <span className="text-slate-500">Tia:</span>
          {LEVELS.map((l) => (
            <button key={l} onClick={() => setLevel(l)} className={`px-2 py-1 rounded capitalize ${level === l ? 'bg-purple-700' : 'bg-slate-800'}`}>{l}</button>
          ))}
          {thinking && <FaSpinner className="animate-spin text-purple-400" />}
        </div>
        <div className="rounded-lg bg-slate-900 border border-slate-800 p-3 min-h-[92px] text-sm whitespace-pre-wrap">{said}</div>
        <p className="text-[11px] text-slate-500 mt-2">
          Captures are compulsory and a jump must continue while another is available — the move list comes from `lib/checkers`, which is tested.
        </p>
        <button onClick={onExit} className="mt-2 text-xs text-slate-400 hover:text-purple-300">← back to the Game Station</button>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Chat games
// ---------------------------------------------------------------------------

function ChatGamePanel({ identity, game, onClose }) {
  const [turns, setTurns] = useState([]);
  const [input, setInput] = useState('');
  const [busy, setBusy] = useState(false);
  const [launched, setLaunched] = useState(false);

  const send = async (text) => {
    if (!text.trim() || busy) return;
    const mine = text.trim();
    setInput('');
    setTurns((prev) => [...prev, { role: 'user', text: mine }]);
    setBusy(true);
    try {
      const reply = await sendToTia(identity, mine, {
        tab: 'software',
        surface: 'games',
        page: '',
      });
      try {
        const taken = await takeUiCommand(identity);
        const leave = surfaceFromOpenCommand(taken);
        if (leave && leave !== 'games') {
          requestSoftwareOpen(leave);
        }
      } catch (e) {
        /* the command is a hint, not the answer */
      }
      setTurns((prev) => [...prev, { role: 'tia', text: reply }]);
    } catch (e) {
      setTurns((prev) => [...prev, { role: 'tia', text: `I couldn't reach the game — ${e.message}` }]);
    } finally {
      setBusy(false);
    }
  };

  const start = async () => {
    setLaunched(true);
    await send(game.trigger);
  };

  return (
    <div className="rounded-lg border border-slate-800 bg-slate-900 p-4">
      <div className="flex items-center justify-between mb-2">
        <h4 className="font-semibold">{game.icon} {game.name}</h4>
        <div className="flex items-center gap-2">
          {!launched && (
            <button onClick={start} className="flex items-center gap-2 bg-purple-700 hover:bg-purple-600 rounded px-3 py-1 text-sm">
              <FaPlay size={10} /> Play here
            </button>
          )}
          <button
            onClick={onClose}
            title="Close this game"
            className="text-slate-500 hover:text-slate-200 px-1"
          >
            ✕
          </button>
        </div>
      </div>
      <p className="text-xs text-slate-400 mb-2">{game.blurb} — or say “{game.trigger}” in any chat.</p>
      {launched && (
        <>
          <div className="max-h-64 overflow-y-auto space-y-2 mb-2">
            {turns.map((t, i) => (
              <div key={i} className={`text-sm rounded px-2 py-1 whitespace-pre-wrap ${t.role === 'user' ? 'bg-slate-800 ml-8' : 'bg-fuchsia-950/50 mr-8'}`}>
                {t.role === 'tia' ? 'Tia: ' : ''}{t.text}
              </div>
            ))}
            {busy && <div className="text-xs text-slate-500">Tia is thinking…</div>}
          </div>
          <div className="flex gap-2">
            <input
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && send(input)}
              placeholder='answer, guess, or "stop"'
              className="flex-1 bg-slate-950 border border-slate-800 rounded px-2 py-1 text-sm"
            />
            <button onClick={() => send(input)} disabled={busy} className="px-2 rounded bg-purple-700 disabled:opacity-50">
              <FaPaperPlane size={12} />
            </button>
          </div>
        </>
      )}
    </div>
  );
}

// ---------------------------------------------------------------------------

const GameStation = () => {
  const { identity } = useAuth();
  const [screen, setScreen] = useState('grid'); // grid | chess | checkers
  const [stats, setStats] = useState({});
  const [openGame, setOpenGame] = useState(null);

  useEffect(() => {
    let live = true;
    (async () => {
      try {
        const raw = await gameStats(identity);
        if (live) setStats(JSON.parse(raw || '{}'));
      } catch (e) {
        /* counters are a nicety */
      }
    })();
    return () => {
      live = false;
    };
  }, [identity, screen]);

  if (screen === 'chess') {
    return (
      <div className="h-full overflow-y-auto bg-slate-950 text-slate-100 p-5">
        <h2 className="text-xl font-bold mb-3 flex items-center gap-2"><FaChessKnight /> Chess vs Tia</h2>
        <ChessBoard identity={identity} onExit={() => setScreen('grid')} />
      </div>
    );
  }
  if (screen === 'checkers') {
    return (
      <div className="h-full overflow-y-auto bg-slate-950 text-slate-100 p-5">
        <h2 className="text-xl font-bold mb-3">⛀ Checkers vs Tia</h2>
        <CheckersBoard identity={identity} onExit={() => setScreen('grid')} />
      </div>
    );
  }

  return (
    <div className="h-full overflow-y-auto bg-slate-950 text-slate-100 p-5">
      <header className="mb-4">
        <h2 className="text-2xl font-bold bg-gradient-to-r from-purple-400 to-pink-400 bg-clip-text text-transparent">Game Station</h2>
        <p className="text-sm text-slate-400">Tia plays. The chat games work anywhere; the boards play here.</p>
      </header>

      <section className="mb-6">
        <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Board games</h3>
        <div className="grid grid-cols-2 gap-3 max-w-lg">
          <button onClick={() => setScreen('chess')} className="p-4 rounded-lg bg-slate-900 border border-slate-800 hover:border-purple-500 text-left">
            <div className="text-3xl mb-1">♞</div>
            <div className="font-semibold">Chess</div>
            <div className="text-xs text-slate-400">Legal moves only · easy to hard</div>
            <div className="text-[11px] text-slate-500 mt-1">
              {stats.chess ? `${stats.chess} played · ${stats.chess_wins || 0} won` : 'No games yet'}
            </div>
          </button>
          <button onClick={() => setScreen('checkers')} className="p-4 rounded-lg bg-slate-900 border border-slate-800 hover:border-purple-500 text-left">
            <div className="text-3xl mb-1">⛀</div>
            <div className="font-semibold">Checkers</div>
            <div className="text-xs text-slate-400">Compulsory captures · kings</div>
            <div className="text-[11px] text-slate-500 mt-1">
              {stats.checkers ? `${stats.checkers} played · ${stats.checkers_wins || 0} won` : 'No games yet'}
            </div>
          </button>
        </div>
      </section>

      <section className="mb-6">
        <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Tia-led games — playable here or in any chat</h3>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {CHAT_GAMES.map((game) => (
            <div key={game.id}>
              <div className={`cursor-pointer ${openGame === game.id ? '' : 'opacity-100'}`}>
                {openGame === game.id ? (
                  // The panel is a live conversation: a click inside it must not
                  // reach a toggle, or "Play here" and Send would close the game
                  // they just opened. Closing is the panel's own × button.
                  <div onClick={(e) => e.stopPropagation()}>
                    <ChatGamePanel
                      identity={identity}
                      game={game}
                      onClose={() => setOpenGame(null)}
                    />
                  </div>
                ) : (
                  <div
                    onClick={() => setOpenGame(game.id)}
                    className="p-3 rounded-lg bg-slate-900 border border-slate-800 hover:border-purple-500"
                  >
                    <div className="font-medium">{game.icon} {game.name}</div>
                    <div className="text-xs text-slate-400">{game.blurb}</div>
                    <div className="text-[11px] text-slate-500 mt-1">say “{game.trigger}”</div>
                  </div>
                )}
              </div>
            </div>
          ))}
        </div>
      </section>

      <p className="text-[11px] text-slate-500 flex items-center gap-2">
        <FaTrophy size={10} /> Games are kept in the canister, so a round survives a reload.
        Doom/DOS, A Dark Room and .ink stories are not in this build — they need game assets and a runtime, so they are documented, not offered.
      </p>
    </div>
  );
};

export default GameStation;
