const test = require('node:test');
const assert = require('node:assert/strict');
const { createGame, buyProperty, resolveLanding, runJob, endTurn } = require('../engine.js');

test('player can buy an unowned property they can afford', () => {
  const game = createGame();
  const result = buyProperty(game, 0, 'player');
  assert.equal(result.ok, true);
  assert.equal(game.properties[0].owner, 'player');
  assert.equal(game.players.player.cash, 700);
});

test('player cannot buy a property without enough cash', () => {
  const game = createGame();
  game.players.player.cash = 20;
  const result = buyProperty(game, 0, 'player');
  assert.equal(result.ok, false);
  assert.equal(game.properties[0].owner, null);
  assert.equal(game.players.player.cash, 20);
});

test('landing on a rival property collects rent and district sets boost it', () => {
  const game = createGame();
  game.properties[0].owner = 'rival';
  game.properties[1].owner = 'rival';
  const result = resolveLanding(game, 'player', 0);
  assert.equal(result.rent, 54);
  assert.equal(game.players.player.cash, 946);
  assert.equal(game.players.rival.cash, 1054);
});

test('a job pays cash and raises heat', () => {
  const game = createGame();
  const result = runJob(game, 'player', 0);
  assert.equal(result.ok, true);
  assert.equal(game.players.player.cash, 1150);
  assert.equal(game.players.player.heat, 1);
});

test('ending a turn advances the rival and charges rent on rival landing', () => {
  const game = createGame();
  game.properties[2].owner = 'player';
  game.players.rival.position = 1;
  const result = endTurn(game, 1);
  assert.equal(game.players.rival.position, 2);
  assert.equal(result.rent, 25);
  assert.equal(game.players.player.cash, 1025);
  assert.equal(game.turn, 2);
  assert.equal(game.jobsUsed, false);
});

test('a high-heat player pays a sweep fine after the rival turn', () => {
  const game = createGame();
  game.players.player.heat = 3;
  endTurn(game, 1);
  assert.equal(game.players.player.cash, 950);
  assert.equal(game.players.player.heat, 1);
});

test('landing on your own property does not collect rent', () => {
  const game = createGame();
  game.properties[0].owner = 'player';
  const result = resolveLanding(game, 'player', 0);
  assert.equal(result.rent, 0);
  assert.equal(game.players.player.cash, 1000);
});
