import { createCanvas, CanvasError, joinSession } from '@github/copilot-sdk/extension';
import { Store, StoreError, findRoot, STATUSES, PRIORITIES } from './store.mjs';
import { startServer } from './server.mjs';

const store = new Store(findRoot());
const servers = new Map();

async function guard(fn) {
  try {
    return await fn();
  } catch (e) {
    if (e instanceof StoreError) throw new CanvasError(e.code, e.message);
    throw e;
  }
}

const taskFields = {
  title: { type: 'string', maxLength: 200 },
  description: { type: 'string', maxLength: 10000 },
  component: { type: 'string', description: 'Crate directory name (for example rfham-core) or "general".' },
  status: { type: 'string', enum: STATUSES },
  priority: { type: 'string', enum: PRIORITIES },
  assignee: { type: 'string', description: 'Agent or person name; empty string unassigns.' },
  parentId: { type: ['string', 'null'], description: 'Parent task id, or null for a top-level task.' },
};

const idProp = { type: 'string', description: 'Task id such as T-3.' };

const canvas = createCanvas({
  id: 'rfham-work-tracker',
  displayName: 'RF Ham Work Tracker',
  description: 'Kanban board with a backlog, agent assignment, subtasks, and per-crate component reporting.',
  async open(ctx) {
    return guard(async () => {
      store.read();
      await closeInstance(ctx.instanceId);
      const { server, url } = await startServer(store);
      servers.set(ctx.instanceId, server);
      return { url, title: 'RF Ham Work Tracker', status: `${store.read().tasks.length} tasks` };
    });
  },
  async onClose(ctx) {
    await closeInstance(ctx.instanceId);
  },
  actions: [
    {
      name: 'list_tasks',
      description: 'List tasks, optionally filtered by component, status, or assignee. Also returns valid components.',
      inputSchema: {
        type: 'object',
        properties: { component: taskFields.component, status: taskFields.status, assignee: { type: 'string' } },
        additionalProperties: false,
      },
      handler: (ctx) =>
        guard(() => {
          const f = ctx.input ?? {};
          const snap = store.snapshot();
          const tasks = snap.tasks.filter(
            (t) => (!f.component || t.component === f.component) && (!f.status || t.status === f.status) && (f.assignee === undefined || t.assignee === f.assignee),
          );
          return { tasks, components: snap.components };
        }),
    },
    {
      name: 'add_task',
      description: 'Add a task (defaults to the backlog). Use this when you discover new work; set createdBy to your agent name.',
      inputSchema: {
        type: 'object',
        properties: { ...taskFields, createdBy: { type: 'string', maxLength: 100 } },
        required: ['title'],
        additionalProperties: false,
      },
      handler: (ctx) => guard(() => store.add(ctx.input ?? {})),
    },
    {
      name: 'update_task',
      description: 'Update any fields of a task: move between columns, retarget a component, assign an agent, and so on.',
      inputSchema: {
        type: 'object',
        properties: { id: idProp, ...taskFields },
        required: ['id'],
        additionalProperties: false,
      },
      handler: (ctx) =>
        guard(() => {
          const { id, ...fields } = ctx.input ?? {};
          return store.update(id, fields);
        }),
    },
    {
      name: 'assign_task',
      description: 'Assign a task to an agent, optionally moving it to a status such as todo or in_progress.',
      inputSchema: {
        type: 'object',
        properties: { id: idProp, assignee: { type: 'string', maxLength: 100 }, status: taskFields.status },
        required: ['id', 'assignee'],
        additionalProperties: false,
      },
      handler: (ctx) =>
        guard(() => {
          const { id, ...fields } = ctx.input ?? {};
          return store.update(id, fields);
        }),
    },
    {
      name: 'break_down_task',
      description: 'Split a task into subtasks. Subtasks inherit the parent component unless overridden.',
      inputSchema: {
        type: 'object',
        properties: {
          id: idProp,
          createdBy: { type: 'string', maxLength: 100 },
          subtasks: {
            type: 'array',
            minItems: 1,
            maxItems: 50,
            items: {
              type: 'object',
              properties: { title: taskFields.title, description: taskFields.description, component: taskFields.component, priority: taskFields.priority, assignee: taskFields.assignee, status: taskFields.status },
              required: ['title'],
              additionalProperties: false,
            },
          },
        },
        required: ['id', 'subtasks'],
        additionalProperties: false,
      },
      handler: (ctx) =>
        guard(() => {
          const { id, subtasks, createdBy } = ctx.input ?? {};
          return store.breakDown(id, subtasks, createdBy);
        }),
    },
    {
      name: 'delete_task',
      description: 'Delete a task and all of its subtasks.',
      inputSchema: { type: 'object', properties: { id: idProp }, required: ['id'], additionalProperties: false },
      handler: (ctx) => guard(() => store.remove(ctx.input?.id)),
    },
    {
      name: 'component_report',
      description: 'Report task counts per component (crate) and status.',
      handler: () => guard(() => store.report()),
    },
  ],
});

async function closeInstance(instanceId) {
  const server = servers.get(instanceId);
  if (!server) return;
  servers.delete(instanceId);
  server.closeAllConnections?.();
  await new Promise((resolve) => server.close(resolve));
}

const session = await joinSession({ canvases: [canvas] });
await session.log('rfham-work-tracker ready');
