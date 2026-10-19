export const PAGE = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>rfham work tracker</title>
<style>
:root { color-scheme: light dark; --bd: #8884; --muted: #888; --accent: #2f81f7; }
* { box-sizing: border-box; }
body { margin: 0; font: 14px system-ui, sans-serif; display: flex; flex-direction: column; height: 100vh; }
header { display: flex; gap: .75rem; align-items: center; flex-wrap: wrap; padding: .6rem .9rem; border-bottom: 1px solid var(--bd); }
h1 { font-size: 1rem; margin: 0 auto 0 0; }
button, select, input, textarea { font: inherit; padding: .3rem .5rem; border: 1px solid var(--bd); border-radius: 6px; background: transparent; color: inherit; }
button { cursor: pointer; }
button.primary { background: var(--accent); border-color: var(--accent); color: #fff; }
:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
#board { flex: 1; display: grid; grid-template-columns: repeat(5, minmax(200px, 1fr)); gap: .6rem; padding: .6rem; overflow: auto; }
.col { border: 1px solid var(--bd); border-radius: 8px; display: flex; flex-direction: column; min-height: 0; }
.col.over { outline: 2px dashed var(--accent); }
.col h2 { font-size: .8rem; text-transform: uppercase; letter-spacing: .05em; margin: 0; padding: .5rem .6rem; color: var(--muted); }
.cards { flex: 1; overflow: auto; padding: 0 .5rem .5rem; display: flex; flex-direction: column; gap: .5rem; }
.card { border: 1px solid var(--bd); border-radius: 6px; padding: .5rem; display: flex; flex-direction: column; gap: .3rem; background: #8881; }
.card .title { font-weight: 600; text-align: left; border: 0; padding: 0; }
.meta { display: flex; flex-wrap: wrap; gap: .3rem; font-size: .75rem; color: var(--muted); }
.badge { border: 1px solid var(--bd); border-radius: 99px; padding: 0 .45rem; }
.badge.high { color: #e5534b; border-color: #e5534b; }
#report { padding: .4rem .9rem; border-top: 1px solid var(--bd); font-size: .8rem; color: var(--muted); overflow-x: auto; white-space: nowrap; }
dialog { border: 1px solid var(--bd); border-radius: 10px; width: min(560px, 92vw); }
form { display: grid; gap: .6rem; }
label { display: grid; gap: .2rem; font-size: .8rem; }
.row { display: flex; gap: .5rem; justify-content: flex-end; }
#status-line { color: var(--muted); font-size: .8rem; }
#error { color: #e5534b; }
</style>
</head>
<body>
<header>
  <h1>rfham work tracker</h1>
  <label>Component <select id="f-component"></select></label>
  <label>Assignee <select id="f-assignee"></select></label>
  <button class="primary" id="new">New task</button>
  <span id="status-line" role="status" aria-live="polite"></span>
</header>
<main id="board"></main>
<div id="report" aria-label="Component report"></div>
<dialog id="dlg" aria-labelledby="dlg-title">
  <form id="form" method="dialog">
    <h2 id="dlg-title" style="margin:0"></h2>
    <label>Title <input id="title" required maxlength="200"></label>
    <label>Description <textarea id="description" rows="4" maxlength="10000"></textarea></label>
    <div class="row" style="justify-content:stretch">
      <label style="flex:1">Component <select id="component"></select></label>
      <label style="flex:1">Status <select id="status"></select></label>
      <label style="flex:1">Priority <select id="priority"></select></label>
    </div>
    <label>Assignee (agent name) <input id="assignee" maxlength="100" list="agents" placeholder="unassigned"></label>
    <datalist id="agents"></datalist>
    <label>Parent task <select id="parent"></select></label>
    <p id="error" role="alert"></p>
    <div class="row">
      <button type="button" id="del">Delete</button>
      <button type="button" id="cancel">Cancel</button>
      <button type="submit" class="primary">Save</button>
    </div>
  </form>
</dialog>
<script>
const $ = (id) => document.getElementById(id);
const LABEL = { backlog: 'Backlog', todo: 'To do', in_progress: 'In progress', review: 'Review', done: 'Done' };
let state = { tasks: [], components: [], statuses: [], priorities: [], file: '' };
let editing = null;
let lastJson = '';

async function api(method, url, body) {
  const res = await fetch(url, { method, headers: { 'content-type': 'application/json' }, body: body ? JSON.stringify(body) : undefined });
  const data = await res.json().catch(() => ({}));
  if (!res.ok) throw new Error(data.error || res.statusText);
  return data;
}

function el(tag, props = {}, ...kids) {
  const e = document.createElement(tag);
  Object.assign(e, props);
  for (const k of kids) e.append(k);
  return e;
}

function fill(select, values, labeler = (v) => v) {
  const cur = select.value;
  select.replaceChildren(...values.map(([v, l]) => el('option', { value: v, textContent: l ?? labeler(v) })));
  if (values.some(([v]) => v === cur)) select.value = cur;
}

async function refresh(force) {
  try {
    const next = await api('GET', '/api/board');
    const json = JSON.stringify(next);
    if (!force && json === lastJson) return;
    lastJson = json;
    state = next;
    $('status-line').textContent = 'Stored in ' + state.file;
    render();
  } catch (e) {
    $('status-line').textContent = 'Error: ' + e.message;
  }
}

function render() {
  const fc = $('f-component').value || 'all';
  const fa = $('f-assignee').value || 'all';
  fill($('f-component'), [['all', 'All'], ...state.components.map((c) => [c, c])]);
  $('f-component').value = fc;
  const assignees = [...new Set(state.tasks.map((t) => t.assignee).filter(Boolean))].sort();
  fill($('f-assignee'), [['all', 'Anyone'], ['', 'Unassigned'], ...assignees.map((a) => [a, a])]);
  $('f-assignee').value = fa;
  $('agents').replaceChildren(...assignees.map((a) => el('option', { value: a })));

  const visible = state.tasks.filter((t) =>
    (fc === 'all' || t.component === fc) && (fa === 'all' || t.assignee === fa));
  const board = $('board');
  board.replaceChildren();
  for (const status of state.statuses) {
    const cards = el('div', { className: 'cards' });
    const mine = visible.filter((t) => t.status === status);
    const col = el('section', { className: 'col' }, el('h2', { textContent: LABEL[status] + ' (' + mine.length + ')' }), cards);
    col.setAttribute('aria-label', LABEL[status]);
    col.addEventListener('dragover', (e) => { e.preventDefault(); col.classList.add('over'); });
    col.addEventListener('dragleave', () => col.classList.remove('over'));
    col.addEventListener('drop', async (e) => {
      e.preventDefault();
      col.classList.remove('over');
      const id = e.dataTransfer.getData('text/plain');
      if (id) await save(id, { status });
    });
    for (const t of mine) cards.append(card(t));
    board.append(col);
  }
  renderReport();
}

function card(t) {
  const subs = state.tasks.filter((s) => s.parentId === t.id);
  const done = subs.filter((s) => s.status === 'done').length;
  const open = el('button', { className: 'title', textContent: t.id + ' ' + t.title, type: 'button' });
  open.addEventListener('click', () => openDialog(t));
  const meta = el('div', { className: 'meta' },
    el('span', { className: 'badge', textContent: t.component }),
    el('span', { className: 'badge ' + t.priority, textContent: t.priority }),
    el('span', { className: 'badge', textContent: t.assignee ? '@' + t.assignee : 'unassigned' }));
  if (subs.length) meta.append(el('span', { className: 'badge', textContent: done + '/' + subs.length + ' subtasks' }));
  if (t.parentId) meta.append(el('span', { className: 'badge', textContent: 'sub of ' + t.parentId }));
  const move = el('select', { ariaLabel: 'Move ' + t.id + ' to column' });
  fill(move, state.statuses.map((s) => [s, LABEL[s]]));
  move.value = t.status;
  move.addEventListener('change', () => save(t.id, { status: move.value }));
  const c = el('article', { className: 'card', draggable: true }, open, meta, move);
  c.addEventListener('dragstart', (e) => e.dataTransfer.setData('text/plain', t.id));
  return c;
}

function renderReport() {
  const rows = state.components.map((c) => {
    const mine = state.tasks.filter((t) => t.component === c);
    return { c, total: mine.length, done: mine.filter((t) => t.status === 'done').length, active: mine.filter((t) => t.status === 'in_progress' || t.status === 'review').length };
  }).filter((r) => r.total);
  $('report').textContent = rows.length
    ? rows.map((r) => r.c + ': ' + r.done + '/' + r.total + ' done, ' + r.active + ' active').join('  |  ')
    : 'No tasks yet.';
}

async function save(id, fields) {
  try {
    await api('PATCH', '/api/tasks/' + encodeURIComponent(id), fields);
    await refresh(true);
  } catch (e) {
    $('status-line').textContent = 'Error: ' + e.message;
  }
}

function openDialog(t) {
  editing = t;
  $('dlg-title').textContent = t ? 'Edit ' + t.id : 'New task';
  fill($('component'), state.components.map((c) => [c, c]));
  fill($('status'), state.statuses.map((s) => [s, LABEL[s]]));
  fill($('priority'), state.priorities.map((p) => [p, p]));
  fill($('parent'), [['', 'None'], ...state.tasks.filter((x) => !t || x.id !== t.id).map((x) => [x.id, x.id + ' ' + x.title])]);
  $('title').value = t?.title ?? '';
  $('description').value = t?.description ?? '';
  $('component').value = t?.component ?? ($('f-component').value !== 'all' && $('f-component').value ? $('f-component').value : 'general');
  $('status').value = t?.status ?? 'backlog';
  $('priority').value = t?.priority ?? 'medium';
  $('assignee').value = t?.assignee ?? '';
  $('parent').value = t?.parentId ?? '';
  $('del').hidden = !t;
  $('error').textContent = '';
  $('dlg').showModal();
  $('title').focus();
}

$('new').addEventListener('click', () => openDialog(null));
$('cancel').addEventListener('click', () => $('dlg').close());
$('f-component').addEventListener('change', render);
$('f-assignee').addEventListener('change', render);
$('del').addEventListener('click', async () => {
  if (!editing || !confirm('Delete ' + editing.id + ' and its subtasks?')) return;
  try {
    await api('DELETE', '/api/tasks/' + encodeURIComponent(editing.id));
    $('dlg').close();
    await refresh(true);
  } catch (e) { $('error').textContent = e.message; }
});
$('form').addEventListener('submit', async (e) => {
  e.preventDefault();
  const fields = {
    title: $('title').value, description: $('description').value, component: $('component').value,
    status: $('status').value, priority: $('priority').value, assignee: $('assignee').value,
    parentId: $('parent').value || null,
  };
  try {
    if (editing) await api('PATCH', '/api/tasks/' + encodeURIComponent(editing.id), fields);
    else await api('POST', '/api/tasks', { ...fields, createdBy: 'user' });
    $('dlg').close();
    await refresh(true);
  } catch (err) { $('error').textContent = err.message; }
});

refresh(true);
setInterval(() => { if (!$('dlg').open) refresh(false); }, 2000);
</script>
</body>
</html>`;
