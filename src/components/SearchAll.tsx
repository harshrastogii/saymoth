import { ArrowRight, Search, SearchX, X } from "lucide-react";
import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { api } from "../lib/api";
import { searchable } from "../lib/find";
import { clock, cx, fmtInt, relDate, SPEAKER_COLORS } from "../lib/format";
import { os } from "../lib/platform";
import { useApp } from "../lib/state";
import type { Found, FoundIn, Place } from "../lib/types";
import { Marked } from "./Results";
import { Button, Kbd, ProviderMark } from "./ui";

/** How many transcripts to list before asking whether to show more. */
const PAGE = 25;

const many = (n: number, one: string) => `${fmtInt(n)} ${one}${n === 1 ? "" : "s"}`;

/** What was found for this search. The last answer stays up while a new one is on its way. */
export function useFound(what: string) {
  const { toast } = useApp();
  const [found, setFound] = useState<{ what: string; found: Found } | null>(null);
  const searching = searchable(what);

  useEffect(() => {
    if (!searching) return setFound(null);
    let current = true;
    const wait = setTimeout(
      () =>
        api.search(what).then(
          (f) => current && setFound({ what, found: f }),
          (e) => current && toast(String(e), "bad"),
        ),
      found ? 90 : 0,
    );
    return () => {
      current = false;
      clearTimeout(wait);
    };
  }, [what, searching]); // eslint-disable-line react-hooks/exhaustive-deps

  return { found, searching };
}

export function SearchBar({ count }: { count: number | undefined }) {
  const { search, setSearch } = useApp();
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const onKey = (e: globalThis.KeyboardEvent) => {
      if (e.key.toLowerCase() !== "f" || !(os === "mac" ? e.metaKey : e.ctrlKey) || e.shiftKey || e.altKey) return;
      e.preventDefault();
      input.current?.select();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  if (count === 0 && !search) return null;
  return (
    <div className="card mb-3 flex h-12 items-center gap-3 px-4 transition-shadow duration-150 focus-within:shadow-[0_0_0_1px_rgb(0_0_0/0.25),0_0_0_4px_rgb(0_0_0/0.04)]">
      <Search className="size-4 shrink-0 text-ink-3" />
      <input
        ref={input}
        data-search
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Escape") setSearch("");
          else if (e.key === "ArrowDown") {
            e.preventDefault();
            document.querySelector<HTMLElement>("[data-place]")?.focus();
          }
        }}
        aria-label="Search all transcripts"
        placeholder="Search everything that was said"
        spellCheck={false}
        className="h-full min-w-0 flex-1 bg-transparent text-[14.5px] outline-none placeholder:text-ink-3"
      />
      {search ? (
        <button
          aria-label="Clear search"
          onClick={() => {
            setSearch("");
            input.current?.focus();
          }}
          className="press grid size-7 place-items-center rounded-[8px] text-ink-3 hover:bg-black/[0.05] hover:text-ink"
        >
          <X className="size-4" />
        </button>
      ) : (
        <Kbd>{os === "mac" ? "⌘F" : "Ctrl F"}</Kbd>
      )}
    </div>
  );
}

export function FoundList({ found, filter, filters, onOpen }: { found: { what: string; found: Found } | null; filter: string; filters: ReactNode; onOpen: (id: string, time: number) => void }) {
  const [shown, setShown] = useState(PAGE);
  useEffect(() => setShown(PAGE), [found?.what, filter]);
  if (!found) return <div className="card h-40 animate-pulse" />;

  const items = found.found.items.filter((i) => filter === "all" || i.item.provider === filter);
  const mentions = items.reduce((n, i) => n + i.mentions, 0);
  const said = items.filter((i) => i.total).length;
  const named = items.length - said;

  // Up and down move through the results without leaving the keyboard.
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    const search = document.querySelector<HTMLInputElement>("[data-search]");
    if (e.key === "Escape") return search?.select();
    if (!step) return;
    e.preventDefault();
    const all = [...e.currentTarget.querySelectorAll<HTMLElement>("[data-place]")];
    const at = all.indexOf(document.activeElement as HTMLElement) + step;
    if (at < 0) search?.focus();
    else all[at]?.focus();
  };

  return (
    <div className="flex flex-col gap-3" onKeyDown={onKeyDown}>
      <div className="flex min-h-8 flex-wrap items-center gap-x-3 gap-y-1 px-1">
        <div role="status" className="min-w-0 flex-1 text-[13px] text-ink-2">
          {items.length === 0 ? null : !said ? (
            `Only in the name of ${many(named, "file")}`
          ) : (
            <>
              {!found.found.exact && "Nobody says exactly that. All of these words come up together in "}
              {found.found.exact && (
                <>
                  <span className="font-medium text-ink">{many(mentions, "mention")}</span> in{" "}
                </>
              )}
              {many(said, "transcript")}
              {!found.found.exact && "."}
              {found.found.exact && named > 0 && `, and in the name of ${many(named, "other file")}`}
            </>
          )}
        </div>
        {filters}
      </div>

      {items.length === 0 ? (
        <div className="card grid place-items-center px-5 py-16 text-center">
          <span className="grid size-12 place-items-center rounded-[14px] bg-black/[0.04] text-ink-3">
            <SearchX className="size-5" strokeWidth={1.6} />
          </span>
          <div className="mt-4 max-w-full truncate text-[14px] font-medium">Nothing found for “{found.what.trim()}”</div>
          <div className="mt-1 text-[12.5px] text-ink-3">{filter === "all" ? "Try fewer words, or how the provider might have spelled it." : "Try choosing All instead of one provider."}</div>
        </div>
      ) : (
        items.slice(0, shown).map((i) => <InTranscript key={i.item.id} what={found.what} found={i} exact={found.found.exact} onOpen={onOpen} />)
      )}
      {items.length > shown && (
        <Button className="self-center" onClick={() => setShown(shown + PAGE)}>
          Show {fmtInt(Math.min(PAGE, items.length - shown))} more
        </Button>
      )}
    </div>
  );
}

function InTranscript({ what, found, exact, onOpen }: { what: string; found: FoundIn; exact: boolean; onOpen: (id: string, time: number) => void }) {
  const { providers, toast } = useApp();
  const [all, setAll] = useState<{ what: string; places: Place[] } | null>(null);
  const { item } = found;
  const p = providers.find((x) => x.id === item.provider);
  const places = all?.what === what ? all.places : found.places;
  const people = item.speakers > 0;

  async function showAll() {
    try {
      const f = await api.search(what, item.id);
      setAll({ what, places: f.items[0]?.places ?? [] });
    } catch (e) {
      toast(String(e), "bad");
    }
  }

  return (
    <div className="card overflow-hidden">
      <button onClick={() => onOpen(item.id, found.places[0]?.time ?? 0)} className="group flex w-full items-center gap-3 px-5 py-3.5 text-left hover:bg-hover">
        {p && <ProviderMark mono={p.monogram} color={p.color} size={26} />}
        <span className="min-w-0 flex-1">
          <span className="block truncate text-[14px] font-medium">{item.fileName}</span>
          <span className="mt-0.5 block truncate text-[12px] text-ink-3">
            {relDate(item.createdAt)} · {clock(item.duration)} · {item.providerName}
          </span>
        </span>
        <span className="shrink-0 text-[12px] text-ink-3">{!found.total ? "In the file name" : exact ? many(found.mentions, "mention") : many(found.total, "place")}</span>
        <ArrowRight className="size-4 shrink-0 text-ink-3 transition-transform duration-200 group-hover:translate-x-0.5 group-hover:text-ink" />
      </button>
      {places.length > 0 && (
        <div className="border-t border-line p-2">
          {places.map((x, i) => (
            <button
              key={i}
              data-place
              onClick={() => onOpen(item.id, x.time)}
              className={cx("grid w-full items-baseline gap-4 rounded-[10px] px-3 py-2 text-left hover:bg-hover focus-visible:bg-hover focus-visible:outline-offset-[-2px]", people ? "grid-cols-[56px_120px_minmax(0,1fr)]" : "grid-cols-[56px_minmax(0,1fr)]")}
            >
              <span className="num text-[12px] text-ink-3">{clock(x.time)}</span>
              {people && (
                <span className="flex min-w-0 items-center gap-1.5 text-[12.5px] font-medium">
                  {x.speaker != null && (
                    <>
                      <span className="size-2 shrink-0 rounded-full" style={{ background: SPEAKER_COLORS[(x.person ?? 0) % SPEAKER_COLORS.length] }} />
                      <span className="truncate">{x.speaker}</span>
                    </>
                  )}
                </span>
              )}
              <span className="text-[13.5px] leading-[1.6] text-ink-2 [overflow-wrap:anywhere]">
                <Marked parts={x.parts} />
              </span>
            </button>
          ))}
          {found.total > places.length && all?.what !== what && (
            <button onClick={showAll} className="press ml-1 mt-0.5 h-8 rounded-[9px] px-2 text-[12.5px] font-medium text-ink-2 hover:bg-black/[0.05] hover:text-ink">
              Show all {fmtInt(found.total)}
            </button>
          )}
          {all?.what === what && found.total > places.length && <div className="px-3 py-1.5 text-[12px] text-ink-3">These are the first {fmtInt(places.length)}. Open the transcript to see the rest.</div>}
        </div>
      )}
    </div>
  );
}
