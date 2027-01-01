// The questions, and their true answers from the raw data. Settled before any agent answered.
// Kinds follow the 979 questions of https://pages.cs.wisc.edu/~yeaseulkim/assets/papers/2023_qna.pdf
import { readFileSync } from 'node:fs';
const F = 'tests/fixtures/',
  json = (f) => JSON.parse(readFileSync(F + f, 'utf8'));
const csv = (f) => {
  const [h, ...r] = readFileSync(F + f, 'utf8')
    .trim()
    .split('\n')
    .map((l) => l.split(',').map((c) => c.replaceAll('"', '')));
  return r.map((c) => Object.fromEntries(h.map((k, i) => [k, c[i]])));
};
const avg = (a) => a.reduce((x, y) => x + y, 0) / a.length,
  max = (a, k) => a.reduce((m, r) => (r[k] > m[k] ? r : m)),
  min = (a, k) => a.reduce((m, r) => (r[k] < m[k] ? r : m));
const la = (iso) => new Date(iso).toLocaleString('sv-SE', { timeZone: 'America/Los_Angeles' });

const users = csv('synthetic/daily-users.csv')
  .filter((r) => r.active_users !== '')
  .map((r) => ({ ...r, v: +r.active_users }));
const U = (p, m) => users.filter((r) => r.platform === p && (!m || r.date.slice(5, 7) === m));
const mean = (a) => avg(a.map((r) => r.v));
const bridge = csv('seattle/fremont-bridge.csv')
  .filter((r) => r.fremont_bridge !== '')
  .map((r) => ({
    d: r.date.slice(0, 10),
    h: r.date.slice(11, 13),
    v: +r.fremont_bridge,
    nb: +r.fremont_bridge_nb,
    sb: +r.fremont_bridge_sb,
  }));
const B = (m) => bridge.filter((r) => r.d.slice(5, 7) === m);
const monday = (d) => {
  const t = Date.parse(d);
  return new Date(t - ((new Date(t).getUTCDay() + 6) % 7) * 864e5).toISOString().slice(0, 10);
};
const weeks = Object.entries(Object.groupBy(bridge, (r) => monday(r.d)))
  .filter(([, r]) => r.length > 150)
  .map(([w, r]) => ({ w, v: mean(r) }));
const pipes = json('derived/ci-daily-median.json')
  .filter((r) => r.median_s != null)
  .map((r) => ({ d: r.day, p: r.pipeline, v: r.median_s }));
const P = (p, a = '0', b = '9') => pipes.filter((r) => r.p === p && r.d >= a && r.d <= b);
const runs = json('synthetic/ci-runs.json').map((r) => ({
  k: [r.pipeline, r.branch, r.result, r.trigger].join(' · '),
  at: la(r.started_at),
  v: r.duration_s,
}));
const R = (k, a = '0', b = '9') => runs.filter((r) => r.k === k && r.at >= a && r.at <= b);
const ha = json('derived/ha-states.json'),
  end = Math.max(...ha.map((r) => Date.parse(r.last_changed)));
const H = (id) => {
  const rows = ha
      .filter((r) => r.entity_id.endsWith(id))
      .sort((a, b) => (a.last_changed < b.last_changed ? -1 : 1)),
    out = [];
  for (const r of rows) {
    const t = Date.parse(r.last_changed);
    if (out.at(-1)?.s !== r.state) {
      if (out.length) out.at(-1).e = t;
      out.push({ s: r.state, t, e: end });
    }
  }
  return out;
};
const total = (id, s) =>
    H(id)
      .filter((x) => x.s === s)
      .reduce((t, x) => t + x.e - x.t, 0) / 1e3,
  whole = (id) => H(id).reduce((t, x) => t + x.e - x.t, 0) / 1e3;
const steps = json('synthetic/run-steps.json').filter((r) => r.started_at),
  took = (r) => (Date.parse(r.finished_at) - Date.parse(r.started_at)) / 1e3,
  step = (n) => steps.find((r) => r.name === n);
const leaf = steps
  .filter((r) => !steps.some((q) => q.parent_id === r.id))
  .reduce((m, r) => (took(r) > took(m) ? r : m));

const n = (truth, off = 5) => ({ type: 'number', truth, off }),
  pts = (truth, off = 3) => ({ type: 'points', truth, off }),
  len = (truth, off = 5) => ({ type: 'length', truth, off }),
  date = (truth) => ({ type: 'date', truth }),
  one = (truth, ...of) => ({ type: 'choice', truth, of });
const UPS = ['up', 'down', 'about the same'],
  W = ['web', 'mobile', 'desktop', 'tablet'],
  PI = ['nightly', 'build', 'test', 'deploy'];
const pc = (a, b) => (b / a - 1) * 100;
const NS = 'nightly · main · succeeded · schedule',
  NF = 'nightly · main · failed · schedule';
const both = Object.values(Object.groupBy(users, (r) => r.date)).some(
  (d) => d.find((r) => r.platform === 'mobile')?.v > d.find((r) => r.platform === 'web')?.v,
);

export const QUESTIONS = {
  users: [
    ['extremum', 'On what date did web have the most active users?', date(max(U('web'), 'v').date)],
    [
      'extremum',
      'What was the lowest number of active users on desktop on any day?',
      n(min(U('desktop'), 'v').v, 1),
    ],
    [
      'value',
      'About how many active users did mobile have on October 15?',
      n(U('mobile').find((r) => r.date === '2026-10-15').v, 10),
    ],
    [
      'value',
      'About how many active users did web have on November 14, a Saturday?',
      n(U('web').find((r) => r.date === '2026-11-14').v, 10),
    ],
    ['part', "What was mobile's average in October?", n(mean(U('mobile', '10')), 3)],
    [
      'part',
      "By about what percentage did web's average change from September to November?",
      pts(pc(mean(U('web', '09')), mean(U('web', '11')))),
    ],
    [
      'filter',
      'On about how many days did web have more than 14,000 active users?',
      n(U('web').filter((r) => r.v > 14000).length, 15),
    ],
    [
      'part-extremum',
      "What was tablet's highest number of active users on any day in October?",
      n(max(U('tablet', '10'), 'v').v, 2),
    ],
    ['overall', "What was desktop's average over the whole period?", n(mean(U('desktop')), 2)],
    [
      'trend',
      "Over the whole period, did desktop's active users go up, go down, or stay about the same?",
      one('about the same', ...UPS),
    ],
    [
      'trend',
      "Over the whole period, did web's active users go up, go down, or stay about the same?",
      one('up', ...UPS),
    ],
    ['compare', 'Which platform has the second most active users on average?', one('mobile', ...W)],
    [
      'compare',
      "Which platform's active users grew by the largest percentage over the period?",
      one('mobile', ...W),
    ],
    [
      'compare',
      'Was there any day when mobile had more active users than web?',
      one(both ? 'yes' : 'no', 'yes', 'no'),
    ],
  ],
  bridge: [
    ['extremum', 'What was the highest hourly count for fremont_bridge?', n(max(bridge, 'v').v, 1)],
    [
      'extremum',
      'On what date was the highest hourly count for fremont_bridge_sb?',
      date(max(bridge, 'sb').d),
    ],
    [
      'value',
      'About what was the count for fremont_bridge in the hour from 17:00 on April 15?',
      n(bridge.find((r) => r.d === '2025-04-15' && r.h === '17').v, 10),
    ],
    ['part', 'What was the average hourly count for fremont_bridge in April?', n(mean(B('04')), 3)],
    [
      'part',
      "By about what percentage did fremont_bridge's average hourly count change from March to April?",
      pts(pc(mean(B('03')), mean(B('04')))),
    ],
    [
      'part-extremum',
      'Which calendar week had the highest average for fremont_bridge? Give the date of its Monday.',
      date(max(weeks, 'v').w),
    ],
    [
      'overall',
      'What was the average hourly count for fremont_bridge over the whole period?',
      n(mean(bridge), 2),
    ],
    [
      'trend',
      'Over the whole period, did counts on fremont_bridge go up, go down, or stay about the same?',
      one('up', ...UPS),
    ],
    [
      'compare',
      'Which has more crossings on average, fremont_bridge_nb or fremont_bridge_sb?',
      one('fremont_bridge_nb', 'fremont_bridge_nb', 'fremont_bridge_sb'),
    ],
    [
      'compare',
      "On average, how many times fremont_bridge_sb's count is fremont_bridge_nb's?",
      n(avg(bridge.map((r) => r.nb)) / avg(bridge.map((r) => r.sb)), 5),
    ],
  ],
  pipelines: [
    ['extremum', "On what date was nightly's median longest?", date(max(P('nightly'), 'v').d)],
    ['extremum', "What was test's longest daily median?", len(max(P('test'), 'v').v, 1)],
    [
      'value',
      "About how long was deploy's median on October 20?",
      len(P('deploy').find((r) => r.d === '2026-10-20').v, 10),
    ],
    [
      'value',
      "About how long was nightly's median on November 20?",
      len(P('nightly').find((r) => r.d === '2026-11-20').v, 10),
    ],
    [
      'part',
      "What was the average of build's daily medians in October?",
      len(mean(P('build', '2026-10-01', '2026-10-31')), 3),
    ],
    [
      'part',
      "What was the average of nightly's daily medians in the week from Monday, November 2?",
      len(mean(P('nightly', '2026-11-02', '2026-11-08')), 5),
    ],
    [
      'overall',
      "What was the average of test's daily medians over the whole period?",
      len(mean(P('test')), 2),
    ],
    [
      'trend',
      "Over the whole period, did build's median go up, go down, or stay about the same?",
      one('about the same', ...UPS),
    ],
    [
      'trend',
      "Over the whole period, did nightly's median go up, go down, or stay about the same?",
      one('down', ...UPS),
    ],
    ['compare', 'Which pipeline is the second slowest on average?', one('test', ...PI)],
    [
      'compare',
      "Which pipeline's average changed by the largest percentage over the period, up or down?",
      one('nightly', ...PI),
    ],
  ],
  runs: [
    ['extremum', `What was the longest run of ${NS}?`, len(max(R(NS), 'v').v, 1)],
    [
      'extremum',
      'On what date was the shortest run of deploy · main · succeeded · push?',
      date(min(R('deploy · main · succeeded · push'), 'v').at.slice(0, 10)),
    ],
    [
      'value',
      `About how long did ${NS} take on October 20?`,
      len(R(NS).find((r) => r.at.startsWith('2026-10-20'))?.v, 10),
    ],
    ['part', `What was the average of ${NS} in October?`, len(mean(R(NS, '2026-10-01', '2026-10-31 24')), 3)],
    [
      'overall',
      'What was the average of test · main · succeeded · push over the whole period?',
      len(mean(R('test · main · succeeded · push')), 2),
    ],
    [
      'trend',
      'Over the whole period, did build · main · succeeded · push get longer (up), get shorter (down), or stay about the same?',
      one('about the same', ...UPS),
    ],
    [
      'compare',
      'Which of the ten lines has the shortest runs on average? Give its full name.',
      one('deploy · main · succeeded · push'),
    ],
    [
      'compare',
      'Which of the ten lines has the third longest runs on average? Give its full name.',
      one('test · main · failed · push'),
    ],
    [
      'compare',
      `On average, how many times as long as ${NF} did ${NS} take?`,
      n(mean(R(NS)) / mean(R(NF)), 5),
    ],
  ],
  home: [
    [
      'overall',
      'For about what percentage of the time was light_1 on?',
      pts((total('light_1', 'on') / whole('light_1')) * 100, 2),
    ],
    [
      'overall',
      'How many separate times was light_1 on?',
      n(H('light_1').filter((x) => x.s === 'on').length, 1),
    ],
    [
      'extremum',
      "How long was light_1's longest unbroken stretch of being off?",
      len(
        Math.max(
          ...H('light_1')
            .filter((x) => x.s === 'off')
            .map((x) => x.e - x.t),
        ) / 1e3,
        5,
      ),
    ],
    [
      'value',
      'What state was light_1 in at the end of the period?',
      one(H('light_1').at(-1).s, 'on', 'off', 'unavailable'),
    ],
    [
      'value',
      'What state was problem_1 in at the end of the period?',
      one(H('problem_1').at(-1).s, 'on', 'off', 'unavailable'),
    ],
    [
      'value',
      'What state was light_1 in at 20:00 on January 8?',
      one(
        H('light_1').find(
          (x) => x.t <= Date.parse('2026-01-09T04:00Z') && x.e > Date.parse('2026-01-09T04:00Z'),
        ).s,
        'on',
        'off',
        'unavailable',
      ),
    ],
    [
      'value',
      'On what date did battery_1 become unavailable?',
      date(la(H('battery_1').find((x) => x.s === 'unavailable').t).slice(0, 10)),
    ],
    [
      'overall',
      'On average, how long did problem_1 stay on each time it came on?',
      len(total('problem_1', 'on') / H('problem_1').filter((x) => x.s === 'on').length, 8),
    ],
    [
      'compare',
      'Which device was unavailable for the longest in total?',
      one('light_2', 'battery_1', 'problem_1', 'light_1', 'light_2', 'switch_1', 'switch_2', 'switch_3'),
    ],
    [
      'compare',
      'Which of switch_1, switch_2 and switch_3 was unavailable for the longest in total?',
      one('switch_2', 'switch_1', 'switch_2', 'switch_3'),
    ],
    [
      'compare',
      'Which was on for a larger share of the time, light_1 or problem_1?',
      one('light_1', 'light_1', 'problem_1'),
    ],
  ],
  release: [
    ['filter', 'Which step that failed is the most deeply nested?', one('smoke tests')],
    ['overall', 'How long did the whole release take?', len(took(step('release #482')), 1)],
    [
      'compare',
      'Which of the stages Build, Test and Deploy took longest?',
      one('Build', 'Build', 'Test', 'Deploy'),
    ],
    [
      'overall',
      "About what percentage of the release's time did Build take?",
      pts((took(step('Build')) / took(step('release #482'))) * 100, 2),
    ],
    [
      'trend',
      'Did the stages Build, Test and Deploy run one after another, or did they overlap?',
      one('one after another', 'one after another', 'overlap'),
    ],
    ['value', 'How long did the smoke tests step take?', len(took(step('smoke tests')), 5)],
    ['part-extremum', 'Which job inside Build took longest?', one('Windows')],
    ['extremum', 'Of the steps with nothing inside them, which took longest?', one(leaf.name)],
    ['filter', 'How many spans failed?', n(steps.filter((r) => r.result === 'failed').length, 1)],
    [
      'value',
      'How long after the release started did the Deploy stage start?',
      len((Date.parse(step('Deploy').started_at) - Date.parse(step('release #482').started_at)) / 1e3, 3),
    ],
  ],
};
if (process.argv[2] === 'show')
  for (const [c, qs] of Object.entries(QUESTIONS)) {
    console.log('\n' + c);
    qs.forEach(([k, q, a], i) =>
      console.log(
        `${i + 1}. [${k}] ${q} => ${typeof a.truth === 'number' ? +a.truth.toFixed(2) : a.truth}${a.off ? ` ±${a.off}` : ''}`,
      ),
    );
  }
