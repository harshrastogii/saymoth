// Finding words the way people mean them: capitals, accents and punctuation
// don't matter, and a match starts at the start of a word. The search across
// every transcript (src-tauri/src/search.rs) follows the same rules.

const accent = /[\u0300-\u036f]/;
const silent = /['`\u2018\u2019\u02bc\u00ad\u200b-\u200f\ufeff\u0300-\u036f]/;
/** Spaces and punctuation. Other marks stay: in many languages they're part of the word. */
const gap = /[\0-/:-@[-`{-\u00a9\u00ab-\u00b4\u00b6-\u00b9\u00bb-\u00bf\u2000-\u206f\u3000-\u3004\u3008-\u3020\uff01-\uff0f\uff1a-\uff20\uff3b-\uff40\uff5b-\uff65\u060c\u061b\u061f\u06d4\u0964\u0965\s]/;
/** Written without spaces between words: Thai, Chinese, Japanese and their neighbours. */
const unspaced = /[\u0e00-\u0eff\u1000-\u109f\u1780-\u17ff\u3040-\u30ff\u3400-\u9fff\uf900-\ufaff\u{20000}-\u{3ffff}]/u;

/** Lower case, no accents, one space for any punctuation, and where each letter came from. */
function simplify(text: string): [string, number[]] {
  let out = "";
  const from: number[] = [];
  let at = 0;
  for (const c of text) {
    if (!silent.test(c)) {
      const now = gap.test(c) ? (out && !out.endsWith(" ") ? " " : "") : c < "\x80" ? c.toLowerCase() : [...c.normalize("NFD").toLowerCase()].filter((x) => !accent.test(x)).join("");
      for (let i = 0; i < now.length; i++) from.push(at);
      out += now;
    }
    at += c.length;
  }
  return [out, from];
}

const simple = (text: string) => simplify(text)[0].trimEnd();

/** Whether there's enough here to search every transcript for. */
export function searchable(what: string): boolean {
  const w = simple(what);
  return w.length > 1 || unspaced.test(w);
}

/** Every place in the text where `what` is said, as [start, end]. */
export function find(text: string, what: string): [number, number][] {
  const w = simple(what);
  if (!w) return [];
  const [said, from] = simplify(text);
  const out: [number, number][] = [];
  const anywhere = unspaced.test(String.fromCodePoint(w.codePointAt(0)!));
  for (let at = said.indexOf(w); at >= 0; ) {
    if (at > 0 && said[at - 1] !== " " && !anywhere) {
      at = said.indexOf(w, at + 1);
      continue;
    }
    let end = from[at + w.length - 1];
    end += String.fromCodePoint(text.codePointAt(end)!).length;
    while (end < text.length && accent.test(text[end])) end++;
    out.push([from[at], end]);
    at = said.indexOf(w, at + w.length);
  }
  return out;
}
