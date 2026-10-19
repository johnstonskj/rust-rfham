import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';

export const FORMAT = 'rfham-work-tracker';
export const VERSION = 1;
export const STATUSES = ['backlog', 'todo', 'in_progress', 'review', 'done'];
export const PRIORITIES = ['low', 'medium', 'high'];
export const GENERAL = 'general';

export class StoreError extends Error {
  constructor(code, message) {
    super(message);
    this.code = code;
  }
}

export function findRoot(start = process.cwd()) {
  let dir = path.resolve(start);
  for (;;) {
    if (fs.existsSync(path.join(dir, '.git'))) return dir;
    const parent = path.dirname(dir);
    if (parent === dir) return path.resolve(start);
    dir = parent;
  }
}

// Each workspace member crate is a component, plus a catch-all.
export function discoverComponents(root) {
  let names = [];
  try {
    names = fs
      .readdirSync(root, { withFileTypes: true })
      .filter((e) => e.isDirectory() && fs.existsSync(path.join(root, e.name, 'Cargo.toml')))
      .map((e) => e.name);
  } catch {
    // fall through with only the general component
  }
  return [GENERAL, ...names.sort()];
}

export class Store {
  constructor(root) {
    this.root = root;
    this.file = path.join(root, '.github', 'work-tracker', 'board.json');
    this.queue = Promise.resolve();
  }

  components() {
    return discoverComponents(this.root);
  }

  read() {
    let raw;
    try {
      raw = fs.readFileSync(this.file, 'utf8');
    } catch (e) {
      if (e.code === 'ENOENT') return { format: FORMAT, version: VERSION, nextId: 1, tasks: [] };
      throw new StoreError('storage_read_failed', `Cannot read ${this.file}: ${e.message}`);
    }
    let data;
    try {
      data = JSON.parse(raw);
    } catch (e) {
      throw new StoreError('storage_corrupt', `${this.file} is not valid JSON: ${e.message}`);
    }
    if (!data || data.format !== FORMAT || data.version !== VERSION || !Array.isArray(data.tasks) || !Number.isInteger(data.nextId)) {
      throw new StoreError('storage_unrecognized', `${this.file} is not a version ${VERSION} ${FORMAT} file; refusing to overwrite it.`);
    }
    return data;
  }

  write(data) {
    const dir = path.dirname(this.file);
    fs.mkdirSync(dir, { recursive: true });
    const tmp = path.join(dir, `.board.${process.pid}.${crypto.randomUUID()}.tmp`);
    try {
      fs.writeFileSync(tmp, JSON.stringify(data, null, 2) + '\n');
      fs.renameSync(tmp, this.file);
    } catch (e) {
      fs.rmSync(tmp, { force: true });
      throw new StoreError('storage_write_failed', `Cannot write ${this.file}: ${e.message}`);
    }
  }

  // Serialise read-modify-write cycles within this process.
  mutate(fn) {
    const run = this.queue.then(() => {
      const data = this.read();
      const result = fn(data);
      this.write(data);
      return result;
    });
    this.queue = run.catch(() => {});
    return run;
  }

  snapshot() {
    const data = this.read();
    return { tasks: data.tasks, components: this.components(), statuses: STATUSES, priorities: PRIORITIES, file: path.relative(this.root, this.file) };
  }

  validateFields(fields, data, { partial }) {
    if (!fields || typeof fields !== 'object' || Array.isArray(fields)) throw new StoreError('invalid_input', 'fields must be an object');
    const out = {};
    const comps = this.components();
    const str = (k, max) => {
      if (fields[k] === undefined) return;
      if (typeof fields[k] !== 'string' || fields[k].length > max) throw new StoreError('invalid_input', `${k} must be a string of at most ${max} characters`);
      out[k] = fields[k].trim();
    };
    str('title', 200);
    str('description', 10000);
    str('assignee', 100);
    str('createdBy', 100);
    if (!partial && !out.title) throw new StoreError('invalid_input', 'title is required');
    if (partial && 'title' in out && !out.title) throw new StoreError('invalid_input', 'title must not be empty');
    if (fields.status !== undefined) {
      if (!STATUSES.includes(fields.status)) throw new StoreError('invalid_input', `status must be one of ${STATUSES.join(', ')}`);
      out.status = fields.status;
    }
    if (fields.priority !== undefined) {
      if (!PRIORITIES.includes(fields.priority)) throw new StoreError('invalid_input', `priority must be one of ${PRIORITIES.join(', ')}`);
      out.priority = fields.priority;
    }
    if (fields.component !== undefined) {
      if (!comps.includes(fields.component)) throw new StoreError('invalid_input', `component must be one of ${comps.join(', ')}`);
      out.component = fields.component;
    }
    if (fields.parentId !== undefined && fields.parentId !== null) {
      if (!data.tasks.some((t) => t.id === fields.parentId)) throw new StoreError('not_found', `parent task ${fields.parentId} not found`);
      out.parentId = fields.parentId;
    } else if (fields.parentId === null) {
      out.parentId = null;
    }
    return out;
  }

  create(data, fields) {
    const f = this.validateFields(fields, data, { partial: false });
    const now = new Date().toISOString();
    const parent = f.parentId ? data.tasks.find((t) => t.id === f.parentId) : null;
    const task = {
      id: `T-${data.nextId++}`,
      title: f.title,
      description: f.description ?? '',
      status: f.status ?? 'backlog',
      priority: f.priority ?? 'medium',
      component: f.component ?? parent?.component ?? GENERAL,
      assignee: f.assignee ?? '',
      parentId: f.parentId ?? null,
      createdBy: f.createdBy ?? '',
      createdAt: now,
      updatedAt: now,
    };
    data.tasks.push(task);
    return task;
  }

  find(data, id) {
    const task = data.tasks.find((t) => t.id === id);
    if (!task) throw new StoreError('not_found', `task ${id} not found`);
    return task;
  }

  add(fields) {
    return this.mutate((data) => this.create(data, fields));
  }

  update(id, fields) {
    return this.mutate((data) => {
      const task = this.find(data, id);
      const f = this.validateFields(fields, data, { partial: true });
      if (f.parentId) {
        for (let p = data.tasks.find((t) => t.id === f.parentId); p; p = data.tasks.find((t) => t.id === p.parentId)) {
          if (p.id === id) throw new StoreError('invalid_input', 'a task cannot be its own ancestor');
        }
      }
      Object.assign(task, f, { updatedAt: new Date().toISOString() });
      return task;
    });
  }

  breakDown(id, subtasks, createdBy) {
    if (!Array.isArray(subtasks) || subtasks.length === 0 || subtasks.length > 50) {
      throw new StoreError('invalid_input', 'subtasks must be a list of 1 to 50 items');
    }
    return this.mutate((data) => {
      const parent = this.find(data, id);
      const normalized = subtasks.map((s) => (typeof s === 'string' ? { title: s } : s));
      if (normalized.some((s) => !s || typeof s !== 'object')) throw new StoreError('invalid_input', 'each subtask must be a string or object');
      const created = normalized.map((s) => this.create(data, { ...s, parentId: parent.id, createdBy: s.createdBy ?? createdBy }));
      return { parent, subtasks: created };
    });
  }

  remove(id) {
    return this.mutate((data) => {
      this.find(data, id);
      const doomed = new Set([id]);
      let grew = true;
      while (grew) {
        grew = false;
        for (const t of data.tasks) {
          if (!doomed.has(t.id) && doomed.has(t.parentId)) {
            doomed.add(t.id);
            grew = true;
          }
        }
      }
      data.tasks = data.tasks.filter((t) => !doomed.has(t.id));
      return { deleted: [...doomed] };
    });
  }

  report() {
    const { tasks, components } = this.snapshot();
    const rows = components.map((component) => {
      const mine = tasks.filter((t) => t.component === component);
      const counts = Object.fromEntries(STATUSES.map((s) => [s, mine.filter((t) => t.status === s).length]));
      return { component, total: mine.length, ...counts };
    });
    return { components: rows.filter((r) => r.total > 0), totals: { total: tasks.length, ...Object.fromEntries(STATUSES.map((s) => [s, tasks.filter((t) => t.status === s).length])) } };
  }
}
