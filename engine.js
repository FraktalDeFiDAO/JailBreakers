const DISTRICTS = [
  { name: 'Harbor Row', color: '#cc6a42', properties: [0, 1] },
  { name: 'Old Market', color: '#d9a43b', properties: [2, 3] },
  { name: 'Neon Mile', color: '#bb6a83', properties: [4, 5] },
  { name: 'Garden Heights', color: '#6e9b75', properties: [6, 7] },
  { name: 'Foundry', color: '#7e8da3', properties: [8, 9] },
  { name: 'Sunset Strip', color: '#bf8550', properties: [10, 11] },
];

const PROPERTY_DATA = [
  ['Pier 9', 300, 36], ['Ferry Depot', 340, 42],
  ['Mercy Market', 220, 25], ['Union Arcade', 260, 30],
  ['Afterglow Club', 280, 32], ['Velvet Room', 320, 38],
  ['Palm Court', 240, 27], ['Cypress Hotel', 290, 34],
  ['Ironworks Garage', 200, 23], ['Switchyard', 250, 29],
  ['Marina Casino', 380, 45], ['Skyline Suites', 420, 50],
];

function createGame() {
  return {
    turn: 1,
    properties: PROPERTY_DATA.map(([name, price, rent], index) => ({
      id: index,
      name,
      price,
      rent,
      owner: null,
      level: 0,
      district: DISTRICTS.find((district) => district.properties.includes(index)).name,
    })),
    players: {
      player: { name: 'You', cash: 1000, heat: 0, position: 0 },
      rival: { name: 'The Vipers', cash: 1000, heat: 0, position: 6 },
    },
    jobsUsed: false,
    log: ['The city is open. Make your first move.'],
  };
}

function districtFor(game, property) {
  return DISTRICTS.find((district) => district.name === property.district);
}

function ownsDistrict(game, playerId, property) {
  const district = districtFor(game, property);
  return district.properties.every((id) => game.properties[id].owner === playerId);
}

function rentFor(game, property) {
  const districtBonus = ownsDistrict(game, property.owner, property) ? 1.5 : 1;
  return Math.round(property.rent * (1 + property.level * 0.75) * districtBonus);
}

function buyProperty(game, propertyId, playerId) {
  const property = game.properties[propertyId];
  const player = game.players[playerId];
  if (!property || !player) return { ok: false, reason: 'Invalid property or player.' };
  if (property.owner) return { ok: false, reason: 'This property already has an owner.' };
  if (player.cash < property.price) return { ok: false, reason: 'Not enough cash.' };
  player.cash -= property.price;
  property.owner = playerId;
  game.log.unshift(`${player.name} bought ${property.name} for $${property.price}.`);
  return { ok: true, property };
}

function upgradeProperty(game, propertyId, playerId) {
  const property = game.properties[propertyId];
  const player = game.players[playerId];
  if (!property || property.owner !== playerId) return { ok: false, reason: 'You do not own this property.' };
  if (!ownsDistrict(game, playerId, property)) return { ok: false, reason: 'Own the full district before upgrading.' };
  if (property.level >= 2) return { ok: false, reason: 'This property is fully upgraded.' };
  const cost = Math.round(property.price * 0.45);
  if (player.cash < cost) return { ok: false, reason: 'Not enough cash.' };
  player.cash -= cost;
  property.level += 1;
  game.log.unshift(`${property.name} upgraded to level ${property.level} for $${cost}.`);
  return { ok: true, cost };
}

function resolveLanding(game, playerId, propertyId) {
  const property = game.properties[propertyId];
  const player = game.players[playerId];
  if (!property || !player) return { rent: 0 };
  if (property.owner && property.owner !== playerId) {
    const rent = rentFor(game, property);
    const paid = Math.min(rent, player.cash);
    player.cash -= paid;
    game.players[property.owner].cash += paid;
    game.log.unshift(`${player.name} paid $${paid} rent at ${property.name}.`);
    return { rent: paid, property };
  }
  if (property.owner === playerId) {
    return { rent: 0, property };
  }
  return { rent: 0, property };
}

function runJob(game, playerId, jobIndex = 0) {
  const player = game.players[playerId];
  if (!player) return { ok: false, reason: 'Unknown player.' };
  if (playerId === 'player' && game.jobsUsed) return { ok: false, reason: 'You already ran a job this round.' };
  const jobs = [
    { name: 'Boost a delivery van', payout: 150, heat: 1 },
    { name: 'Lift a rival’s ledger', payout: 220, heat: 2 },
    { name: 'Rig the district auction', payout: 300, heat: 3 },
  ];
  const job = jobs[jobIndex];
  if (!job) return { ok: false, reason: 'Unknown job.' };
  player.cash += job.payout;
  player.heat += job.heat;
  if (playerId === 'player') game.jobsUsed = true;
  game.log.unshift(`${player.name} ran “${job.name}”: +$${job.payout}, +${job.heat} heat.`);
  return { ok: true, job };
}

function endTurn(game, roll) {
  const rival = game.players.rival;
  const previous = rival.position;
  rival.position = (rival.position + roll) % game.properties.length;
  if (rival.position < previous) {
    rival.cash += 100;
    game.log.unshift('The Vipers passed the city gates and collected $100.');
  }
  const landed = game.properties[rival.position];
  let result = { rent: 0, landed };
  if (landed.owner === 'player') {
    result = resolveLanding(game, 'rival', landed.id);
  } else if (!landed.owner && rival.cash >= landed.price) {
    buyProperty(game, landed.id, 'rival');
  }
  if (rival.heat >= 3) {
    rival.cash = Math.max(0, rival.cash - 50);
    rival.heat -= 2;
    game.log.unshift('A police sweep hit the Vipers: $50 fine, heat reduced.');
  }
  const player = game.players.player;
  if (player.heat >= 3) {
    player.cash = Math.max(0, player.cash - 50);
    player.heat -= 2;
    game.log.unshift('A police sweep hit your crew: $50 fine, heat reduced.');
  }
  game.turn += 1;
  game.jobsUsed = false;
  return result;
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = { createGame, buyProperty, upgradeProperty, resolveLanding, runJob, endTurn, DISTRICTS };
}
if (typeof window !== 'undefined') {
  window.CityEngine = { createGame, buyProperty, upgradeProperty, resolveLanding, runJob, endTurn, DISTRICTS };
}
