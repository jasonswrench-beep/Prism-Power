import type { Answer, AxisName } from './core';

/** A number that can't pass 1 (α, β, power), in APA style: no zero before the point. */
export function probability(p: number, places = 3): string {
  const least = 10 ** -places;
  if (p > 0 && p < least) return `< ${least.toFixed(places).slice(1)}`;
  if (p < 1 && p > 1 - least) return `> ${(1 - least).toFixed(places).slice(1)}`;
  return p.toFixed(places).replace(/^0/, '');
}

export function decimal(x: number, places = 2): string {
  return x.toFixed(places);
}

export function count(n: number): string {
  return n.toLocaleString('en-US');
}

/** What was typed, as a number, or null when it isn't one. Accepts .05, 0.05 and 1,000. */
export function parse(text: string): number | null {
  const t = text.trim().replace(/,(?=\d{3}(\D|$))/g, '');
  return /^[-+]?(\d+\.?\d*|\.\d+)$/.test(t) ? Number(t) : null;
}

const probabilities: AxisName[] = ['power', 'alpha', 'beta'];

export function axisValue(axis: AxisName, v: number): string {
  if (axis === 'total_n') return count(v);
  return probabilities.includes(axis) ? probability(v) : decimal(v);
}

export const axisTitle: Record<AxisName, string> = {
  total_n: 'Total participants',
  effect: 'Effect size (d)',
  power: 'Power',
  alpha: 'Alpha',
  beta: 'Beta (chance of missing the effect)',
  width: 'Interval width (standard deviations)',
};

/** About five round tick values covering lo to hi. */
export function ticks(lo: number, hi: number, wanted = 5): number[] {
  const raw = (hi - lo) / wanted;
  const size = 10 ** Math.floor(Math.log10(raw));
  const step = size * ([1, 2, 2.5, 5, 10].find((m) => m * size >= raw * 0.7) ?? 10);
  const out: number[] = [];
  for (let i = Math.ceil(lo / step - 1e-9); i * step <= hi + step * 1e-9; i += 1) out.push(Number((i * step).toPrecision(12)));
  return out;
}

export function tickLabel(axis: AxisName, v: number): string {
  if (axis === 'total_n') return count(v);
  const text = String(Number(v.toPrecision(3)));
  return probabilities.includes(axis) && v > 0 && v < 1 ? text.replace(/^0/, '') : text;
}

/** The answer's headline and one plain sentence. */
export function headline(a: Answer, asked: { confidence: number | null; beta_alpha: number | null; tails: number }): { figure: string; label: string; sentence: string } {
  const groups = `${count(a.n1)} in group 1 and ${count(a.n2)} in group 2`;
  const sided = asked.tails === 1 ? 'one-sided' : 'two-sided';
  const d = decimal(a.d ?? 0);
  switch (a.mode) {
    case 'a_priori':
      return { figure: count(a.total), label: 'participants needed', sentence: `With ${groups}, a ${sided} test has power of ${probability(a.power!)} to detect a true difference of d = ${d}.` };
    case 'achieved':
      return { figure: probability(a.power!), label: 'power', sentence: `If the true difference is d = ${d}, a ${sided} test with ${groups} would detect it about ${percent(a.power!)} of the time.` };
    case 'sensitivity':
      return { figure: decimal(a.d!, 3), label: 'smallest detectable d', sentence: `With ${groups}, a ${sided} test has power of ${probability(a.power!)} for a true difference of this size. It is more likely to miss smaller ones.` };
    case 'criterion': {
      const q = asked.beta_alpha ?? 1;
      const balance = q === 1 ? 'the two kinds of error are equally likely' : `missing the effect is ${q} times as likely as a false alarm`;
      return { figure: probability(a.alpha!), label: 'alpha', sentence: `At this alpha, ${balance} when the true difference is d = ${d}, with ${groups}. Beta is ${probability(a.beta!)}.` };
    }
    case 'precision':
      return { figure: count(a.total), label: 'participants needed', sentence: `With ${groups}, the ${decimal((asked.confidence ?? 0) * 100, 2).replace(/\.?0+$/, '')}% confidence interval for the mean difference would be about ${decimal(a.width!, 3)} standard deviations wide.` };
  }
}

function percent(p: number): string {
  if (p > 0.99 && p < 1) return 'more than 99%';
  if (p < 0.01) return 'less than 1%';
  return `${Math.round(p * 100)}%`;
}
