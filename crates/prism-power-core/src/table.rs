//! Many plans at once: a grid around one plan, and the batch table.

use serde::Serialize;

use crate::error::FieldError;
use crate::request::{Mode, Reader, Request};
use crate::solve::{analyze, no_effect, Answer};

/// A grid of answers around a plan. A cell is empty where that combination has no answer.
#[derive(Debug, Clone, Serialize)]
pub struct Table {
    pub rows_are: &'static str,
    pub columns_are: &'static str,
    pub cells_are: &'static str,
    pub rows: Vec<f64>,
    pub columns: Vec<f64>,
    pub cells: Vec<Vec<Option<f64>>>,
    /// Where the plan itself is.
    pub row: usize,
    pub column: usize,
}

/// The values asked for with the plan's own among them, and its position.
fn among(own: f64, usual: &[f64]) -> (Vec<f64>, usize) {
    let mut all: Vec<f64> = usual.iter().copied().filter(|v| (v - own).abs() > 1e-9).chain([own]).collect();
    all.sort_by(f64::total_cmp);
    let at = all.iter().position(|v| *v == own).unwrap_or(0);
    (all, at)
}

pub fn table(r: &Request) -> Result<Table, Vec<FieldError>> {
    let plan = analyze(r, false)?;
    let null = no_effect(r, &mut Reader(Vec::new()));
    // Rounded to what a person would type; the plan's own value stays as it is.
    let tidy = |v: f64| (v * 1e4).round() / 1e4;
    let steps = |own: f64, from: f64, parts: [f64; 5]| parts.map(|p| if p == 1.0 { own } else { tidy(from + (own - from) * p) }).to_vec();
    const SIZES: [f64; 5] = [0.5, 0.75, 1.0, 1.5, 2.0];
    const EFFECTS: [f64; 5] = [0.6, 0.8, 1.0, 1.2, 1.4];
    let effects = |own: f64| steps(own, null, EFFECTS);
    let powers = |own: f64| among(own, &[0.7, 0.8, 0.9, 0.95]);

    type Set = fn(&mut Request, f64);
    type Get = fn(&Answer) -> Option<f64>;
    let size: Set = |r, times| {
        for n in [&mut r.n, &mut r.n1, &mut r.n2] {
            *n = n.map(|n| (n * times).round());
        }
    };
    let effect: Set = |r, v| r.effect = Some(v);
    let power: Set = |r, v| r.power = Some(v);
    let (set_row, rows, set_column, (columns, column), read): (Set, Vec<f64>, Set, (Vec<f64>, usize), Get) = match r.mode {
        Mode::APriori => (effect, effects(r.effect.unwrap_or(0.0)), power, powers(r.power.unwrap_or(0.0)), |a| Some(a.total as f64)),
        Mode::Achieved => (size, SIZES.to_vec(), effect, (effects(r.effect.unwrap_or(0.0)), 2), |a| a.power),
        Mode::Sensitivity => (size, SIZES.to_vec(), power, powers(r.power.unwrap_or(0.0)), |a| a.effect),
        Mode::Criterion => (size, SIZES.to_vec(), effect, (effects(r.effect.unwrap_or(0.0)), 2), |a| a.alpha),
        Mode::Precision => {
            let width = r.width.unwrap_or(0.0);
            (|r, v| r.width = Some(v), steps(width, 0.0, EFFECTS), |r, v| r.confidence = Some(v), among(r.confidence.unwrap_or(0.0), &[0.9, 0.95, 0.99]), |a| Some(a.total as f64))
        }
    };
    // One thread for each row.
    let done: Vec<Vec<Option<Answer>>> = std::thread::scope(|scope| {
        let line = |row: f64| {
            let columns = &columns;
            scope.spawn(move || {
                let mut r = r.clone();
                set_row(&mut r, row);
                columns.iter().map(|c| { set_column(&mut r, *c); analyze(&r, false).ok() }).collect()
            })
        };
        let lines: Vec<_> = rows.iter().map(|v| line(*v)).collect();
        lines.into_iter().map(|t| t.join().unwrap_or_default()).collect()
    });
    let by_size = matches!(r.mode, Mode::Achieved | Mode::Sensitivity | Mode::Criterion);
    let own_total = plan.total as f64;
    let names = match r.mode {
        Mode::APriori => ("effect", "power", "total_n"),
        Mode::Achieved => ("total_n", "effect", "power"),
        Mode::Sensitivity => ("total_n", "power", "effect"),
        Mode::Criterion => ("total_n", "effect", "alpha"),
        Mode::Precision => ("width", "confidence", "total_n"),
    };
    // A sample size is shown as its total, which any answer in its row knows. A row without answers is left out.
    let mut out = Table { rows_are: names.0, columns_are: names.1, cells_are: names.2, rows: Vec::new(), columns, cells: Vec::new(), row: 0, column };
    for (i, (value, answers)) in rows.into_iter().zip(&done).enumerate() {
        let Some(total) = answers.iter().flatten().map(|a| a.total as f64).next() else { continue };
        if i == 2 {
            out.row = out.rows.len();
        }
        out.rows.push(if !by_size { value } else if i == 2 { own_total } else { total });
        out.cells.push(answers.iter().map(|a| a.as_ref().and_then(read)).collect());
    }
    Ok(out)
}

/// Answers a list of plans, each on its own: one plan's problem doesn't stop the others.
pub fn batch(plans: &[Request]) -> Vec<Result<Answer, Vec<FieldError>>> {
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let share = plans.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let parts: Vec<_> = plans.chunks(share).map(|c| scope.spawn(move || c.iter().map(|r| analyze(r, false)).collect::<Vec<_>>())).collect();
        parts.into_iter().flat_map(|p| p.join().unwrap_or_default()).collect()
    })
}
