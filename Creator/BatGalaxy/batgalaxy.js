// BatGalaxy: backend (Rust underneath), adapted to receive JS.
// Table id -> action, ready answers.
const READY_ACTIONS = ['toggle_sidebar','toggle_sidebar_right',
  'toggle_menu_baixo','toggle_dropdown','window:close'];
function create(events) {
  const table = {};
  for (const e of events) table[e.id] = e.action;
  return {
    actionFor: (id) => table[id] || null,
    isReady: (action) => READY_ACTIONS.includes(action) ||
      action.startsWith('screen:') || action.startsWith('layer:')
  };
}
module.exports = { READY_ACTIONS, create };
