import type { Answer, AxisName, Measure } from './core';
import type { Field, TestInfo } from './tests';

/** A number that can't pass 1 (α, β, power), in APA style: no zero before the point. */
export function probability(p: number, places = 3): string {
  const least = 10 ** -places;
  if (p > 0 && p < least) return `< ${least.toFixed(places).slice(1)}`;
  if (p < 1 && p > 1 - least) return `> ${(1 - least).toFixed(places).slice(1)}`;
  return p.toFixed(places).replace(/^0/, '');
}

/** An alpha, with a third figure where rounding to two would change it: .05, .0125. */
export function alphaValue(p: number): string {
  if (p < 0.00001) return '< .00001';
  const text = Number(p.toPrecision(3)).toFixed(7).replace(/(\.\d\d\d*?)0+$/, '$1');
  return text.replace(/^0/, '');
}

export function decimal(x: number, places = 2): string {
  return x.toFixed(places);
}

/** An effect with the decimals it needs: two, or more where rounding would change it. */
export function effectValue(test: TestInfo, x: number, places?: number): string {
  const small = x !== 0 && Math.abs(x) < 0.01 ? 5 : 4;
  const text = places !== undefined && Math.abs(x) >= 0.01 ? x.toFixed(places) : x.toFixed(small).replace(/(\.\d\d\d*?)0+$/, '$1');
  return (test.bounded ? text.replace(/^(-?)0\./, '$1.') : text).replace(/^-/, '−');
}

export function count(n: number): string {
  return n.toLocaleString('en-US');
}

/** What was typed, as a number, or null when it isn't one. Accepts .05, 0.05 and 1,000. */
export function parse(text: string): number | null {
  // A comma counts only where it groups thousands. In 0,500 it stands for a decimal point, so that isn't read as 500.
  const typed = text.trim();
  const t = /^[-+]?[1-9]\d{0,2}(,\d{3})+(\.\d*)?$/.test(typed) ? typed.replace(/,/g, '') : typed;
  return /^[-+]?(\d+\.?\d*|\.\d+)$/.test(t) ? Number(t) : null;
}

/** The core's message about a box, with how to write the number where a comma was typed for a decimal point. */
export function withPoint(message: string, typed: string): string {
  const comma = typed.trim().split(/[\s;]+/).find((t) => /^[-+]?\d*,\d+$/.test(t) && parse(t) === null);
  return comma ? `${message} Use a point for decimals, such as ${comma.replace(',', '.')}.` : message;
}

const probabilities: AxisName[] = ['power', 'alpha', 'beta'];

export function axisValue(test: TestInfo, axis: Measure, v: number): string {
  if (axis === 'total_n') return count(v);
  if (axis === 'effect') return effectValue(test, v, 3);
  if (axis === 'alpha') return alphaValue(v);
  if (axis === 'confidence') return alphaValue(v);
  return probabilities.includes(axis as AxisName) ? probability(v) : decimal(v, 3);
}

export function axisTitle(test: TestInfo, axis: Measure): string {
  switch (axis) {
    case 'total_n':
      return test.pairs ? 'Pairs' : 'Total participants';
    case 'effect':
      return test.effectName;
    case 'power':
      return 'Power';
    case 'alpha':
      return 'Alpha';
    case 'beta':
      return 'Beta (chance of missing the effect)';
    case 'width':
      return 'Interval width';
    case 'confidence':
      return 'Confidence level';
  }
}

/** About five round tick values covering lo to hi. */
export function ticks(lo: number, hi: number, wanted = 5): number[] {
  const raw = (hi - lo) / wanted;
  const size = 10 ** Math.floor(Math.log10(raw));
  const step = size * ([1, 2, 2.5, 5, 10].find((m) => m * size >= raw * 0.7) ?? 10);
  const out: number[] = [];
  for (let i = Math.ceil(lo / step - 1e-9); i * step <= hi + step * 1e-9; i += 1) out.push(Number((i * step).toPrecision(12)));
  return out;
}

export function tickLabel(test: TestInfo, axis: AxisName, v: number): string {
  if (axis === 'total_n') return count(v);
  const text = String(Number(v.toPrecision(3))).replace(/^-/, '−');
  const bounded = probabilities.includes(axis) || (axis === 'effect' && test.bounded);
  return bounded && Math.abs(v) < 1 ? text.replace(/^(−?)0\./, '$1.') : text;
}

export function groups(test: TestInfo, a: Answer): string {
  if (a.n2 !== undefined) return `${count(a.n1)} in group 1 and ${count(a.n2)} in group 2`;
  if (test.size === 'cells') return `${count(a.n1)} in each of ${a.cells} ${test.id === 'anova_factorial' ? 'cells' : 'groups'}`;
  return `${count(a.n1)} ${test.pairs ? 'pairs' : 'participants'}`;
}

export interface Asked {
  tails: number;
  value: (f: Field) => number | null;
}

/** The answer's headline and one plain sentence, with a second where a caution is due. */
export function headline(test: TestInfo, a: Answer, asked: Asked): { figure: string; label: string; sentence: string; notes: string[] } {
  const who = groups(test, a);
  const it = !test.tailed ? 'the test' : asked.tails === 1 ? 'a one-sided test' : 'a two-sided test';
  const truth = (places?: number) => test.truth(effectValue(test, a.effect ?? 0, places), (f) => effectValue({ ...test, bounded: true }, asked.value(f) ?? 0));
  const who2 = (n1: number, n2?: number) => (n2 !== undefined ? ` (${count(n1)} in group 1 and ${count(n2)} in group 2)` : a.cells > 1 ? ` (${count(n1)} in each ${test.id === 'anova_factorial' ? 'cell' : 'group'})` : '');
  const notes: string[] = [];
  if (a.recruit) notes.push(`Recruit ${count(a.recruit.total)} ${test.pairs ? 'pairs' : 'participants'}${who2(a.recruit.n1, a.recruit.n2)}, so that enough remain if ${decimal((asked.value('dropout') ?? 0) * 100, 1).replace(/\.0$/, '')}% drop out.`);
  if (a.alpha_overall !== undefined) notes.push(`Each test uses an alpha of ${alphaValue(a.alpha!)}, so that all of them together keep the overall alpha of ${alphaValue(a.alpha_overall)}.`);
  if (a.steady_total !== undefined) notes.push(`This test counts whole ${test.pairs ? 'pairs' : 'people'}, so its power moves up and down a little as the sample grows. From a total of ${count(a.steady_total)} it stays at your target or above.`);
  const needed = `${test.pairs ? 'pairs' : 'participants'} needed`;
  switch (a.mode) {
    case 'a_priori':
      return { figure: count(a.total), label: needed, sentence: `With ${who}, ${it} has power of ${probability(a.power!)} to detect ${truth()}.`, notes };
    case 'achieved':
      return { figure: probability(a.power!), label: 'power', sentence: `Given ${truth()}, ${it} with ${who} would give a significant result about ${percent(a.power!)} of the time.`, notes };
    case 'sensitivity': {
      const found = effectValue(test, a.effect!, 3);
      if (!test.placed) return { figure: found, label: `smallest detectable ${test.symbol}`, sentence: `With ${who}, ${it} has power of ${probability(a.power!)} to detect ${truth(3)}. It is more likely to miss a smaller effect.`, notes };
      // The curve starts at the comparison value, so it shows which way this effect lies.
      const above = a.effect! > (a.curve?.points[0]?.[0] ?? 0);
      const either = a.effect_below === undefined ? '' : `, or ${effectValue(test, a.effect_below, 3)} or lower${asked.tails === 1 ? ' if that is the direction you predict' : ''}`;
      return { figure: found, label: `detectable ${test.symbol}`, sentence: `With ${who}, ${it} has power of at least ${probability(a.power!)} if the true ${test.symbol} is ${found} or ${above ? 'higher' : 'lower'}${either}. It is more likely to miss a smaller difference.`, notes };
    }
    case 'criterion': {
      const q = asked.value('beta_alpha') ?? 1;
      const balance = q === 1 ? 'the two kinds of error are equally likely' : `missing the effect is ${q} times as likely as a false alarm`;
      return { figure: alphaValue(a.alpha!), label: 'alpha', sentence: `With ${who}, ${balance} at this alpha, given ${truth()}. Beta is ${probability(a.beta!)}.`, notes };
    }
    case 'precision': {
      const level = decimal((asked.value('confidence') ?? 0) * 100, 2).replace(/\.?0+$/, '');
      const unit = test.widthUnit ? ` ${test.widthUnit}` : '';
      const planned = test.widthAlone ? '' : ', if the sample comes out as planned';
      return { figure: count(a.total), label: needed, sentence: `With ${who}, the ${level}% confidence interval for ${test.interval} would be about ${decimal(a.width!, 3)}${unit} wide${planned}.`, notes };
    }
  }
}

const STATS: Record<string, string> = {
  df: 'Degrees of freedom',
  df1: 'Degrees of freedom (effect)',
  df2: 'Degrees of freedom (error)',
  critical_t: 'Critical t',
  critical_r: 'Critical r',
  critical_z: 'Critical z',
  critical_f: 'Critical F',
  critical_chisq: 'Critical χ²',
  noncentrality: 'Noncentrality',
  expected_z: 'Expected z',
  reject_from: 'Significant at this count or more',
  reject_to: 'Significant at this count or fewer',
  actual_alpha: 'Actual alpha',
  expected_discordant: 'Pairs expected to change',
  odds_ratio: 'Odds ratio',
  h: 'Cohen’s h',
  q: 'Cohen’s q',
  partial_eta2: 'Partial η²',
  f2: 'Cohen’s f²',
};

/** The details list. */
export function details(test: TestInfo, a: Answer): [string, string][] {
  const rows: [string, string][] = [];
  if (a.n2 !== undefined) rows.push(['Group 1', count(a.n1)], ['Group 2', count(a.n2)]);
  if (test.size === 'cells') rows.push([test.id === 'anova_factorial' ? 'In each cell' : 'In each group', count(a.n1)]);
  rows.push([test.pairs ? 'Pairs' : 'Total', count(a.total)]);
  if (a.effect !== undefined) rows.push([test.effectName, effectValue(test, a.effect, 3)]);
  if (a.alpha !== undefined) rows.push([a.alpha_overall === undefined ? 'Alpha' : 'Alpha for each test', alphaValue(a.alpha)]);
  if (a.recruit) rows.push([test.pairs ? 'Pairs to recruit' : 'To recruit', count(a.recruit.total)]);
  if (a.power !== undefined) rows.push(['Power', probability(a.power)]);
  if (a.beta !== undefined) rows.push(['Beta', probability(a.beta)]);
  if (a.width !== undefined) rows.push(['Interval width', decimal(a.width, 3)]);
  for (const [key, v] of a.stats) {
    const whole = key.startsWith('reject') || (key.startsWith('df') && Number.isInteger(v));
    const bounded = key === 'critical_r' || key === 'partial_eta2';
    rows.push([STATS[key] ?? key, whole ? count(v) : key === 'actual_alpha' ? alphaValue(v) : bounded ? probability(v) : decimal(v, key === 'expected_discordant' ? 1 : 3).replace(/^-/, '−')]);
  }
  return rows;
}

function percent(p: number): string {
  if (p > 0.99 && p < 1) return 'more than 99%';
  if (p < 0.01) return 'less than 1%';
  return `${Math.round(p * 100)}%`;
}
