import { Pause, Play, RotateCcw, SkipBack } from "lucide-react";
import { useEffect, useState, type ReactNode, type RefObject } from "react";
import { clock, speakerColor } from "../lib/format";
import type { Transcript } from "../lib/types";
import { Select } from "./ui";

export const SPEEDS = [0.75, 1, 1.25, 1.5, 1.75, 2];
/** How far the arrow keys and the back button move, in seconds. */
export const JUMP = 5;
const KEY = "playback.speed";

/** Playback speed, remembered for the next recording. */
export function useSpeed(audio: RefObject<HTMLAudioElement | null>, src: string | null) {
  const [speed, setSpeed] = useState(() => {
    const was = Number(localStorage.getItem(KEY));
    return SPEEDS.includes(was) ? was : 1;
  });
  useEffect(() => {
    localStorage.setItem(KEY, String(speed));
    // Loading a file goes back to the default speed, so set both.
    if (audio.current) audio.current.defaultPlaybackRate = audio.current.playbackRate = speed;
  }, [speed, src]); // eslint-disable-line react-hooks/exhaustive-deps
  const step = (by: 1 | -1) => setSpeed((s) => SPEEDS[SPEEDS.indexOf(s) + by] ?? s);
  return { speed, setSpeed, step };
}

export interface Controls {
  toggle: () => void;
  /** Move by this many seconds. */
  jump: (by: number) => void;
  /** Play again from the start of the line being heard. */
  replay: () => void;
  speed: number;
  setSpeed: (s: number) => void;
}

export function Player({ t, time, playing, hasAudio, seek, controls: c }: { t: Transcript; time: number; playing: boolean; hasAudio: boolean; seek: (s: number) => void; controls: Controls }) {
  const at = `${(time / Math.max(1, t.duration)) * 100}%`;
  return (
    <div className="flex items-center gap-3 border-b border-line px-4 py-2.5">
      <div className="flex shrink-0 items-center gap-1">
        <Small label="Play this line again (R)" disabled={!hasAudio} onClick={c.replay}>
          <SkipBack className="size-3.5" />
        </Small>
        <Small label={`Back ${JUMP} seconds (←)`} disabled={!hasAudio} onClick={() => c.jump(-JUMP)}>
          <RotateCcw className="size-[19px]" strokeWidth={1.6} />
          <span className="num absolute pt-px text-[8px] font-semibold">{JUMP}</span>
        </Small>
        <button
          aria-label={playing ? "Pause" : "Play"}
          title={playing ? "Pause (Space)" : "Play (Space)"}
          disabled={!hasAudio}
          onMouseDown={(e) => e.preventDefault()}
          onClick={c.toggle}
          className="press ml-1 grid size-8 place-items-center rounded-full bg-ink text-white disabled:opacity-30"
        >
          {playing ? <Pause className="size-3.5" fill="currentColor" /> : <Play className="ml-0.5 size-3.5" fill="currentColor" />}
        </button>
      </div>
      <span className="num w-[92px] shrink-0 text-[12px] text-ink-2">
        {clock(time)} <span className="text-ink-4">/ {clock(t.duration)}</span>
      </span>
      <div
        className="relative h-6 flex-1 cursor-pointer"
        onClick={(e) => {
          const r = e.currentTarget.getBoundingClientRect();
          seek(((e.clientX - r.left) / r.width) * t.duration);
        }}
      >
        <div className="absolute inset-x-0 top-1/2 h-[6px] -translate-y-1/2 overflow-hidden rounded-full bg-black/[0.05]">
          {t.segments.map((s, i) => (
            <span key={i} className="absolute inset-y-0 opacity-60" style={{ left: `${(s.start / t.duration) * 100}%`, width: `${((s.end - s.start) / t.duration) * 100}%`, background: speakerColor(s.speaker, t.speakers) }} />
          ))}
          <span className="absolute inset-y-0 left-0 bg-ink/25" style={{ width: at }} />
        </div>
        <span className="absolute top-1/2 size-3 -translate-x-1/2 -translate-y-1/2 rounded-full bg-white shadow-[0_0_0_1.5px_#161616,0_1px_3px_rgb(0_0_0/0.2)]" style={{ left: at }} />
      </div>
      {hasAudio ? (
        <div title="Playback speed (− and +)" className="w-[82px] shrink-0">
          <Select
            label="Playback speed"
            value={c.speed}
            options={SPEEDS.map((s) => ({ value: s, label: `${s}×` }))}
            onChange={(v) => c.setSpeed(Number(v))}
            align="end"
            letGo
            className="num h-8 rounded-[9px] pl-2.5 pr-2 text-[12px]"
          />
        </div>
      ) : (
        <span className="text-[11.5px] text-ink-3">Audio file not found</span>
      )}
    </div>
  );
}

/** Pressing one doesn't take the keyboard away from a line being fixed, or from the space bar. */
function Small({ label, children, ...rest }: { label: string; disabled: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <button aria-label={label} title={label} onMouseDown={(e) => e.preventDefault()} {...rest} className="press relative grid size-8 place-items-center rounded-[9px] text-ink-2 hover:bg-hover hover:text-ink disabled:opacity-30">
      {children}
    </button>
  );
}
