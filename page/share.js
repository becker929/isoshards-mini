// Sends each game (its seed and orders, see tape.rs) to whoever hosts the page, if they ask for it:
//   <meta name="games" content="/where/to/send/them">
// Without that line, as in this repo, nothing ever leaves the page. Nothing in here says who is
// playing: every game gets a new random id, only so that a longer recording can replace a shorter one.
const GAMES_URL = (document.querySelector('meta[name="games"]') || {}).content || '';
const SHARE_KEY = 'isoshards_mini_share';
let gameId = '';
let sharing = !navigator.globalPrivacyControl;
try { sharing = (localStorage.getItem(SHARE_KEY) || (sharing ? 'on' : 'off')) === 'on'; } catch {}
let sentTape = '';

function newGameId() {
  gameId = Array.from(crypto.getRandomValues(new Uint8Array(16)), (b) => b.toString(16).padStart(2, '0')).join('');
}
function setSharing(on) {
  sharing = on;
  try { localStorage.setItem(SHARE_KEY, on ? 'on' : 'off'); } catch {}
}
function shareGame() {
  if (!GAMES_URL || !sharing || !state || !state.introDone) return;
  const tape = wasmSim.exportTapeB64();
  if (!tape || tape === sentTape) return;
  sentTape = tape;
  // keepalive: it still goes out while the page closes
  fetch(GAMES_URL, {
    method: 'POST', keepalive: true, headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ id: gameId, rules: RULES.id, tape }),
  }).catch(() => { sentTape = ''; });
}
