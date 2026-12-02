const GUIDE_COPY = {
  intro: {
    count: 'GUIDED PRACTICE',
    title: 'Let’s play one turn together.',
    body: 'Your goal is to own both properties in 3 districts. Click Start Practice to begin on a fresh board; I’ll point to each action and wait for you to click it.',
    tip: 'This practice turn is scripted so the first move is always the same.',
    action: 'start',
    button: 'Start practice'
  },
  roll: {
    count: 'STEP 1 OF 4 · MOVE',
    title: 'Click the highlighted “Roll & move.”',
    body: 'You move around the property loop. For this lesson, the practice roll is fixed so you land on Ferry Depot.',
    tip: 'In a normal game, the roll is random.',
    action: 'move',
    target: 'rollBtn'
  },
  buy: {
    count: 'STEP 2 OF 4 · BUY',
    title: 'Buy the property you landed on.',
    body: 'Ferry Depot is unowned. Click “Buy property” to spend $340 and claim it. You can’t buy places you didn’t land on.',
    tip: 'If a rival owns the property you land on, you pay them rent.',
    action: 'buy',
    target: 'buyBtn'
  },
  job: {
    count: 'STEP 3 OF 4 · HUSTLE',
    title: 'Take one small job.',
    body: 'Click the highlighted job to earn $150. Jobs raise your heat, and you can take only one job per round.',
    tip: 'At 3 or more heat, the next turn costs $50 and clears 2 heat.',
    action: 'job',
    target: 'job0'
  },
  rival: {
    count: 'STEP 4 OF 4 · END YOUR TURN',
    title: 'Now let the Vipers move.',
    body: 'Click “Send the Vipers.” They move once and may buy a property—or pay you rent if they land on yours.',
    tip: 'Complete both properties in a district for a rent bonus. Own 3 districts to win.',
    action: 'rival',
    target: 'rivalBtn'
  },
  complete: {
    count: 'PRACTICE COMPLETE',
    title: 'That was one full turn.',
    body: 'Keep taking turns, buying the properties you land on, and completing matching district pairs. The first crew to control 3 districts wins.',
    tip: 'Use “? TUTORIAL” any time to restart this guided practice.',
    action: 'continue',
    button: 'Continue playing'
  }
};

function createGuideState(seen = false) {
  return { phase: seen ? 'off' : 'intro' };
}

function advanceGuide(state, action) {
  if (action === 'skip') return { phase: 'off' };
  const transitions = {
    intro: { start: 'roll' },
    roll: { move: 'buy' },
    buy: { buy: 'job' },
    job: { job: 'rival' },
    rival: { rival: 'complete' },
    complete: { continue: 'off', restart: 'intro' },
    off: { restart: 'intro' }
  };
  const next = transitions[state.phase]?.[action];
  return next ? { phase: next } : state;
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = { GUIDE_COPY, createGuideState, advanceGuide };
}
if (typeof window !== 'undefined') {
  window.CityTutorial = { GUIDE_COPY, createGuideState, advanceGuide };
}
