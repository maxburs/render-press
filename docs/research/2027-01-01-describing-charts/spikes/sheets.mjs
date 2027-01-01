// Writes one sheet per version: six descriptions, each with its questions.
import { writeFileSync } from 'node:fs';
import { ARMS, CHARTS } from './arms.mjs';
import { QUESTIONS } from './questions.mjs';
import { text } from './versions.mjs';
export const SHEET = {
  elm: 'compare',
  fir: 'all',
  ash: 'draft',
  oak: 'order',
  yew: 'calendar',
  bay: 'change',
  box: 'dated',
  gum: 'weeks',
  nut: 'final',
  ivy: 'rounded',
  fig: 'months',
  sky: 'steps',
};
const HOW = {
  number: 'a number',
  points: 'a percentage, with a minus sign for a fall',
  length: 'a length as h:mm:ss',
  date: 'a date as YYYY-MM-DD',
  choice: 'a name',
};
if (process.argv[2] === 'write')
  for (const [sheet, arm] of Object.entries(SHEET)) {
    const out = [
      '# Questions about six charts',
      '',
      "You can't see the charts. Each has a description below, made by a program, and questions about the data behind it.",
      '',
      "- Answer from the description alone. Don't look for the data or the charts, and don't run code: work any sums out yourself.",
      '- If the description supports only an estimate, give your best one.',
      '- If it gives you nothing to go on, answer "can\'t tell".',
      '- The brackets after each question say what kind of answer to give.',
      '',
    ];
    for (const [c, qs] of Object.entries(QUESTIONS)) {
      out.push(`## ${c}`, '', '```', ...text(CHARTS[c], ARMS[arm]), '```', '');
      qs.forEach(([, q, a], i) =>
        out.push(`- **${c}-${i + 1}.** ${q} [${a.of?.length ? a.of.join(', ') : HOW[a.type]}]`),
      );
      out.push('');
    }
    writeFileSync(new URL(`sheets/${sheet}.md`, import.meta.url), out.join('\n'));
  }
