/**
 * Minimal Markdown → HTML converter for the user guide PDF (release only).
 * Covers exactly what docs/GUIDE_UTILISATEUR.md uses: headings, paragraphs,
 * lists (with continuation lines), tables, block quotes, images, rules,
 * bold, inline code and links. Every text is HTML-escaped first.
 */

const escape = (s: string) =>
  s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** GitHub-style heading anchor, so that the table of contents links work. */
export function slug(text: string): string {
  return text
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s-]/gu, '')
    .trim()
    .replace(/\s/g, '-');
}

function inline(text: string, image: (src: string) => string): string {
  return escape(text)
    .replace(/!\[([^\]]*)\]\(([^)]+)\)/g, (_, alt: string, src: string) => {
      return `<figure><img src="${image(src)}" alt="${alt}"><figcaption>${alt}</figcaption></figure>`;
    })
    .replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2">$1</a>')
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/`([^`]+)`/g, '<code>$1</code>');
}

export function markdownToHtml(source: string, image: (src: string) => string): string {
  const lines = source.split('\n');
  const out: string[] = [];
  let i = 0;
  const fmt = (t: string) => inline(t, image);
  while (i < lines.length) {
    const line = lines[i];
    const heading = /^(#{1,4}) (.*)$/.exec(line);
    if (!line.trim()) {
      i += 1;
    } else if (heading) {
      const level = heading[1].length;
      out.push(`<h${level} id="${slug(heading[2])}">${fmt(heading[2])}</h${level}>`);
      i += 1;
    } else if (/^---+$/.test(line)) {
      out.push('<hr>');
      i += 1;
    } else if (line.startsWith('|')) {
      const rows: string[][] = [];
      while (i < lines.length && lines[i].startsWith('|')) {
        if (!/^\|[\s|:-]+\|$/.test(lines[i]))
          rows.push(
            lines[i]
              .slice(1, -1)
              .split('|')
              .map((c) => c.trim()),
          );
        i += 1;
      }
      const [head, ...body] = rows;
      out.push(
        `<table><thead><tr>${head.map((c) => `<th>${fmt(c)}</th>`).join('')}</tr></thead><tbody>${body
          .map((r) => `<tr>${r.map((c) => `<td>${fmt(c)}</td>`).join('')}</tr>`)
          .join('')}</tbody></table>`,
      );
    } else if (line.startsWith('>')) {
      const quote: string[] = [];
      while (i < lines.length && lines[i].startsWith('>')) quote.push(lines[i++].replace(/^> ?/, ''));
      out.push(`<blockquote><p>${fmt(quote.join(' '))}</p></blockquote>`);
    } else if (/^(\d+\.|-) /.test(line)) {
      const ordered = /^\d+\./.test(line);
      const items: { text: string; sub: string[] }[] = [];
      while (i < lines.length && (/^(\d+\.|-) /.test(lines[i]) || /^ {2,}\S/.test(lines[i]))) {
        const current = lines[i];
        if (/^(\d+\.|-) /.test(current)) items.push({ text: current.replace(/^(\d+\.|-) /, ''), sub: [] });
        else if (/^ {2,}- /.test(current)) items[items.length - 1].sub.push(current.trim().slice(2));
        else {
          const last = items[items.length - 1];
          if (last.sub.length) last.sub[last.sub.length - 1] += ` ${current.trim()}`;
          else last.text += ` ${current.trim()}`;
        }
        i += 1;
      }
      const tag = ordered ? 'ol' : 'ul';
      out.push(
        `<${tag}>${items
          .map(
            (it) =>
              `<li>${fmt(it.text)}${it.sub.length ? `<ul>${it.sub.map((s) => `<li>${fmt(s)}</li>`).join('')}</ul>` : ''}</li>`,
          )
          .join('')}</${tag}>`,
      );
    } else {
      const para: string[] = [];
      while (i < lines.length && lines[i].trim() && !/^(#|\||>|---|(\d+\.|-) )/.test(lines[i]))
        para.push(lines[i++]);
      const html = fmt(para.join(' '));
      out.push(html.startsWith('<figure>') ? html : `<p>${html}</p>`);
    }
  }
  return out.join('\n');
}
