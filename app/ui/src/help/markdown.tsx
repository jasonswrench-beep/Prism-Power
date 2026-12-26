// The little Markdown the help pages use: headings, paragraphs, lists, tables, **bold**, *italics*, `code` and links.
// A link to `page:<id>` opens another help page. Anything else is a web address.

import type { ReactNode } from 'react';

type Follow = (to: string) => void;

const MARKS = /\*\*(.+?)\*\*|\*(.+?)\*|`(.+?)`|\[(.+?)\]\((.+?)\)|(https:\/\/\S+)/g;

export function inline(text: string, follow: Follow): ReactNode[] {
  const out: ReactNode[] = [];
  let last = 0;
  for (const m of text.matchAll(MARKS)) {
    const [all, bold, italic, code, label, to, address] = m;
    out.push(text.slice(last, m.index));
    last = m.index + all.length;
    const link = to ?? address;
    if (bold) out.push(<b key={last}>{inline(bold, follow)}</b>);
    else if (italic) out.push(<i key={last}>{italic}</i>);
    else if (code) out.push(<code key={last}>{code}</code>);
    else out.push(<a key={last} href={link!.startsWith('page:') ? '#' : link} onClick={(e) => { e.preventDefault(); follow(link!); }}>{label ? inline(label, follow) : address}</a>);
  }
  out.push(text.slice(last));
  return out;
}

const cells = (row: string) => row.slice(1, -1).split('|').map((c) => c.trim());

/** A page without its title, which the viewer shows itself. */
export function blocks(page: string, follow: Follow): ReactNode[] {
  return page.trim().split(/\r?\n\s*\r?\n/).slice(1).map((block, i) => {
    const lines = block.split(/\r?\n/);
    const first = lines[0]!;
    if (first.startsWith('## ')) return <h3 key={i}>{inline(first.slice(3), follow)}</h3>;
    if (first.startsWith('|')) {
      return (
        <table key={i}>
          <thead><tr>{cells(first).map((c) => <th scope="col" key={c}>{inline(c, follow)}</th>)}</tr></thead>
          <tbody>{lines.slice(2).map((row) => <tr key={row}>{cells(row).map((c, j) => <td key={j}>{inline(c, follow)}</td>)}</tr>)}</tbody>
        </table>
      );
    }
    if (/^(- |\d+\. )/.test(first)) {
      const items = lines.map((l) => <li key={l}>{inline(l.replace(/^(- |\d+\. )/, ''), follow)}</li>);
      return first.startsWith('- ') ? <ul key={i}>{items}</ul> : <ol key={i}>{items}</ol>;
    }
    return <p key={i}>{inline(lines.join(' '), follow)}</p>;
  });
}
