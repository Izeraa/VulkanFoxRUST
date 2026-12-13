// AnubisStage — WolfStorm backend (replaces BatGalaxy).
// The jackal weighs the heart and decides the answer.
// Backend underneath is Rust; JS is the beautiful transition.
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
