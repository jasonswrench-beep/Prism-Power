// The methods paragraph, in APA style. *Asterisks* mark italics, for the screen and for pasting.

import type { Answer } from './core';
import { alphaValue, count, decimal, effectValue, groups, probability } from './format';
import { CITED, tailed, testOf, text, value, type Plan } from './plan';
import { TERMS, type Field } from './tests';

const HOME = 'https://github.com/jasonswrench-beep/Prism-Power';

/** Puts the symbols APA sets in italics between asterisks. */
const slanted = (text: string) => text.replace(/\b([drwf])(?= = )/g, '*$1*').replace(/R²/g, '*R*²').replace(/^([wf])$/, '*$1*');

function where(plan: Plan): string {
  const cited = plan.citation.trim() ? ` (${plan.citation.trim()})` : '';
  const cautious = plan.cautious ? `, ${plan.cautious}` : '';
  switch (plan.source) {
    case 'smallest':
      return 'This is the smallest effect that would matter for our research question.';
    case 'study':
      return `This effect size comes from a published study${cited}${cautious}.`;
    case 'meta':
      return `This effect size comes from a meta-analysis${cited}${cautious}.`;
    case 'pilot':
      return `This effect size comes from a pilot study${cited}${cautious}.`;
    case 'rough':
      return 'With no better estimate available, this effect size is a conventional benchmark (Cohen, 1988).';
    case 'same':
      return 'This effect size is the one observed in this study.';
  }
}

/** The parts of the design that the power depends on and that the test's name leaves out. */
function design(plan: Plan): string {
  const n = (f: Field) => text(plan, f).trim();
  const predictors = `${n('predictors')} predictor${n('predictors') === '1' ? '' : 's'}`;
  switch (plan.test) {
    case 'chisq_fit':
      return ` with ${n('groups')} categories`;
    case 'chisq_independence':
      return ` in a ${n('rows')} × ${n('columns')} table`;
    case 'anova_factorial': {
      const cells = [n('levels_a'), n('levels_b'), ...(n('levels_c') === '1' ? [] : [n('levels_c')])].join(' × ');
      const name = TERMS.find((t) => t.id === n('term'))!.name.replace(/^M/, 'm');
      return ` (the ${name} in a ${cells} design)`;
    }
    case 'regression_r2':
      return ` with ${predictors}`;
    case 'regression_increase':
      return ` (${n('tested')} of ${predictors} tested; the others explain an *R*² of ${effectValue({ ...testOf(plan), bounded: true }, value(plan, 'baseline') ?? 0)})`;
    case 'regression_coefficient':
      return ` with ${predictors} (the others explain an *R*² of ${effectValue({ ...testOf(plan), bounded: true }, value(plan, 'baseline') ?? 0)})`;
    default:
      return '';
  }
}

export function paragraph(plan: Plan, a: Answer, version: string, date: Date): string {
  const test = testOf(plan);
  const name = test.apa + design(plan);
  const prism = `Prism Power (Version ${version}; Wrench, 2026)`;
  const day = date.toLocaleDateString('en-US', { year: 'numeric', month: 'long', day: 'numeric' });
  const truth = slanted(test.truth(effectValue(test, a.effect ?? 0, plan.mode === 'sensitivity' ? 3 : undefined), (f) => effectValue({ ...test, bounded: true }, value(plan, f) ?? 0)));
  const who = groups(test, a);
  const sample = a.n2 === undefined && a.cells === 1 ? who : `${count(a.total)} participants (${who})`;
  const m = value(plan, 'comparisons');
  const correction = a.alpha_overall === undefined ? '' : ` (${alphaValue(a.alpha!)} for each of ${m} tests, with a ${plan.typed.adjustment === 'sidak' ? 'Šidák' : 'Bonferroni'} correction)`;
  const alpha = `${tailed(plan) ? (plan.tails === 1 ? 'a one-sided ' : 'a two-sided ') : 'an '}alpha of ${alphaValue(a.alpha_overall ?? a.alpha ?? 0)}${correction}`;
  const r = a.recruit;
  const lost = `${decimal((value(plan, 'dropout') ?? 0) * 100, 1).replace(/\.0$/, '')}%`;
  const extra = !r ? '' : ` Allowing for ${lost} dropout, we plan to recruit ${count(r.total)} ${test.pairs ? 'pairs' : 'participants'}${r.n2 !== undefined ? ` (${count(r.n1)} and ${count(r.n2)})` : a.cells > 1 ? ` (${count(r.n1)} in each ${test.id === 'anova_factorial' ? 'cell' : 'group'})` : ''}.`;
  const planned = plan.mode === 'sensitivity' || a.effect === undefined ? '' : ` ${where(plan)}`;
  const run = ` The analysis was run on ${day}.`;
  switch (plan.mode) {
    case 'a_priori':
      return `We used ${prism} to plan the sample size for ${name}. With ${alpha}, ${sample} are needed for power of at least ${probability(value(plan, 'power') ?? 0, 2)} to detect ${truth}.${planned}${extra}${run}`;
    case 'achieved':
      return `We used ${prism} to calculate the power of ${name}. With ${sample} and ${alpha}, the test has power of ${probability(a.power!, 2)} to detect ${truth}.${planned}${run}`;
    case 'sensitivity': {
      const below = a.effect_below === undefined ? '' : ` (or, in the other direction, ${effectValue(test, a.effect_below, 3)})`;
      return `We used ${prism} to find the smallest effect that ${name} could reliably detect. With ${sample} and ${alpha}, the test has power of ${probability(a.power!, 2)} to detect ${truth}${below}.${run}`;
    }
    case 'criterion': {
      const q = value(plan, 'beta_alpha') ?? 1;
      const balance = q === 1 ? 'equal' : q > 1 ? `${q} times as large as alpha` : `${q} of alpha`;
      return `We used ${prism} to choose an alpha for ${name} that balances the two kinds of error. With ${sample} and ${truth}, an alpha of ${alphaValue(a.alpha!)}${tailed(plan) ? (plan.tails === 1 ? ' (one-sided)' : ' (two-sided)') : ''} makes beta ${q === 1 ? 'equal to alpha' : balance}.${planned}${run}`;
    }
    case 'precision': {
      const level = decimal((value(plan, 'confidence') ?? 0) * 100, 2).replace(/\.?0+$/, '');
      const unit = test.widthUnit ? ` ${test.widthUnit}` : '';
      return `We used ${prism} to plan the sample size for a precise estimate from ${name}. With ${sample}, the ${level}% confidence interval for ${slanted(test.interval)} is expected to be no more than ${effectValue({ ...test, bounded: undefined }, value(plan, 'width') ?? 0)}${unit} wide${test.widthAlone ? '' : `, given ${truth}`}.${planned}${extra}${run}`;
    }
  }
}

export function references(plan: Plan, a: Answer, version: string): string[] {
  const uses = a.effect !== undefined && plan.mode !== 'sensitivity';
  return [
    ...(uses && plan.source === 'rough' ? ['Cohen, J. (1988). *Statistical power analysis for the behavioral sciences* (2nd ed.). Lawrence Erlbaum Associates.'] : []),
    ...(uses && CITED.includes(plan.source) && plan.cautious.includes('cautious limit') ? ['Perugini, M., Gallucci, M., & Costantini, G. (2014). Safeguard power as a protection against imprecise power estimates. *Perspectives on Psychological Science*, *9*(3), 319–332. https://doi.org/10.1177/1745691614528519'] : []),
    `Wrench, J. S. (2026). *Prism Power* (Version ${version}) [Computer software]. ${HOME}`,
  ];
}

/** Splits marked text into plain and italic runs. */
export function runs(marked: string): { text: string; italic: boolean }[] {
  return marked.split('*').map((text, i) => ({ text, italic: i % 2 === 1 })).filter((r) => r.text !== '');
}
export const plain = (marked: string) => runs(marked).map((r) => r.text).join('');
const escape = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
export const html = (marked: string) => runs(marked).map((r) => (r.italic ? `<em>${escape(r.text)}</em>` : escape(r.text))).join('');
