// The tests on offer: which boxes each one needs, and the words for its inputs and answers. The numbers, and the checks
// on what is typed, all come from the core.

import type { Mode } from './core';

export type Field =
  | 'effect' | 'baseline' | 'n' | 'n1' | 'n2' | 'ratio' | 'alpha' | 'power' | 'beta_alpha' | 'width' | 'confidence' | 'sd_ratio'
  | 'discordant' | 'groups' | 'rows' | 'columns' | 'levels_a' | 'levels_b' | 'levels_c' | 'term' | 'predictors' | 'tested'
  | 'adjustment' | 'comparisons' | 'dropout';

export interface Words {
  label: string;
  help: string;
}

export interface TestInfo {
  id: string;
  family: string;
  name: string;
  /** The test inside a sentence of the methods paragraph; *asterisks* mark italics. */
  apa: string;
  /** Cohen's rough values for small, medium and large effects, where he gave them for this measure. */
  rough?: [string, string, string];
  /** One sample, two groups, or several equal groups. */
  size: 'one' | 'two' | 'cells';
  pairs?: true;
  /** Whether a direction can be chosen. */
  tailed: boolean;
  /** Boxes only this test has, shown before the effect size. */
  own: Field[];
  effect: Words;
  /** The effect on an axis and in the details, such as "Effect size (d)". */
  effectName: string;
  /** The effect as a symbol or word in the answer's label: "smallest detectable d". */
  symbol: string;
  /** The effect can't pass 1, so APA style leaves out the zero before the point. */
  bounded?: true;
  /** The effect is a value compared with another one, so "detectable" can mean above it or below it. */
  placed?: true;
  /** The planned effect in a sentence, after "a test has power of .80 to detect". */
  truth: (effect: string, typed: (f: Field) => string) => string;
  /** What the confidence interval is for. */
  interval: string;
  /** What the interval's width is measured in, when that isn't plain. */
  widthUnit?: string;
  /** Precision doesn't need the effect: the interval is as wide whatever it is. */
  widthAlone?: true;
  words?: Partial<Record<Field, Words>>;
  /** How power, and the interval, are calculated. */
  method: string;
  intervalMethod: string;
}

const D: Pick<TestInfo, 'effectName' | 'symbol' | 'truth' | 'widthUnit' | 'widthAlone'> = {
  effectName: 'Effect size (d)',
  symbol: 'd',
  truth: (e) => `a true difference of d = ${e}`,
  widthUnit: 'standard deviations',
  widthAlone: true,
};
const R: Pick<TestInfo, 'effect' | 'effectName' | 'symbol' | 'bounded' | 'truth' | 'interval'> = {
  effect: { label: 'Correlation (r)', help: 'The correlation you expect in the population, or the smallest one that would matter for your question.' },
  effectName: 'Correlation (r)',
  symbol: 'r',
  bounded: true,
  truth: (e) => `a true correlation of r = ${e}`,
  interval: 'the correlation',
};
const W: Pick<TestInfo, 'effect' | 'effectName' | 'symbol' | 'truth' | 'interval'> = {
  effect: { label: 'Effect size (Cohen’s w)', help: 'How far the true proportions are from the ones expected if there is no effect. For a 2 × 2 table, w is the same as phi.' },
  effectName: 'Effect size (w)',
  symbol: 'w',
  truth: (e) => `a true effect of w = ${e}`,
  interval: 'w',
};
const F: Pick<TestInfo, 'effect' | 'effectName' | 'symbol' | 'truth' | 'interval'> = {
  effect: { label: 'Effect size (Cohen’s f)', help: 'The spread of the true means, in standard deviations. If you know partial η², f is the square root of η² ÷ (1 − η²).' },
  effectName: 'Effect size (f)',
  symbol: 'f',
  truth: (e) => `a true effect of f = ${e}`,
  interval: 'f',
};
const PROPORTIONS: Pick<TestInfo, 'effect' | 'effectName' | 'symbol' | 'bounded' | 'placed' | 'truth' | 'interval' | 'intervalMethod' | 'words' | 'own' | 'size' | 'tailed'> = {
  size: 'two',
  tailed: true,
  own: ['baseline'],
  effect: { label: 'Group 2 proportion', help: 'The proportion you expect in the second group. Choose the smallest difference from group 1 that would matter.' },
  effectName: 'Group 2 proportion',
  symbol: 'group 2 proportion',
  bounded: true,
  placed: true,
  truth: (e, typed) => `true proportions of ${typed('baseline')} in group 1 and ${e} in group 2`,
  interval: 'the difference between the proportions',
  intervalMethod: 'Newcombe’s interval, built from the two Wilson score intervals.',
  words: { baseline: { label: 'Group 1 proportion', help: 'The proportion you expect in the first group, such as .30.' } },
};

export const TESTS: TestInfo[] = [
  {
    ...D, id: 't_independent', family: 'Means', name: 'Independent-samples t test', apa: 'an independent-samples *t* test', rough: ['.20', '.50', '.80'], size: 'two', tailed: true, own: [],
    effect: { label: 'Effect size (Cohen’s d)', help: 'The difference between the two means, in standard deviations. Use the smallest difference that would matter for your question.' },
    interval: 'the mean difference',
    method: 'Exact noncentral t, assuming equal variances in the two groups.',
    intervalMethod: 'The expected interval from Student’s t, assuming equal variances in the two groups.',
  },
  {
    ...D, id: 't_welch', family: 'Means', name: 'Welch’s t test (unequal variances)', apa: 'Welch’s *t* test', rough: ['.20', '.50', '.80'], size: 'two', tailed: true, own: ['sd_ratio'],
    effect: { label: 'Effect size (d)', help: 'The difference between the two means, divided by the square root of the average of the two variances.' },
    interval: 'the mean difference',
    widthUnit: 'average standard deviations',
    method: 'Noncentral t with Satterthwaite’s degrees of freedom.',
    intervalMethod: 'The expected interval from Welch’s t. Widths are in units of the square root of the average variance.',
  },
  {
    ...D, id: 't_paired', family: 'Means', name: 'Paired-samples t test', apa: 'a paired-samples *t* test', size: 'one', pairs: true, tailed: true, own: [],
    effect: { label: 'Effect size (d for the differences)', help: 'The mean of the differences, divided by the standard deviation of the differences (often written dz).' },
    interval: 'the mean difference',
    widthUnit: 'standard deviations of the differences',
    method: 'Exact noncentral t on the differences.',
    intervalMethod: 'The expected interval from Student’s t on the differences.',
  },
  {
    ...D, id: 't_one_sample', family: 'Means', name: 'One-sample t test', apa: 'a one-sample *t* test', rough: ['.20', '.50', '.80'], size: 'one', tailed: true, own: [],
    effect: { label: 'Effect size (Cohen’s d)', help: 'The difference between the mean and the value it is compared with, in standard deviations.' },
    interval: 'the mean',
    method: 'Exact noncentral t.',
    intervalMethod: 'The expected interval from Student’s t.',
  },
  {
    ...R, id: 'pearson', family: 'Correlation', name: 'Pearson correlation', apa: 'a test of a Pearson correlation', rough: ['.10', '.30', '.50'], size: 'one', tailed: true, own: [],
    method: 'The exact distribution of r, assuming both measures are normal.',
    intervalMethod: 'Fisher’s z interval.',
  },
  {
    ...R, id: 'point_biserial', family: 'Correlation', name: 'Point-biserial correlation', apa: 'a test of a point-biserial correlation', rough: ['.10', '.30', '.50'], size: 'one', tailed: true, own: [],
    effect: { label: 'Correlation (r)', help: 'The correlation you expect between a measure and membership in one of two groups.' },
    method: 'Exact noncentral t, treating group membership as fixed.',
    intervalMethod: 'The interval from the noncentral t.',
  },
  {
    ...R, id: 'two_correlations', family: 'Correlation', name: 'Two independent correlations', apa: 'a comparison of two independent correlations', size: 'two', tailed: true, own: ['baseline'],
    placed: true,
    effect: { label: 'Group 2 correlation', help: 'The correlation you expect in the second group. Choose the smallest difference from group 1 that would matter.' },
    effectName: 'Group 2 correlation',
    symbol: 'group 2 correlation',
    truth: (e, typed) => `true correlations of ${typed('baseline')} in group 1 and ${e} in group 2`,
    interval: 'the difference between the correlations',
    widthUnit: 'units of Fisher’s z',
    widthAlone: true,
    words: { baseline: { label: 'Group 1 correlation', help: 'The correlation you expect in the first group.' } },
    method: 'The normal test of the difference between the two Fisher’s z values.',
    intervalMethod: 'The interval for the difference between the two Fisher’s z values (Cohen’s q).',
  },
  {
    id: 'one_proportion', family: 'Proportions', name: 'One proportion', apa: 'an exact binomial test of one proportion', size: 'one', tailed: true, own: ['baseline'],
    effect: { label: 'Expected proportion', help: 'The proportion you expect in the population. Choose the smallest difference from the comparison that would matter.' },
    effectName: 'Expected proportion',
    symbol: 'proportion',
    bounded: true,
    placed: true,
    truth: (e, typed) => `a true proportion of ${e} rather than ${typed('baseline')}`,
    interval: 'the proportion',
    words: { baseline: { label: 'Comparison proportion', help: 'The value to test against, such as .50 for an even split.' } },
    method: 'The exact binomial test, with half of alpha in each tail when two-sided.',
    intervalMethod: 'The Wilson score interval.',
  },
  {
    ...PROPORTIONS, id: 'two_proportions', family: 'Proportions', name: 'Two proportions (large samples)', apa: 'a comparison of two independent proportions',
    method: 'The normal approximation, with Cohen’s h. For small groups, or proportions near 0 or 1, choose Fisher’s exact test.',
  },
  {
    ...PROPORTIONS, id: 'fisher', family: 'Proportions', name: 'Two proportions (Fisher’s exact test)', apa: 'Fisher’s exact test',
    method: 'Every possible pair of counts, each tested with Fisher’s exact test.',
  },
  {
    id: 'mcnemar', family: 'Proportions', name: 'Paired proportions (McNemar’s test)', apa: 'McNemar’s exact test', size: 'one', pairs: true, tailed: true, own: ['discordant'],
    effect: { label: 'Of the pairs that change, the proportion changing one way', help: 'If 15% change from no to yes and 5% from yes to no, this is .15 ÷ .20 = .75. A value of .50 means no overall change.' },
    effectName: 'Proportion changing one way',
    symbol: 'proportion changing one way',
    bounded: true,
    placed: true,
    truth: (e, typed) => `a true change in which ${typed('discordant')} of pairs change, and ${e} of those change the same way`,
    interval: 'the difference between the paired proportions',
    words: { discordant: { label: 'Proportion of pairs that change', help: 'The proportion of pairs whose two answers differ, in either direction. If 15% change one way and 5% the other, this is .20.' } },
    method: 'The exact test, averaged over how many pairs might change.',
    intervalMethod: 'The large-sample interval for a difference between paired proportions.',
  },
  {
    ...W, id: 'chisq_fit', family: 'Proportions', name: 'Chi-square goodness of fit', apa: 'a chi-square goodness-of-fit test', rough: ['.10', '.30', '.50'], size: 'one', tailed: false, own: ['groups'],
    words: { groups: { label: 'Number of categories', help: 'How many categories the counts fall into.' } },
    method: 'Noncentral chi-square.',
    intervalMethod: 'The interval from the noncentral chi-square.',
  },
  {
    ...W, id: 'chisq_independence', family: 'Proportions', name: 'Chi-square test of independence', apa: 'a chi-square test of independence', rough: ['.10', '.30', '.50'], size: 'one', tailed: false, own: ['rows', 'columns'],
    method: 'Noncentral chi-square.',
    intervalMethod: 'The interval from the noncentral chi-square.',
  },
  {
    ...F, id: 'anova_oneway', family: 'ANOVA', name: 'One-way ANOVA', apa: 'a one-way ANOVA', rough: ['.10', '.25', '.40'], size: 'cells', tailed: false, own: ['groups'],
    words: { groups: { label: 'Number of groups', help: 'How many groups are compared.' }, n: { label: 'Participants in each group', help: 'The groups are taken to be the same size.' } },
    method: 'Noncentral F, with groups of the same size.',
    intervalMethod: 'The interval from the noncentral F.',
  },
  {
    ...F, id: 'anova_factorial', family: 'ANOVA', name: 'Factorial ANOVA', apa: 'a factorial ANOVA', rough: ['.10', '.25', '.40'], size: 'cells', tailed: false, own: ['levels_a', 'levels_b', 'levels_c', 'term'],
    words: { n: { label: 'Participants in each cell', help: 'A cell is one combination of factor levels. The cells are taken to be the same size.' } },
    method: 'Noncentral F for the chosen effect, with cells of the same size.',
    intervalMethod: 'The interval from the noncentral F for the chosen effect.',
  },
  {
    id: 'regression_r2', family: 'Regression', name: 'Multiple regression: whole model', apa: 'a test of *R*² in multiple regression', rough: ['.02', '.13', '.26'], size: 'one', tailed: false, own: ['predictors'],
    effect: { label: 'R²', help: 'The share of the outcome’s variance you expect all the predictors to explain together.' },
    effectName: 'R²',
    symbol: 'R²',
    bounded: true,
    truth: (e) => `a true R² of ${e}`,
    interval: 'R²',
    method: 'Noncentral F, treating the predictors as fixed.',
    intervalMethod: 'The interval from the noncentral F.',
  },
  {
    id: 'regression_increase', family: 'Regression', name: 'Multiple regression: increase in R²', apa: 'a test of an increase in *R*² in multiple regression', size: 'one', tailed: false, own: ['predictors', 'tested', 'baseline'],
    effect: { label: 'Increase in R²', help: 'The share of the outcome’s variance you expect the tested predictors to add to the others.' },
    effectName: 'Increase in R²',
    symbol: 'increase in R²',
    bounded: true,
    truth: (e) => `a true increase in R² of ${e}`,
    interval: 'partial R²',
    words: { predictors: { label: 'Predictors in the full model', help: 'All the predictors, including the ones being tested.' } },
    method: 'Noncentral F, treating the predictors as fixed.',
    intervalMethod: 'The interval from the noncentral F for partial R²: the share of the variance left by the other predictors that the tested ones explain.',
  },
  {
    id: 'regression_coefficient', family: 'Regression', name: 'Multiple regression: one predictor', apa: 'a test of one predictor in multiple regression', size: 'one', tailed: true, own: ['predictors', 'baseline'],
    effect: { label: 'Increase in R² from this predictor', help: 'The share of the outcome’s variance you expect this predictor to add to the others.' },
    effectName: 'Increase in R²',
    symbol: 'increase in R²',
    bounded: true,
    truth: (e) => `a true increase in R² of ${e}`,
    interval: 'the partial correlation',
    words: { predictors: { label: 'Predictors in the full model', help: 'All the predictors, including the one being tested.' } },
    method: 'Exact noncentral t, treating the predictors as fixed.',
    intervalMethod: 'The interval from the noncentral t for the partial correlation.',
  },
];

export const FAMILIES = [...new Set(TESTS.map((t) => t.family))];

const WORDS: Record<Exclude<Field, 'effect' | 'width' | 'n'>, Words> = {
  baseline: { label: 'R² of the other predictors', help: 'The share of the outcome’s variance the other predictors explain. Use 0 if there are none.' },
  n1: { label: 'Group 1 size', help: 'The number of participants in the first group.' },
  n2: { label: 'Group 2 size', help: 'The number of participants in the second group.' },
  ratio: { label: 'Group 2 size ÷ group 1 size', help: 'Use 1 for equal groups, or 2 if group 2 will be twice as large.' },
  alpha: { label: 'Alpha', help: 'The chance of a false alarm you accept when there is no real effect. Usually .05.' },
  power: { label: 'Power', help: 'The chance of detecting the effect if it is real. Often .80 or .90.' },
  beta_alpha: { label: 'Beta ÷ alpha', help: 'Use 1 if missing a real effect is as serious as a false alarm, or 4 if a false alarm is four times as serious.' },
  confidence: { label: 'Confidence level', help: 'Usually .95.' },
  sd_ratio: { label: 'Group 2 SD ÷ group 1 SD', help: 'How much more the second group’s scores vary than the first’s. Use 2 if its standard deviation is twice as large.' },
  discordant: { label: 'Proportion of pairs that change', help: '' },
  groups: { label: 'Number of groups', help: '' },
  rows: { label: 'Rows in the table', help: 'The number of categories of the first variable.' },
  columns: { label: 'Columns in the table', help: 'The number of categories of the second variable.' },
  levels_a: { label: 'Levels of factor A', help: 'The number of conditions of the first factor.' },
  levels_b: { label: 'Levels of factor B', help: 'The number of conditions of the second factor.' },
  levels_c: { label: 'Levels of factor C', help: 'Use 1 if there is no third factor.' },
  term: { label: 'Effect to plan for', help: 'Each effect needs its own plan. The largest sample among them is enough for all.' },
  predictors: { label: 'Number of predictors', help: 'All the predictors in the model.' },
  adjustment: { label: 'Tests that share alpha', help: 'If the study tests several hypotheses, dividing alpha among them keeps the chance of any false alarm at the alpha above.' },
  comparisons: { label: 'Number of tests', help: 'How many hypotheses the study tests. To use Holm’s method, plan with Bonferroni: its strictest step is the same.' },
  dropout: { label: 'Expected dropout', help: 'The proportion who may leave or have unusable data, such as .15. The number to recruit is raised so that enough remain.' },
  tested: { label: 'Predictors being tested', help: 'How many of them the increase in R² comes from.' },
};

export function words(test: TestInfo, field: Field): Words {
  if (field === 'effect') return test.effect;
  if (field === 'width') {
    const unit = test.widthUnit ? `, in ${test.widthUnit}` : '';
    return { label: 'Interval width', help: `The full width of the confidence interval for ${test.interval}${unit}. Narrower is more precise.` };
  }
  if (test.words?.[field]) return test.words[field];
  if (field === 'n') return test.pairs ? { label: 'Number of pairs', help: 'A pair is two people matched together, or one person measured twice.' } : { label: 'Sample size', help: 'The total number of participants.' };
  return WORDS[field];
}

/** The extra boxes a question can use, kept folded away until they are wanted. */
export function extrasFor(mode: Mode, sharing: boolean): Field[] {
  const alpha: Field[] = mode === 'criterion' || mode === 'precision' ? [] : sharing ? ['adjustment', 'comparisons'] : ['adjustment'];
  return [...alpha, ...(mode === 'a_priori' || mode === 'precision' ? (['dropout'] as Field[]) : [])];
}

/** The boxes a test needs to answer a question, in the order they are shown. */
export function fieldsFor(test: TestInfo, mode: Mode): Field[] {
  const size: Field[] = test.size === 'two' ? ['n1', 'n2'] : ['n'];
  const ratio: Field[] = test.size === 'two' ? ['ratio'] : [];
  switch (mode) {
    case 'a_priori':
      return [...test.own, 'effect', 'power', 'alpha', ...ratio];
    case 'achieved':
      return [...test.own, 'effect', ...size, 'alpha'];
    case 'sensitivity':
      return [...test.own, ...size, 'power', 'alpha'];
    case 'criterion':
      return [...test.own, 'effect', ...size, 'beta_alpha'];
    case 'precision':
      return [...test.own, ...(test.widthAlone ? [] : (['effect'] as Field[])), 'width', 'confidence', ...ratio];
  }
}

export const TERMS = [
  { id: 'a', name: 'Main effect of A' },
  { id: 'b', name: 'Main effect of B' },
  { id: 'c', name: 'Main effect of C' },
  { id: 'ab', name: 'A × B interaction' },
  { id: 'ac', name: 'A × C interaction' },
  { id: 'bc', name: 'B × C interaction' },
  { id: 'abc', name: 'A × B × C interaction' },
];

export const ADJUSTMENTS = [
  { id: 'none', name: 'One test (no adjustment)' },
  { id: 'bonferroni', name: 'Several tests: Bonferroni' },
  { id: 'sidak', name: 'Several tests: Šidák' },
];
