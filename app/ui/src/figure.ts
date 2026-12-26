// The plot as a file. The picture on screen is copied with its colors written into it, so it looks the same anywhere;
// the PDF is drawn from that copy, line by line, so that it stays sharp at any size.

const FONT = 'Arial, Helvetica, sans-serif'; // what every computer has, and what APA figures use
const LOOK: Record<string, Record<string, string>> = {
  grid: { stroke: '#e3e2f0', 'stroke-width': '1' },
  guide: { fill: 'none', stroke: '#565c80', 'stroke-width': '1', 'stroke-dasharray': '3 4' },
  line: { fill: 'none', stroke: '#6555c4', 'stroke-width': '3', 'stroke-linejoin': 'round' },
  mark: { fill: '#6555c4', stroke: '#ffffff', 'stroke-width': '2.5' },
  title: { fill: '#151a3d' },
  answer: { fill: '#151a3d', 'font-weight': '700', 'font-size': '13' },
};

/** A copy of the plot that needs no style sheet. */
export function standalone(svg: SVGSVGElement): SVGSVGElement {
  const copy = svg.cloneNode(true) as SVGSVGElement;
  const [, , w, h] = copy.getAttribute('viewBox')!.split(' ');
  copy.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
  copy.setAttribute('width', w!);
  copy.setAttribute('height', h!);
  copy.setAttribute('font-family', FONT);
  for (const e of copy.querySelectorAll('*')) {
    if (e.tagName === 'text') for (const [k, v] of Object.entries({ 'font-size': '12', fill: '#565c80' })) e.setAttribute(k, v);
    for (const [k, v] of Object.entries(LOOK[e.getAttribute('class') ?? ''] ?? {})) e.setAttribute(k, v);
    e.removeAttribute('class');
  }
  const paper = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
  for (const [k, v] of Object.entries({ width: w!, height: h!, fill: '#ffffff' })) paper.setAttribute(k, v);
  copy.prepend(paper);
  return copy;
}

const utf8 = (s: string) => new TextEncoder().encode(s);

export const svgFile = (svg: SVGSVGElement) => utf8(`<?xml version="1.0" encoding="UTF-8"?>\n${new XMLSerializer().serializeToString(standalone(svg))}\n`);

/** Three pixels to a unit: about 300 to the inch at the width of a journal page. */
export async function pngFile(svg: SVGSVGElement, scale = 3): Promise<Uint8Array> {
  const copy = standalone(svg);
  const image = new Image();
  image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(new XMLSerializer().serializeToString(copy))}`;
  await image.decode();
  const canvas = document.createElement('canvas');
  canvas.width = Number(copy.getAttribute('width')) * scale;
  canvas.height = Number(copy.getAttribute('height')) * scale;
  canvas.getContext('2d')!.drawImage(image, 0, 0, canvas.width, canvas.height);
  const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, 'image/png'));
  if (!blob) throw new Error('The picture could not be drawn.');
  return new Uint8Array(await blob.arrayBuffer());
}

/** Text for a PDF's built-in fonts, which know the Windows character set: anything else is written out. */
export function pdfText(text: string): string {
  const swap: Record<string, string> = { '−': '\u0096', '–': '\u0096', '’': '\u0092', '×': '\u00d7' };
  return [...text].map((c) => swap[c] ?? c).map((c) => (c.charCodeAt(0) > 255 ? '?' : c)).join('').replace(/[\\()]/g, '\\$&');
}

export function pdfFile(svg: SVGSVGElement): Uint8Array {
  const copy = standalone(svg);
  const [w, h] = [Number(copy.getAttribute('width')), Number(copy.getAttribute('height'))];
  const pen = document.createElement('canvas').getContext('2d')!;
  const get = (e: Element, k: string) => Number(e.getAttribute(k) ?? 0);
  const f = (v: number) => String(Number(v.toFixed(2)));
  const color = (hex: string, op: string) => `${[1, 3, 5].map((i) => f(parseInt(hex.slice(i, i + 2), 16) / 255)).join(' ')} ${op}`;
  const out: string[] = [];
  for (const e of copy.children) for (const part of e.tagName === 'g' ? e.children : [e]) {
    const [fill, stroke] = [part.getAttribute('fill'), part.getAttribute('stroke')];
    const has = (c: string | null) => c !== null && c.startsWith('#');
    out.push('q');
    if (has(fill)) out.push(color(fill!, 'rg'));
    if (has(stroke)) out.push(color(stroke!, 'RG'), `${get(part, 'stroke-width')} w`);
    const dash = part.getAttribute('stroke-dasharray');
    if (dash) out.push(`[${dash}] 0 d`);
    if (part.tagName === 'rect') out.push(`0 0 ${w} ${h} re f`);
    if (part.tagName === 'line') out.push(`${f(get(part, 'x1'))} ${f(h - get(part, 'y1'))} m ${f(get(part, 'x2'))} ${f(h - get(part, 'y2'))} l S`);
    if (part.tagName === 'path') {
      let [x, y] = [0, 0];
      for (const [, op, rest] of part.getAttribute('d')!.matchAll(/([MLHV])([^MLHV]*)/g)) {
        const v = rest!.trim().split(/[ ,]+/).map(Number);
        if (op === 'H') x = v[0]!;
        else if (op === 'V') y = v[0]!;
        else [x, y] = [v[0]!, v[1]!];
        out.push(`${f(x)} ${f(h - y)} ${op === 'M' ? 'm' : 'l'}`);
      }
      out.push('1 j S');
    }
    if (part.tagName === 'circle') {
      const [x, y, r] = [get(part, 'cx'), h - get(part, 'cy'), get(part, 'r')];
      const k = 0.5523 * r; // four curves that make a circle
      out.push(`${f(x + r)} ${f(y)} m`);
      for (const p of [[x + r, y + k, x + k, y + r, x, y + r], [x - k, y + r, x - r, y + k, x - r, y], [x - r, y - k, x - k, y - r, x, y - r], [x + k, y - r, x + r, y - k, x + r, y]]) out.push(`${p.map(f).join(' ')} c`);
      out.push('B');
    }
    if (part.tagName === 'text') {
      const bold = part.getAttribute('font-weight') === '700';
      const size = get(part, 'font-size');
      pen.font = `${bold ? 'bold ' : ''}${size}px ${FONT}`;
      const text = part.textContent ?? '';
      const back = { start: 0, middle: 0.5, end: 1 }[part.getAttribute('text-anchor') ?? 'start']! * pen.measureText(text).width;
      const turned = /translate\(([\d.]+) ([\d.]+)\) rotate\(-90\)/.exec(part.getAttribute('transform') ?? '');
      const place = turned ? `0 1 -1 0 ${f(Number(turned[1]))} ${f(h - Number(turned[2]) - back)}` : `1 0 0 1 ${f(get(part, 'x') - back)} ${f(h - get(part, 'y'))}`;
      out.push(`BT /F${bold ? 2 : 1} ${size} Tf ${place} Tm (${pdfText(text)}) Tj ET`);
    }
    out.push('Q');
  }
  return pdf(out.join('\n'), w, h);
}

/** A one-page PDF around a page's drawing commands. */
export function pdf(page: string, w: number, h: number): Uint8Array {
  const font = (name: string) => `<< /Type /Font /Subtype /Type1 /BaseFont /${name} /Encoding /WinAnsiEncoding >>`;
  const objects = [
    '<< /Type /Catalog /Pages 2 0 R >>',
    '<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
    `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${w} ${h}] /Contents 4 0 R /Resources << /Font << /F1 5 0 R /F2 6 0 R >> >> >>`,
    `<< /Length ${page.length} >>\nstream\n${page}\nendstream`,
    font('Helvetica'),
    font('Helvetica-Bold'),
  ];
  let text = '%PDF-1.4\n';
  const at = objects.map((o, i) => {
    const start = text.length;
    text += `${i + 1} 0 obj\n${o}\nendobj\n`;
    return start;
  });
  const table = text.length;
  text += `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${at.map((n) => `${String(n).padStart(10, '0')} 00000 n \n`).join('')}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${table}\n%%EOF\n`;
  return Uint8Array.from(text, (c) => c.charCodeAt(0)); // one byte for each character
}
