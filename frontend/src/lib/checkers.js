/**
 * Checkers — the Game Station's second board game, written here rather than
 * pulled from a package so the rules are testable in the repo.
 *
 * American checkers on an 8×8 board: men move and capture diagonally forward,
 * kings in all four directions, captures are compulsory and a jump must continue
 * while another is available, and a man that reaches the far row is crowned.
 * Red is the player (bottom, moving up); black is Tia (top, moving down).
 *
 * Every function is pure: a board in, a new board out. `legalMoves` is the only
 * way a move can be produced, so the UI and `chooseMove` cannot invent one.
 */

export const RED = 'r';
export const BLACK = 'b';

const DIRS = {
  r: [[-1, -1], [-1, 1]],
  b: [[1, -1], [1, 1]],
};

const inside = (r, c) => r >= 0 && r < 8 && c >= 0 && c < 8;

export function initialBoard() {
  const board = Array.from({ length: 8 }, () => Array(8).fill(null));
  for (let r = 0; r < 8; r += 1) {
    for (let c = 0; c < 8; c += 1) {
      if ((r + c) % 2 !== 1) continue;
      if (r < 3) board[r][c] = { color: BLACK, king: false };
      else if (r > 4) board[r][c] = { color: RED, king: false };
    }
  }
  return board;
}

const clone = (board) => board.map((row) => row.map((p) => (p ? { ...p } : null)));

function directionsFor(piece) {
  return piece.king ? [...DIRS.r, ...DIRS.b] : DIRS[piece.color];
}

/** Every complete capture chain from one square. A chain must be maximal. */
function captureChains(board, r, c, piece, isFirst) {
  const chains = [];
  const dirs = directionsFor(piece);
  for (const [dr, dc] of dirs) {
    const midR = r + dr;
    const midC = c + dc;
    const landR = r + 2 * dr;
    const landC = c + 2 * dc;
    if (!inside(landR, landC)) continue;
    const victim = board[midR][midC];
    if (!victim || victim.color === piece.color) continue;
    if (board[landR][landC]) continue;

    const next = clone(board);
    next[midR][midC] = null;
    const movesPiece = { ...piece };
    // A man that lands on the far row is crowned and its turn ends.
    const promoted =
      !movesPiece.king &&
      ((movesPiece.color === RED && landR === 0) || (movesPiece.color === BLACK && landR === 7));
    if (promoted) movesPiece.king = true;
    next[r][c] = null;
    next[landR][landC] = movesPiece;

    const head = { from: [r, c], to: [landR, landC], captured: [[midR, midC]], path: [[landR, landC]] };
    if (promoted) {
      chains.push(head);
      continue;
    }
    const continuations = captureChains(next, landR, landC, movesPiece, false);
    if (continuations.length) {
      continuations.forEach((cont) => {
        chains.push({
          from: [r, c],
          to: cont.to,
          captured: [...head.captured, ...cont.captured],
          path: [...head.path, ...cont.path],
        });
      });
    } else {
      chains.push(head);
    }
  }
  return chains;
}

export function legalMoves(board, color) {
  const captures = [];
  const quiet = [];
  for (let r = 0; r < 8; r += 1) {
    for (let c = 0; c < 8; c += 1) {
      const piece = board[r][c];
      if (!piece || piece.color !== color) continue;
      captures.push(...captureChains(board, r, c, piece, true));
      if (!piece.king) {
        for (const [dr, dc] of DIRS[color]) {
          const nr = r + dr;
          const nc = c + dc;
          if (inside(nr, nc) && !board[nr][nc]) {
            quiet.push({ from: [r, c], to: [nr, nc], captured: [], path: [[nr, nc]] });
          }
        }
      } else {
        for (const [dr, dc] of [...DIRS.r, ...DIRS.b]) {
          const nr = r + dr;
          const nc = c + dc;
          if (inside(nr, nc) && !board[nr][nc]) {
            quiet.push({ from: [r, c], to: [nr, nc], captured: [], path: [[nr, nc]] });
          }
        }
      }
    }
  }
  // Captures are compulsory: when one exists, it is the only legal move.
  return captures.length ? captures : quiet;
}

export function applyMove(board, move) {
  const next = clone(board);
  const piece = next[move.from[0]][move.from[1]];
  if (!piece) return next;
  next[move.from[0]][move.from[1]] = null;
  move.captured.forEach(([r, c]) => {
    next[r][c] = null;
  });
  const [toR, toC] = move.to;
  const promoted =
    !piece.king && ((piece.color === RED && toR === 0) || (piece.color === BLACK && toR === 7));
  next[toR][toC] = { color: piece.color, king: piece.king || promoted };
  return next;
}

export function pieceCount(board) {
  const counts = { r: 0, b: 0, rKings: 0, bKings: 0 };
  board.forEach((row) =>
    row.forEach((p) => {
      if (!p) return;
      counts[p.color] += 1;
      if (p.king) counts[`${p.color}Kings`] += 1;
    })
  );
  return counts;
}

/** null while the game runs, else the colour that has won ('r' | 'b' | 'draw'). */
export function winner(board, turn) {
  const counts = pieceCount(board);
  if (!counts.r) return BLACK;
  if (!counts.b) return RED;
  if (!legalMoves(board, turn).length) return turn === RED ? BLACK : RED;
  return null;
}

function evaluate(board) {
  let score = 0;
  board.forEach((row, r) => {
    row.forEach((p, c) => {
      if (!p) return;
      const base = p.king ? 175 : 100;
      // Advancement: a man closer to the far row is worth more, and the back two
      // rows are worth holding.
      const advance = p.color === RED ? (7 - r) * 2 : r * 2;
      const edge = c === 0 || c === 7 ? 4 : 0;
      score += (p.color === BLACK ? 1 : -1) * (base + advance + edge);
    });
  });
  return score;
}

function search(board, turn, depth, alpha, beta) {
  const won = winner(board, turn);
  if (won) {
    if (won === 'draw') return 0;
    // Prefer a win sooner and a loss later.
    return won === BLACK ? 100000 - depth : -100000 + depth;
  }
  if (depth === 0) return evaluate(board);
  const moves = legalMoves(board, turn);
  let best = turn === BLACK ? -Infinity : Infinity;
  for (const move of moves) {
    const next = applyMove(board, move);
    const value = search(next, turn === RED ? BLACK : RED, depth - 1, alpha, beta);
    if (turn === BLACK) {
      best = Math.max(best, value);
      alpha = Math.max(alpha, best);
    } else {
      best = Math.min(best, value);
      beta = Math.min(beta, best);
    }
    if (beta <= alpha) break;
  }
  return best;
}

/** Tia's move for `color` (black). Always one of `legalMoves`. */
export function chooseMove(board, color = BLACK, level = 'medium') {
  const moves = legalMoves(board, color);
  if (!moves.length) return null;
  const depth = level === 'easy' ? 2 : level === 'hard' ? 6 : 4;
  const scored = moves.map((move) => ({
    move,
    value: search(applyMove(board, move), color === RED ? BLACK : RED, depth - 1, -Infinity, Infinity),
  }));
  scored.sort((a, b) => (color === BLACK ? b.value - a.value : a.value - b.value));
  if (level === 'easy') {
    const pool = scored.slice(0, Math.max(1, Math.ceil(scored.length / 2)));
    return pool[Math.floor(Math.random() * pool.length)].move;
  }
  return scored[0].move;
}

/** Plain JSON for the canister (board + whose turn it is). */
export function serialize(board, turn = RED) {
  return {
    turn,
    board: board.map((row) => row.map((p) => (p ? `${p.color}${p.king ? 'K' : ''}` : null))),
  };
}

export function restore(state) {
  if (!state?.board) return { board: initialBoard(), turn: RED };
  const board = state.board.map((row) =>
    row.map((cell) => {
      if (!cell) return null;
      return { color: cell[0], king: cell[1] === 'K' };
    })
  );
  return { board, turn: state.turn === BLACK ? BLACK : RED };
}

export function squareName([r, c]) {
  return `${'abcdefgh'[c]}${8 - r}`;
}
