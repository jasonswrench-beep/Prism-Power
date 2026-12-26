import type { Curve } from './core';
import { axisTitle, axisValue, tickLabel, ticks } from './format';

const W = 640;
const H = 320;
const M = { left: 64, right: 24, top: 20, bottom: 52 };

/** The answer's curve, with the answer marked. The plotted numbers follow as a table. */
export function Plot({ curve }: { curve: Curve }) {
  const { points, answer } = curve;
  const xs = points.map((p) => p[0]);
  const [x0, x1] = [Math.min(...xs), Math.max(...xs)];
  const y1 = curve.y === 'width' ? Math.max(...points.map((p) => p[1])) * 1.05 : 1;
  const px = (x: number) => M.left + ((x - x0) / (x1 - x0)) * (W - M.left - M.right);
  const py = (y: number) => H - M.bottom - (y / y1) * (H - M.top - M.bottom);
  const at = `${axisTitle[curve.x]}: ${axisValue(curve.x, answer[0])}. ${axisTitle[curve.y]}: ${axisValue(curve.y, answer[1])}.`;
  // The label goes on the side of the mark with room, and on the side of the line the curve bends away from.
  const right = px(answer[0]) < W * 0.62;
  const rising = points.at(-1)![1] > points[0]![1];
  const below = rising === right;
  return (
    <figure className="plot">
      <svg viewBox={`0 0 ${W} ${H}`} role="img" aria-label={`${axisTitle[curve.y]} by ${axisTitle[curve.x].toLowerCase()}. The answer is marked. ${at}`}>
        {ticks(0, y1).map((t) => (
          <g key={t}>
            <line className="grid" x1={M.left} x2={W - M.right} y1={py(t)} y2={py(t)} />
            <text x={M.left - 10} y={py(t) + 4} textAnchor="end">{tickLabel(curve.y, t)}</text>
          </g>
        ))}
        {ticks(x0, x1, 6).map((t) => (
          <text key={t} x={px(t)} y={H - M.bottom + 20} textAnchor="middle">{tickLabel(curve.x, t)}</text>
        ))}
        <text className="title" x={(M.left + W - M.right) / 2} y={H - 8} textAnchor="middle">{axisTitle[curve.x]}</text>
        <text className="title" transform={`translate(16 ${(M.top + H - M.bottom) / 2}) rotate(-90)`} textAnchor="middle">
          {curve.y === 'beta' ? 'Beta' : curve.y === 'width' ? 'Interval width (SDs)' : axisTitle[curve.y]}
        </text>
        <path className="guide" d={`M${px(answer[0])} ${H - M.bottom}V${py(answer[1])}H${M.left}`} />
        <path className="line" d={points.map((p, i) => `${i ? 'L' : 'M'}${px(p[0]).toFixed(2)} ${py(p[1]).toFixed(2)}`).join('')} />
        <circle className="mark" cx={px(answer[0])} cy={py(answer[1])} r={6} />
        <text className="answer" x={px(answer[0]) + (right ? 14 : -14)} y={py(answer[1]) + (below ? 26 : -14)} textAnchor={right ? 'start' : 'end'}>
          {axisValue(curve.x, answer[0])}, {axisValue(curve.y, answer[1])}
        </text>
      </svg>
      <details>
        <summary>Show the plotted numbers</summary>
        <div className="numbers" tabIndex={0} role="region" aria-label="Plotted numbers">
          <table>
            <thead>
              <tr>
                <th scope="col">{axisTitle[curve.x]}</th>
                <th scope="col">{axisTitle[curve.y]}</th>
              </tr>
            </thead>
            <tbody>
              {points.map((p, i) => (
                <tr key={i}>
                  <td>{curve.x === 'alpha' ? p[0].toFixed(4).replace(/^0/, '') : axisValue(curve.x, p[0])}</td>
                  <td>{axisValue(curve.y, p[1])}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </details>
    </figure>
  );
}
