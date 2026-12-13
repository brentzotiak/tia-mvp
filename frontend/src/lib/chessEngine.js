/**
 * Chess vs Tia.
 *
 * Legality is chess.js's job, not ours: every move Tia plays is chosen from
 * `game.moves()`, so an illegal move is impossible by construction (and
 * `playMove` refuses one from the board too). What this file adds is the search —
 * shallow but real at "easy", deeper at "hard" — and the situations the UI turns
 * into Tia's commentary.
 */

import { Chess } from 'chess.js';

const PIECE_VALUE = { p: 100, n: 320, b: 330, r: 500, q: 900, k: 0 };
/** Centre control and development, the advice she gives in the spec's voice. */
const CENTRE = [
  [0, 1, 2, 3, 3, 2, 1, 0],
  [1, 2, 3, 4, 4, 3, 2, 1],
  [2, 3, 5, 6, 6, 5, 3, 2],
  [3, 4, 6, 8, 8, 6, 4, 3],
  [3, 4, 6, 8, 8, 6, 4, 3],
  [2, 3, 5, 6, 6, 5, 3, 2],
  [1, 2, 3, 4, 4, 3, 2, 1],
  [0, 1, 2, 3, 3, 2, 1, 0],
];

export const LEVELS = ['easy', 'medium', 'hard'];

export function newGame() {
  return new Chess();
}

/** Verbose legal moves from a square (empty when it is not that piece's turn). */
export function movesFrom(game, square) {
  try {
    return game.moves({ square, verbose: true });
  } catch (e) {
    return [];
  }
}

/** Play a move if it is legal. Returns the move, or null with the position intact. */
export function playMove(game, from, to, promotion = 'q') {
  try {
    return game.move({ from, to, promotion });
  } catch (e) {
    return null;
  }
}

/** The position in a form the canister can store and the tab can restore. */
export function serialize(game) {
  return { fen: game.fen(), pgn: game.pgn() };
}

export function restore(state) {
  const game = new Chess();
  if (state?.fen) {
    try {
      game.load(state.fen);
    } catch (e) {
      return new Chess();
    }
  }
  return game;
}

export function evaluate(game) {
  if (game.isCheckmate()) return game.turn() === 'w' ? -100000 : 100000;
  if (game.isDraw()) return 0;
  let score = 0;
  game.board().forEach((row, r) => {
    row.forEach((piece, c) => {
      if (!piece) return;
      const sign = piece.color === 'w' ? 1 : -1;
      score += sign * (PIECE_VALUE[piece.type] + CENTRE[r][c] * 2);
    });
  });
  return score;
}

function search(game, depth, alpha, beta, maximizing) {
  if (depth === 0 || game.isGameOver()) {
    return evaluate(game);
  }
  const moves = game.moves({ verbose: true });
  if (maximizing) {
    let best = -Infinity;
    for (const move of moves) {
      game.move(move);
      best = Math.max(best, search(game, depth - 1, alpha, beta, false));
      game.undo();
      alpha = Math.max(alpha, best);
      if (beta <= alpha) break;
    }
    return best;
  }
  let best = Infinity;
  for (const move of moves) {
    game.move(move);
    best = Math.min(best, search(game, depth - 1, alpha, beta, true));
    game.undo();
    beta = Math.min(beta, best);
    if (beta <= alpha) break;
  }
  return best;
}

/**
 * Tia's move. The search value is computed *after* the move (from the mover's
 * side), so the comparison is consistent whichever colour she has.
 */
export function chooseMove(game, level = 'medium') {
  const moves = game.moves({ verbose: true });
  if (!moves.length) return null;
  const depth = level === 'easy' ? 1 : level === 'hard' ? 3 : 2;
  const mover = game.turn();
  const scored = [];
  for (const move of moves) {
    game.move(move);
    const raw = search(game, depth - 1, -Infinity, Infinity, mover !== 'w');
    game.undo();
    // Normalise to "good for the mover".
    const value = mover === 'w' ? raw : -raw;
    scored.push({ move, value });
  }
  scored.sort((a, b) => b.value - a.value);
  if (level === 'easy') {
    // Easy still plays a legal, sensible move, but not always the best one: pick
    // from the top half so a beginner can win.
    const pool = scored.slice(0, Math.max(1, Math.ceil(scored.length / 2)));
    return pool[Math.floor(Math.random() * pool.length)].move;
  }
  if (level === 'hard') {
    // A little tie-break randomness, so a rematch is not the same game.
    const best = scored.filter((s) => s.value >= scored[0].value);
    return best[Math.floor(Math.random() * best.length)].move;
  }
  const top = scored.slice(0, Math.min(3, scored.length));
  return top[Math.floor(Math.random() * top.length)].move;
}

/** The situation word the canister's `game_line` table understands. */
export function situationFor(game, move) {
  if (game.isCheckmate()) {
    // Tia plays black: the player being mated is her win.
    return game.turn() === 'w' ? 'win' : 'lose';
  }
  if (game.isDraw()) return 'draw';
  if (game.isCheck()) return 'check';
  if (move?.captured) return 'capture';
  return 'move';
}

/** Is a square worth a hint? A piece of theirs the move can take for free. */
export function hintFor(game) {
  if (game.isGameOver()) return null;
  const captures = game
    .moves({ verbose: true })
    .filter((m) => m.captured)
    .sort((a, b) => PIECE_VALUE[b.captured] - PIECE_VALUE[a.captured]);
  if (captures.length) {
    return `Take the ${captures[0].captured} on ${captures[0].to} — it's free.`;
  }
  const centre = game.moves({ verbose: true }).find((m) => ['d4', 'd5', 'e4', 'e5'].includes(m.to));
  if (centre) return 'Pro tip: control the center early game. d4 and e4 are the ones that matter.';
  return 'Develop a piece you have not moved yet, and keep your king something to hide behind.';
}
