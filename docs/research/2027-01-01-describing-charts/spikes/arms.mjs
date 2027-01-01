// The charts and the versions compared. Run from the repo's root.
import { text } from './versions.mjs';
const F = 'tests/fixtures/';
export const CHARTS = {
  users: ['linechart', F + 'synthetic/daily-users.csv', '--y', 'active_users'],
  bridge: ['linechart', F + 'seattle/fremont-bridge.csv'],
  pipelines: ['linechart', F + 'derived/ci-daily-median.json', '--y', 'median_s'],
  runs: ['linechart', F + 'synthetic/ci-runs.json'],
  home: ['timeline', F + 'derived/ha-states.json'],
  release: ['flamechart', F + 'synthetic/run-steps.json'],
};
export const ARMS = {
  draft: {},
  change: { change: true, share: true, states: true },
  calendar: { cut: 'calendar', last: true },
  compare: { compare: true },
  order: { order: true },
  // Added after the first six were scored.
  weeks: { cut: 'weeks' },
  dated: { cut: 'weeks', dates: true },
  final: { cut: 'weeks', dates: true, order: true, words: true, last: true, states: true },
  // Added after `final` was scored, to compare the two ways to cut with everything else the same.
  rounded: { cut: 'weeks', dates: true, order: true, words: true, last: true, states: true, three: true },
  months: { cut: 'calendar', order: true, words: true, last: true, states: true, three: true },
  steps: { cut: 'steps', order: true, words: true, last: true, states: true, three: true },
  all: { cut: 'weeks', change: true, compare: true, words: true, share: true, last: true, states: true },
};
if (process.argv[2] === 'show')
  for (const [a, o] of Object.entries(ARMS))
    for (const [c, args] of Object.entries(CHARTS)) {
      const t = text(args, o);
      if (!process.argv[3] || process.argv[3].split(',').includes(c))
        console.log(`\n### ${a} ${c} [${t.join(' ').length}]\n${t.join('\n')}`);
    }
