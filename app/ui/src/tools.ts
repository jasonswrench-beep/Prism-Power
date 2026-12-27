// The effect size tools: what each one asks for. The core does the arithmetic and the checking.

export interface Tool {
  id: string;
  name: string;
  group: 'From a study’s results' | 'From another measure' | 'Make a published effect more cautious';
  tests: string[];
  inputs: Input[];
  help?: string;
  /** What the methods paragraph says about a cautious value. */
  cautious?: (typed: (id: string) => string) => string;
}
export interface Input {
  id: string;
  label: string;
  start?: string;
  list?: true;
  /** On a line of its own, so that what belongs together stays together. */
  wide?: true;
}

const RESULTS = 'From a study’s results';
const MEASURE = 'From another measure';
const CAUTIOUS = 'Make a published effect more cautious';
const box = (id: string, label: string, start?: string): Input => ({ id, label, ...(start ? { start } : {}) });
const alone = (id: string, label: string): Input => ({ id, label, wide: true });
const N = [box('n1', 'Group 1 size'), box('n2', 'Group 2 size')];
const TWO_MEANS = [box('m1', 'Mean 1'), box('sd1', 'SD 1'), box('m2', 'Mean 2'), box('sd2', 'SD 2')];
const F_VALUE = [alone('f_value', 'F'), box('df1', 'df of the effect'), box('df2', 'df of the error')];
const LEVEL = box('confidence', 'Confidence level', '.60');
const lower = 'Uses the end of the study’s confidence interval nearest to no effect. With a 60% interval, a common choice, the true effect is larger than this limit about four times in five (Perugini et al., 2014).';
const lowerSays = (typed: (id: string) => string) => `using the cautious limit of its ${Number((Number(typed('confidence')) * 100).toFixed(2))}% confidence interval`;

const D = ['t_independent', 't_welch'];
const R = ['pearson', 'point_biserial'];
const F = ['anova_oneway', 'anova_factorial'];
const W = ['chisq_fit', 'chisq_independence'];
const MORE = ['regression_increase', 'regression_coefficient'];
const TWO = ['two_proportions', 'fisher'];

export const TOOLS: Tool[] = [
  { id: 'd_from_means', name: 'Means, SDs and group sizes', group: RESULTS, tests: ['t_independent'], inputs: [box('m1', 'Mean 1'), box('sd1', 'SD 1'), alone('n1', 'Group 1 size'), box('m2', 'Mean 2'), box('sd2', 'SD 2'), alone('n2', 'Group 2 size')] },
  { id: 'welch_from_means', name: 'Means and SDs', group: RESULTS, tests: ['t_welch'], inputs: TWO_MEANS },
  { id: 'd_from_t', name: 't and group sizes', group: RESULTS, tests: ['t_independent'], inputs: [alone('t', 't'), ...N] },
  { id: 'dz_from_means', name: 'Means, SDs and their correlation', group: RESULTS, tests: ['t_paired'], inputs: [...TWO_MEANS, box('r', 'Correlation between the two')] },
  { id: 'dz_from_differences', name: 'Mean and SD of the differences', group: RESULTS, tests: ['t_paired'], inputs: [box('mean', 'Mean difference'), box('sd', 'SD of the differences')] },
  { id: 'd_from_mean', name: 'Mean and SD', group: RESULTS, tests: ['t_one_sample'], inputs: [box('mean', 'Mean'), box('sd', 'SD'), box('compared', 'Value it is compared with')] },
  { id: 'dz_from_t', name: 't and sample size', group: RESULTS, tests: ['t_paired', 't_one_sample'], inputs: [box('t', 't'), box('n', 'Sample size')] },
  { id: 'd_from_g', name: 'Hedges’ g', group: MEASURE, tests: D, inputs: [alone('g', 'g'), ...N] },
  { id: 'd_from_r', name: 'Correlation (r), equal groups', group: MEASURE, tests: D, inputs: [box('r', 'r')] },
  { id: 'd_from_eta2', name: 'η², two equal groups', group: MEASURE, tests: D, inputs: [box('eta2', 'η²')] },
  { id: 'd_from_or', name: 'Odds ratio', group: MEASURE, tests: D, inputs: [box('odds_ratio', 'Odds ratio')], help: 'Treats the yes-or-no outcome as a cut through a scale with a bell-like (logistic) shape.' },

  { id: 'r_from_t', name: 't and degrees of freedom', group: RESULTS, tests: R, inputs: [box('t', 't'), box('df', 'Degrees of freedom')] },
  { id: 'r_from_r2', name: 'R²', group: MEASURE, tests: R, inputs: [box('r2', 'R²')] },
  { id: 'r_from_d', name: 'Cohen’s d, equal groups', group: MEASURE, tests: R, inputs: [box('d', 'd')] },

  { id: 'p_from_or', name: 'Odds ratio', group: MEASURE, tests: TWO, inputs: [box('baseline', 'Group 1 proportion'), box('odds_ratio', 'Odds ratio')] },
  { id: 'p_from_rr', name: 'Risk ratio', group: MEASURE, tests: TWO, inputs: [box('baseline', 'Group 1 proportion'), box('risk_ratio', 'Risk ratio (group 2 ÷ group 1)')] },
  { id: 'p_from_h', name: 'Cohen’s h', group: MEASURE, tests: TWO, inputs: [box('baseline', 'Group 1 proportion'), box('h', 'h')] },
  { id: 'pairs_from_cells', name: 'Proportions changing each way', group: RESULTS, tests: ['mcnemar'], inputs: [box('one_way', 'Changing one way'), box('other_way', 'Changing the other way')] },
  { id: 'pairs_from_or', name: 'Odds ratio for pairs', group: MEASURE, tests: ['mcnemar'], inputs: [box('odds_ratio', 'Odds ratio')] },

  { id: 'w_from_proportions', name: 'Proportions, percentages or counts', group: RESULTS, tests: ['chisq_fit'], inputs: [{ id: 'expected', label: 'If there is no effect', list: true }, { id: 'planned', label: 'What you expect', list: true }], help: 'Enter one number for each category, separated by spaces, such as 25 25 50.' },
  { id: 'w_from_chisq', name: 'Chi-square and sample size', group: RESULTS, tests: W, inputs: [box('chisq', 'χ²'), box('n', 'Sample size')] },
  { id: 'w_from_v', name: 'Cramér’s V', group: MEASURE, tests: ['chisq_independence'], inputs: [box('v', 'V'), box('rows', 'Rows'), box('columns', 'Columns')] },

  { id: 'f_from_means', name: 'Group means and SD', group: RESULTS, tests: ['anova_oneway'], inputs: [{ id: 'means', label: 'Group means', list: true }, box('sd', 'SD within groups')], help: 'Enter the means separated by spaces, such as 10 12 15. The groups are taken to be the same size.' },
  { id: 'f_from_f', name: 'F and degrees of freedom', group: RESULTS, tests: F, inputs: F_VALUE },
  { id: 'f_from_eta2', name: 'Partial η² (or η² in a one-way design)', group: MEASURE, tests: F, inputs: [box('eta2', 'η²')] },
  { id: 'f_from_d', name: 'Cohen’s d, two equal groups', group: MEASURE, tests: F, inputs: [box('d', 'd')] },

  { id: 'r2_from_f', name: 'F and degrees of freedom', group: RESULTS, tests: ['regression_r2'], inputs: F_VALUE },
  { id: 'r2_from_r', name: 'Correlation (r or R)', group: MEASURE, tests: ['regression_r2'], inputs: [box('r', 'r')] },
  { id: 'r2_from_f2', name: 'Cohen’s f²', group: MEASURE, tests: ['regression_r2'], inputs: [box('f2', 'f²')] },
  { id: 'increase_from_r2s', name: 'R² with and without the predictor(s)', group: RESULTS, tests: MORE, inputs: [box('full', 'R² of the full model'), box('others', 'R² without them')] },
  { id: 'increase_from_t', name: 't of the coefficient', group: RESULTS, tests: ['regression_coefficient'], inputs: [box('t', 't'), box('df', 'Degrees of freedom'), box('full', 'R² of the full model')] },
  { id: 'increase_from_f', name: 'F of the increase', group: RESULTS, tests: ['regression_increase'], inputs: [...F_VALUE, box('full', 'R² of the full model')] },
  { id: 'increase_from_f2', name: 'Cohen’s f²', group: MEASURE, tests: MORE, inputs: [box('f2', 'f²'), box('full', 'R² of the full model')] },

  { id: 'lower_d', name: 'Cautious limit, from the study’s size', group: CAUTIOUS, tests: ['t_independent'], inputs: [alone('published', 'Published d'), ...N, LEVEL], help: lower, cautious: lowerSays },
  { id: 'lower_dz', name: 'Cautious limit, from the study’s size', group: CAUTIOUS, tests: ['t_paired', 't_one_sample'], inputs: [box('published', 'Published d'), box('n', 'Sample size'), LEVEL], help: lower, cautious: lowerSays },
  { id: 'lower_r', name: 'Cautious limit, from the study’s size', group: CAUTIOUS, tests: R, inputs: [box('published', 'Published r'), box('n', 'Sample size'), LEVEL], help: lower, cautious: lowerSays },
  { id: 'lower_p', name: 'Cautious limit, from the study’s size', group: CAUTIOUS, tests: ['one_proportion'], inputs: [box('baseline', 'Comparison proportion'), box('published', 'Published proportion'), box('n', 'Sample size'), LEVEL], help: lower, cautious: lowerSays },
  { id: 'lower_w', name: 'Cautious limit, from the study’s size', group: CAUTIOUS, tests: W, inputs: [box('published', 'Published w'), box('n', 'Sample size'), box('df', 'Degrees of freedom'), LEVEL], help: lower, cautious: lowerSays },
  { id: 'lower_f', name: 'Cautious limit, from the study’s size', group: CAUTIOUS, tests: F, inputs: [box('published', 'Published f'), box('n', 'Total participants'), box('df1', 'df of the effect'), box('df2', 'df of the error'), LEVEL], help: lower, cautious: lowerSays },
  { id: 'lower_r2', name: 'Cautious limit, from the study’s size', group: CAUTIOUS, tests: ['regression_r2'], inputs: [box('published', 'Published R²'), box('n', 'Sample size'), box('predictors', 'Predictors'), LEVEL], help: lower, cautious: lowerSays },
  {
    id: 'shrink', name: 'Shrink it by a chosen amount', group: CAUTIOUS, tests: ['*'], inputs: [box('published', 'Published effect'), box('shrink', 'Shrink by', '.25')],
    help: 'Published effects are often too large, because studies that found more were more likely to be published. .25 makes the effect a quarter smaller.',
    cautious: (typed) => `made ${Number((Number(typed('shrink')) * 100).toFixed(2))}% smaller because published effects are often too large`,
  },
];

export const toolsFor = (test: string) => TOOLS.filter((t) => t.tests.includes(test) || t.tests[0] === '*');

export const MEASURES: Record<string, string> = {
  g: 'g', r: 'r', r2: 'R²', d: 'd', z: 'Fisher’s z', eta2: 'η²', f: 'f', f2: 'f²', odds_ratio: 'odds ratio', risk_ratio: 'risk ratio', h: 'h', difference: 'difference', partial_r2: 'partial R²',
};
