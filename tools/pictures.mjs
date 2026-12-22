#!/usr/bin/env node
// What the newest run on GitHub says: state of every job, error lines of those that failed, and all artifacts in test-results/.
//
//   node tools/pictures.mjs                       newest run of build.yml
//   node tools/pictures.mjs lane.yml              of another workflow
//   node tools/pictures.mjs --run 123456          this one
//   node tools/pictures.mjs --branch try/x        newest of a branch
//   node tools/pictures.mjs --only check,games    only artifacts whose names begin so; --no-files: none
//   node tools/pictures.mjs --all                 programs too (large)
//   node tools/pictures.mjs --lines 80            so many error lines a job
//
// Call it as often as you like: what is already here is not fetched again. Exit code 1 when a job has failed, 3 while it still runs.
// The login comes from git's own store and is never printed.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { inflateRawSync } from 'node:zlib';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', 'test-results');
const args = process.argv.slice(2);
const has = (name) => args.includes(name);
const value = (name) => (has(name) ? args[args.indexOf(name) + 1] : undefined);
const VALUED = ['--repo', '--run', '--branch', '--only', '--lines'];
// Called with `| head`: enough is enough.
process.stdout.on('error', () => process.exit());

const API = `https://api.github.com/repos/${value('--repo') ?? 'kblood/RtsBevy'}`;
const workflow = args.find((a, i) => !a.startsWith('--') && !VALUED.includes(args[i - 1])) ?? 'build.yml';
const most = Number(value('--lines') ?? 40);
const only = value('--only')?.split(',');

let login = '';
try {
  const answer = execFileSync('git', ['credential', 'fill'], {
    input: 'protocol=https\nhost=github.com\n\n',
    env: { ...process.env, GCM_INTERACTIVE: 'never', GIT_TERMINAL_PROMPT: '0' },
    stdio: ['pipe', 'pipe', 'ignore'],
    timeout: 30000,
    windowsHide: true,
  });
  login = /^password=(.*)$/m.exec(answer.toString())?.[1]?.trim() ?? '';
} catch {
  // Runs and jobs of a public repository can be read without a login; logs and artifacts can't.
}
if (!login) console.log('no login from git: only the state of the jobs can be read');

// Windows refuses to rename a folder while anything still reads the new files (virus scanner).
async function settle(part, folder) {
  for (let go = 0; !existsSync(folder); go++) {
    try {
      renameSync(part, folder);
      return;
    } catch (e) {
      if (go === 12) throw e;
      await new Promise((r) => setTimeout(r, 250));
    }
  }
  rmSync(part, { recursive: true, force: true, maxRetries: 5 });
}

async function ask(url, kind = 'json') {
  const headers = { accept: 'application/vnd.github+json', 'user-agent': 'pictures-script', 'x-github-api-version': '2022-11-28' };
  if (login) headers.authorization = `Bearer ${login}`;
  for (let go = 0; ; go++) {
    try {
      // Logs and artifacts lie elsewhere: fetch follows, and leaves the login behind when the host changes.
      const answer = await fetch(url.startsWith('http') ? url : API + url, { headers, signal: AbortSignal.timeout(120000) });
      if (!answer.ok) throw Object.assign(new Error(`${answer.status} ${answer.statusText}`), { status: answer.status });
      if (kind === 'json') return await answer.json();
      return kind === 'text' ? await answer.text() : Buffer.from(await answer.arrayBuffer());
    } catch (e) {
      if (go >= 2 || (e.status && e.status < 500)) throw e;
      await new Promise((done) => setTimeout(done, 1500));
    }
  }
}

/** The files of a zip; enough for what GitHub packs (stored or deflated, no zip64). */
function* unzip(zip) {
  let end = zip.length - 22;
  while (end >= 0 && zip.readUInt32LE(end) !== 0x06054b50) end--;
  if (end < 0) throw new Error('not a zip');
  let at = zip.readUInt32LE(end + 16);
  for (let n = zip.readUInt16LE(end + 10); n > 0; n--) {
    if (zip.readUInt32LE(at) !== 0x02014b50) throw new Error('broken zip');
    const [method, packed] = [zip.readUInt16LE(at + 10), zip.readUInt32LE(at + 20)];
    const [name, extra, comment] = [zip.readUInt16LE(at + 28), zip.readUInt16LE(at + 30), zip.readUInt16LE(at + 32)];
    const local = zip.readUInt32LE(at + 42);
    const file = zip.toString('utf8', at + 46, at + 46 + name);
    const from = local + 30 + zip.readUInt16LE(local + 26) + zip.readUInt16LE(local + 28);
    const bytes = zip.subarray(from, from + packed);
    if (!file.endsWith('/')) yield [file, method === 0 ? bytes : inflateRawSync(bytes)];
    at += 46 + name + extra + comment;
  }
}

const age = (when) => {
  const s = Math.max(0, Math.round((Date.now() - new Date(when)) / 1000));
  return s < 90 ? `${s} s` : `${Math.round(s / 60)} min`;
};

/** The lines worth reading of a job's log. */
function errors(log) {
  // Each line begins with a time; colours are of no use here.
  // The script of a step is printed in light blue before it runs: no error, though it speaks of them.
  const lines = log.split(/\r?\n/).filter((l) => !l.includes('\x1b[36;1m')).map((l) => l.replace(/^\uFEFF?\d{4}-\d\d-\d\dT[\d:.]+Z ?/, '').replace(/\x1b\[[0-9;]*m/g, ''));
  const bad = /(^|\s)(error(\[E\d+\])?:|error\[E)|^##\[error\]|panicked at|BROKEN|test result: FAILED|^---- .* stdout ----|FAILED$|: exit \d+|fatal:/;
  const dull = /to rerun pass|targets? failed|\.\.\. FAILED$|test result: FAILED|could not compile|aborting due to|For more information about|Process completed with exit code|build failed, waiting/;
  const seen = new Set();
  const found = [];
  lines.forEach((line, i) => {
    if (!bad.test(line) || dull.test(line) || seen.has(line)) return;
    seen.add(line);
    found.push(line);
    // What it says stands below it.
    if (/panicked at/.test(line)) found.push(...lines.slice(i + 1, i + 5).filter((l) => l.trim() && !l.startsWith('note:') && !bad.test(l)).map((l) => `    ${l}`));
  });
  return found.length ? found : lines.filter((l) => l.trim()).slice(-15);
}

async function newest() {
  if (value('--run')) return ask(`/actions/runs/${value('--run')}`);
  const branch = value('--branch') ? `&branch=${encodeURIComponent(value('--branch'))}` : '';
  const { workflow_runs: runs } = await ask(`/actions/workflows/${workflow}/runs?per_page=10${branch}`);
  if (!runs?.length) return undefined;
  if (runs[1]) console.log(`before it: ${runs.slice(1, 4).map((r) => `${r.id} ${r.conclusion ?? r.status}`).join(', ')}`);
  return runs[0];
}

// No process.exit: on Windows node stumbles over connections that are still open.
const run = await newest().catch((e) => console.log(`cannot read ${workflow}: ${e.message}`));
if (run) await tell(run);
else {
  console.log(`no run of ${workflow}`);
  process.exitCode = 2;
}

async function tell(run) {
  const title = run.display_title ?? run.head_commit?.message?.split('\n')[0] ?? '';
  console.log(`run ${run.id} (${run.head_branch} ${run.head_sha.slice(0, 7)}, ${age(run.created_at)} ago) ${run.conclusion ?? run.status}: ${title}`);

  const { jobs } = await ask(`/actions/runs/${run.id}/jobs?per_page=100`);
  let failed = 0;
  for (const job of jobs) {
    const state = job.conclusion ?? job.status;
    const step = job.steps?.find((s) => s.status === 'in_progress')?.name ?? job.steps?.find((s) => s.conclusion === 'failure')?.name;
    const began = job.started_at && new Date(job.started_at);
    const took = began && state !== 'queued' ? ` ${Math.max(0, Math.round((new Date(job.completed_at ?? Date.now()) - began) / 1000))} s` : '';
    console.log(`  ${state.padEnd(12)} ${job.name}${took}${step ? ` [${step}]` : ''}`);
  }
  const home = join(ROOT, `${workflow.replace(/\.yml$/, '')}-${run.id}`);
  mkdirSync(home, { recursive: true });
  for (const job of jobs.filter((j) => ['failure', 'timed_out'].includes(j.conclusion))) {
    failed++;
    console.log(`\n== ${job.name} ${job.conclusion}`);
    if (!login) continue;
    const file = join(home, `log-${job.name.replace(/[^\w.-]+/g, '-')}-${job.id}.txt`);
    try {
      if (!existsSync(file)) writeFileSync(file, await ask(`/actions/jobs/${job.id}/logs`, 'text'));
      const lines = errors(readFileSync(file, 'utf8'));
      for (const line of lines.slice(0, most)) console.log(`  ${line.slice(0, 400)}`);
      if (lines.length > most) console.log(`  ... ${lines.length - most} more in ${file}`);
    } catch (e) {
      console.log(`  no log: ${e.message}`);
    }
  }

  /** What a run of the program says of itself. */
  function told(folder) {
    for (const entry of readdirSync(folder, { withFileTypes: true, recursive: true })) {
      if (entry.name !== 'smoke.json') continue;
      const at = entry.parentPath ?? entry.path;
      try {
        const s = JSON.parse(readFileSync(join(at, entry.name), 'utf8'));
        const ms = (t) => (t?.many ? `${t.median?.toFixed(1)} ms, p95 ${t.p95?.toFixed(1)}` : '-');
        console.log(`    ${s.pass ? 'fine' : 'NOT FINE'}: ${s.pictures?.length} pictures, ${s.units} units, tick ${s.tick}, a frame ${ms(s.frame_ms)}, a skipped tick ${ms(s.skipped_tick_ms)}`);
        for (const [what, lines] of [['error', s.errors], ['BROKEN', s.broken], ['note', s.notes], ['warning', s.warnings]])
          for (const line of (lines ?? []).slice(0, 8)) console.log(`      ${what} ${line.slice(0, 260)}`);
      } catch (e) {
        console.log(`    ${entry.name}: ${e.message}`);
      }
    }
  }

  if (login && !has('--no-files')) {
    const { artifacts } = await ask(`/actions/runs/${run.id}/artifacts?per_page=100`);
    const wanted = artifacts.filter((a) => {
      if (a.expired) return false;
      if (only) return only.some((o) => a.name.startsWith(o));
      return has('--all') || !(a.name === 'linux-program' || a.name.endsWith('-windows'));
    });
    if (artifacts.length) console.log(`\nartifacts in ${home}`);
    for (const a of wanted) {
      const folder = join(home, a.name);
      const had = existsSync(folder);
      if (!had) {
        try {
          const zip = await ask(a.archive_download_url, 'bytes');
          // First beside it: whoever is stopped half way leaves nothing that looks whole.
          // The number keeps two calls at the same time out of each other's way.
          const part = `${folder}.${process.pid}.part`;
          rmSync(part, { recursive: true, force: true });
          mkdirSync(part, { recursive: true });
          for (const [name, bytes] of unzip(zip)) {
            const to = resolve(part, name);
            if (!to.startsWith(resolve(part) + sep)) throw new Error(`a file outside its folder: ${name}`);
            mkdirSync(dirname(to), { recursive: true });
            writeFileSync(to, bytes);
          }
          await settle(part, folder);
        } catch (e) {
          console.log(`  ${a.name}: ${e.message}`);
          continue;
        }
      }
      console.log(`  ${a.name} (${Math.round(a.size_in_bytes / 1024)} KB)${had ? '' : ' new'}`);
      told(folder);
    }
    const left = artifacts.filter((a) => !a.expired && !wanted.includes(a)).map((a) => a.name);
    if (left.length) console.log(`  left there: ${left.join(', ')}`);
  }
  process.exitCode = failed ? 1 : run.status === 'completed' ? 0 : 3;
}
