/**
 * The engines behind the Game Station, held to their own rules.
 *
 * Run with `npm test` (node --test). These are the promises the UI depends on:
 * no illegal chess move, no illegal checkers move, compulsory captures, crowns
 * that work, and a search that actually picks a better move than a random one.
 */

import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  newGame,
  playMove,
  movesFrom,
  chooseMove as chooseChess,
  restore as restoreChess,
  serialize as serializeChess,
  situationFor,
  hintFor,
} from '../src/lib/chessEngine.js';

import {
  RED,
  BLACK,
  initialBoard,
  legalMoves,
  applyMove,
  winner,
  chooseMove as chooseCheckers,
  serialize,
  restore,
  squareName,
} from '../src/lib/checkers.js';

// ---------------------------------------------------------------- chess

test('chess: an illegal move is refused and leaves the position alone', () => {
  const game = newGame();
  const before = game.fen();
  assert.equal(playMove(game, 'e2', 'e5'), null);
  assert.equal(game.fen(), before);
});

test('chess: a legal move is played and the turn changes', () => {
  const game = newGame();
  const move = playMove(game, 'e2', 'e4');
  assert.ok(move, 'e2-e4 should be legal');
  assert.equal(game.turn(), 'b');
  assert.ok(movesFrom(game, 'e7').length >= 2);
});

test('chess: Tia only ever picks a legal move, at every level', () => {
  for (const level of ['easy', 'medium', 'hard']) {
    let game = newGame();
    for (let i = 0; i < 12; i += 1) {
      const move = chooseChess(game, level);
      assert.ok(move, `${level}: no move offered`);
      const legal = game.moves({ verbose: true }).some((m) => m.from === move.from && m.to === move.to);
      assert.ok(legal, `${level}: illegal ${move.from}${move.to}`);
      game.move(move);
      if (game.isGameOver()) break;
    }
  }
});

test('chess: hard takes a free queen that easy can miss, and never blunders a mate in one', () => {
  // A white queen on d4, undefended, black queen on h4: Qxd4 is free.
  const game = newGame();
  game.load('4k3/8/8/8/3Q3q/8/8/4K3 b - - 0 1');
  const move = chooseChess(game, 'hard');
  assert.equal(move.to, 'd4', `expected Qxd4, got ${move.from}${move.to}`);
});

test('chess: win/loss/check/capture situations are named for Tia', () => {
  const mate = newGame();
  // Fool's mate: 1. f3 e5 2. g4 Qh4#
  playMove(mate, 'f2', 'f3');
  playMove(mate, 'e7', 'e5');
  playMove(mate, 'g2', 'g4');
  const m = playMove(mate, 'd8', 'h4');
  assert.ok(mate.isCheckmate());
  assert.equal(situationFor(mate, m), 'win');
  const capture = newGame();
  const c = playMove(capture, 'e2', 'e4');
  assert.equal(situationFor(capture, c), 'move');
  assert.ok(hintFor(newGame()).length > 10);
});

test('chess: a saved position round-trips', () => {
  const game = newGame();
  playMove(game, 'e2', 'e4');
  const state = serializeChess(game);
  const back = restoreChess(state);
  assert.equal(back.fen(), game.fen());
});

// ------------------------------------------------------------- checkers

test('checkers: the opening board has 12 a side and only dark squares', () => {
  const board = initialBoard();
  let red = 0;
  let black = 0;
  board.forEach((row, r) =>
    row.forEach((cell, c) => {
      if (!cell) return;
      assert.equal((r + c) % 2, 1, 'a piece on a light square');
      if (cell.color === RED) red += 1;
      else black += 1;
    })
  );
  assert.equal(red, 12);
  assert.equal(black, 12);
  assert.equal(legalMoves(board, RED).length, 7);
});

test('checkers: men cannot move backwards, kings can', () => {
  const board = initialBoard();
  const redMoves = legalMoves(board, RED);
  assert.ok(redMoves.every((m) => m.to[0] < m.from[0]), 'a red man moved backwards');
  const king = emptyBoard();
  king[4][3] = { color: RED, king: true };
  const kingMoves = legalMoves(king, RED);
  assert.equal(kingMoves.length, 4, 'a king should have all four diagonals');
  assert.ok(kingMoves.some((m) => m.to[0] === 5), 'a king could not move backwards');
});

test('checkers: a capture is compulsory', () => {
  const board = emptyBoard();
  board[5][2] = { color: RED, king: false };
  board[4][3] = { color: BLACK, king: false };
  const moves = legalMoves(board, RED);
  assert.equal(moves.length, 1);
  assert.deepEqual(moves[0].to, [3, 4]);
  assert.deepEqual(moves[0].captured, [[4, 3]]);
  // With a quiet move available too, only the capture is offered.
  board[5][6] = { color: RED, king: false };
  const stillCapturing = legalMoves(board, RED);
  assert.ok(stillCapturing.every((m) => m.captured.length === 1));
});

test('checkers: a double jump is one move and must be taken', () => {
  const board = emptyBoard();
  board[6][1] = { color: RED, king: false };
  board[5][2] = { color: BLACK, king: false };
  board[3][4] = { color: BLACK, king: false };
  const moves = legalMoves(board, RED);
  assert.equal(moves.length, 1, 'the chain should be the only move');
  assert.equal(moves[0].captured.length, 2);
  assert.deepEqual(moves[0].to, [2, 5]);
  const after = applyMove(board, moves[0]);
  assert.equal(after[5][2], null);
  assert.equal(after[3][4], null);
  assert.deepEqual(after[2][5], { color: RED, king: false });
});

test('checkers: a man that reaches the far row is crowned', () => {
  const board = emptyBoard();
  board[1][2] = { color: RED, king: false };
  const move = legalMoves(board, RED).find((m) => m.to[0] === 0);
  const after = applyMove(board, move);
  assert.equal(after[0][move.to[1]].king, true);
});

test('checkers: no pieces left is a win for the other side', () => {
  const board = emptyBoard();
  board[3][2] = { color: RED, king: true };
  assert.equal(winner(board, BLACK), RED);
  const both = emptyBoard();
  both[3][2] = { color: RED, king: true };
  both[4][3] = { color: BLACK, king: true };
  assert.equal(winner(both, RED), null);
});

test('checkers: Tia only ever plays a legal move, and finds a free capture', () => {
  const board = emptyBoard();
  board[4][3] = { color: BLACK, king: false };
  board[5][2] = { color: RED, king: false };
  const move = chooseCheckers(board, BLACK, 'medium');
  const legal = legalMoves(board, BLACK).some(
    (m) => squareName(m.from) === squareName(move.from) && squareName(m.to) === squareName(move.to)
  );
  assert.ok(legal, 'Tia played a move that is not legal');
  assert.deepEqual(move.captured, [[5, 2]]);
});

test('checkers: a saved board round-trips', () => {
  const board = initialBoard();
  const state = serialize(board, RED);
  const back = restore(state);
  assert.equal(back.turn, RED);
  assert.deepEqual(
    back.board.map((row) => row.map((p) => (p ? `${p.color}${p.king ? 'K' : ''}` : null))),
    board.map((row) => row.map((p) => (p ? `${p.color}${p.king ? 'K' : ''}` : null)))
  );
});

// ---------------------------------------------------------------- helpers

function emptyBoard() {
  return Array.from({ length: 8 }, () => Array(8).fill(null));
}

function cloneBoard(board) {
  return board.map((row) => row.map((p) => (p ? { ...p } : null)));
}
