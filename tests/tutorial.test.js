const test = require('node:test');
const assert = require('node:assert/strict');
const { createGuideState, advanceGuide } = require('../tutorial.js');

test('first launch starts in the tutorial introduction', () => {
  assert.deepEqual(createGuideState(false), { phase: 'intro' });
});

test('a returning player can go straight to free play', () => {
  assert.deepEqual(createGuideState(true), { phase: 'off' });
});

test('starting the guide asks the player to roll', () => {
  assert.deepEqual(advanceGuide({ phase: 'intro' }, 'start'), { phase: 'roll' });
});

test('the practice turn guides the player through buy, job, rival, and completion', () => {
  let state = { phase: 'roll' };
  state = advanceGuide(state, 'move');
  assert.deepEqual(state, { phase: 'buy' });
  state = advanceGuide(state, 'buy');
  assert.deepEqual(state, { phase: 'job' });
  state = advanceGuide(state, 'job');
  assert.deepEqual(state, { phase: 'rival' });
  state = advanceGuide(state, 'rival');
  assert.deepEqual(state, { phase: 'complete' });
});

test('skipping the guide exits guided mode from any step', () => {
  assert.deepEqual(advanceGuide({ phase: 'job' }, 'skip'), { phase: 'off' });
});

test('an unrelated action does not skip a required guided action', () => {
  const state = { phase: 'buy' };
  assert.equal(advanceGuide(state, 'job'), state);
});
