/**
 * Test helper: evaluates the formulas the export writes (references, + − /,
 * SUM, IF, ROUND, ABS, `=`), so that a test can check that each formula
 * gives back its cached value — the core's figure — and that changing an
 * amount of the « Hypothèses » sheet moves the cells that read it.
 */
import * as XLSX from 'xlsx';

type Value = number | string;
type Override = Map<string, Value>;

const unquote = (s: string) => (s.startsWith("'") ? s.slice(1, -1).replace(/''/g, "'") : s);

class Parser {
  private i = 0;
  constructor(
    private readonly src: string,
    private readonly read: (sheet: string, ref: string) => Value,
    private readonly sheet: string,
  ) {}

  run(): Value {
    const v = this.compare();
    if (this.i < this.src.length) throw new Error(`unexpected '${this.src.slice(this.i)}' in ${this.src}`);
    return v;
  }

  private peek = () => this.src[this.i] ?? '';

  private compare(): Value {
    const a = this.additive();
    if (this.peek() === '=') {
      this.i++;
      return Number(a) === Number(this.additive()) ? 1 : 0;
    }
    return a;
  }

  private additive(): Value {
    let v = this.term();
    while (this.peek() === '+' || this.peek() === '-') {
      const op = this.src[this.i++];
      const r = Number(this.term());
      v = op === '+' ? Number(v) + r : Number(v) - r;
    }
    return v;
  }

  private term(): Value {
    let v = this.unary();
    while (this.peek() === '/' || this.peek() === '*') {
      const op = this.src[this.i++];
      const r = Number(this.unary());
      v = op === '/' ? Number(v) / r : Number(v) * r;
    }
    return v;
  }

  private unary(): Value {
    if (this.peek() === '-') {
      this.i++;
      return -Number(this.unary());
    }
    return this.atom();
  }

  /** A reference, a range (in SUM only) or a call. */
  private atom(): Value {
    const rest = this.src.slice(this.i);
    const str = /^"([^"]*)"/.exec(rest);
    if (str) {
      this.i += str[0].length;
      return str[1] ?? '';
    }
    const num = /^\d+(\.\d+)?/.exec(rest);
    if (num) {
      this.i += num[0].length;
      return Number(num[0]);
    }
    const call = /^([A-Z]+)\(/.exec(rest);
    if (call) {
      this.i += call[0].length;
      const args = this.args();
      return this.apply(call[1] ?? '', args);
    }
    if (this.peek() === '(') {
      this.i++;
      const v = this.compare();
      this.i++;
      return v;
    }
    const [vals] = this.refs();
    return vals[0] ?? 0;
  }

  /** Values of a reference or a range, with their sheet. */
  private refs(): [Value[]] {
    const m = /^(?:('(?:[^']|'')+'|[A-Za-z0-9_]+)!)?\$?([A-Z]+)\$?(\d+)(?::\$?([A-Z]+)\$?(\d+))?/.exec(
      this.src.slice(this.i),
    );
    if (!m) throw new Error(`cannot read '${this.src.slice(this.i)}'`);
    this.i += m[0].length;
    const sheet = m[1] ? unquote(m[1]) : this.sheet;
    const from = XLSX.utils.decode_cell(`${m[2]}${m[3]}`);
    const to = m[4] ? XLSX.utils.decode_cell(`${m[4]}${m[5]}`) : from;
    const out: Value[] = [];
    for (let r = from.r; r <= to.r; r++)
      for (let c = from.c; c <= to.c; c++) out.push(this.read(sheet, XLSX.utils.encode_cell({ r, c })));
    return [out];
  }

  private args(): Value[][] {
    const out: Value[][] = [];
    while (this.peek() !== ')') {
      const rest = this.src.slice(this.i);
      if (/^(?:'(?:[^']|'')+'!|[A-Za-z0-9_]+!)?\$?[A-Z]+\$?\d+:/.test(rest)) out.push(this.refs()[0]);
      else out.push([this.compare()]);
      if (this.peek() === ',') this.i++;
    }
    this.i++;
    return out;
  }

  private apply(name: string, args: Value[][]): Value {
    const flat = args.flat();
    const n = (k: number) => Number(args[k]?.[0] ?? 0);
    switch (name) {
      case 'SUM':
        return flat.reduce<number>((s, v) => s + (typeof v === 'number' ? v : 0), 0);
      case 'ABS':
        return Math.abs(n(0));
      case 'ROUND': {
        const f = 10 ** n(1);
        return (Math.sign(n(0)) * Math.round(Math.abs(n(0)) * f)) / f;
      }
      case 'IF':
        return n(0) ? (args[1]?.[0] ?? 0) : (args[2]?.[0] ?? 0);
      default:
        throw new Error(`unknown function ${name}`);
    }
  }
}

/** Value of every formula cell of the workbook, recomputed (with `changes` applied). */
export function recompute(wb: XLSX.WorkBook, changes: Override = new Map()): Map<string, Value> {
  const memo = new Map<string, Value>();
  const read = (sheet: string, ref: string): Value => {
    const id = `${sheet}!${ref}`;
    const changed = changes.get(id);
    if (changed !== undefined) return changed;
    const known = memo.get(id);
    if (known !== undefined) return known;
    const cell = wb.Sheets[sheet]?.[ref] as XLSX.CellObject | undefined;
    if (!cell) return 0;
    const v = cell.f
      ? new Parser(cell.f, read, sheet).run()
      : typeof cell.v === 'number' || typeof cell.v === 'string'
        ? cell.v
        : 0;
    memo.set(id, v);
    return v;
  };
  const out = new Map<string, Value>();
  for (const sheet of wb.SheetNames)
    for (const [ref, cell] of Object.entries(wb.Sheets[sheet] ?? {}))
      if (!ref.startsWith('!') && (cell as XLSX.CellObject).f) out.set(`${sheet}!${ref}`, read(sheet, ref));
  return out;
}

/** Formula cells whose recomputed value differs from the cached one. */
export function mismatches(wb: XLSX.WorkBook): string[] {
  const out: string[] = [];
  for (const [id, v] of recompute(wb)) {
    const [sheet = '', ref = ''] = id.split(/!(?=[A-Z]+\d+$)/);
    const cell = wb.Sheets[sheet]?.[ref] as XLSX.CellObject | undefined;
    // A formula written without a result (an empty rate) reads as a stub.
    const cached = !cell || cell.t === 'z' ? '' : (cell.v ?? '');
    const same =
      typeof v === 'number' && typeof cached === 'number'
        ? Math.abs(v - cached) <= 1e-9 * Math.max(1, Math.abs(cached))
        : String(v) === String(cached);
    if (!same) out.push(`${id}: ${String(v)} ≠ ${String(cached)}`);
  }
  return out;
}
