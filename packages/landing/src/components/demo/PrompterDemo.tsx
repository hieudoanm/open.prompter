import type { FC } from 'react';

/**
 * Static-export-safe teleprompter preview: script lines scrolling upward past
 * a fixed reading line, exactly what the app renders in playback. Pure CSS
 * animation — no JavaScript, no network. Reduced-motion users get a static
 * frame frozen at the reading position.
 */

const SCRIPT_LINES = [
  'Good evening, and welcome back.',
  'Tonight we are looking at the one',
  'skill every presenter swears by:',
  'reading the script without ever',
  'reading the script.',
  'The trick is steady pacing.',
  'Too fast, and you sound breathless.',
  'Too slow, and the room falls asleep.',
  'So the prompter scrolls for you —',
  'at exactly your speed,',
  'never faster, never slower,',
  'never drifting off the beat.',
  'And when the glass flips the image,',
  'the text flips with it.',
  'Mirror, mirror, on the rig.'
];

const PrompterDemo: FC = () => {
  // the loop scrolls two copies of the script for a seamless wrap
  const loop = [...SCRIPT_LINES, ...SCRIPT_LINES];
  return (
    <div className="w-full">
      <div
        className="overflow-hidden rounded-2xl bg-[#0A0A0A] shadow-2xl ring-1 ring-white/10"
        role="img"
        aria-label="Teleprompter preview: script text scrolling upward past a highlighted reading line"
      >
        {/* window chrome hint */}
        <div className="flex items-center gap-1.5 px-4 pt-3 pb-1">
          <span className="h-2 w-2 rounded-full bg-white/20" />
          <span className="h-2 w-2 rounded-full bg-white/20" />
          <span className="h-2 w-2 rounded-full bg-white/20" />
          <span className="ml-auto font-mono text-[10px] tracking-wider text-white/40 uppercase">
            playing · 1.0×
          </span>
        </div>
        <div className="relative h-72 sm:h-80">
          {/* reading line */}
          <div className="pointer-events-none absolute inset-x-0 top-1/2 z-10 flex -translate-y-1/2 items-center">
            <span className="h-0.5 w-3 bg-white/70" />
            <span className="h-px flex-1 bg-white/25" />
            <span className="h-0.5 w-3 bg-white/70" />
          </div>
          {/* soft fades top and bottom */}
          <div className="pointer-events-none absolute inset-x-0 top-0 z-10 h-14 bg-gradient-to-b from-[#0A0A0A] to-transparent" />
          <div className="pointer-events-none absolute inset-x-0 bottom-0 z-10 h-14 bg-gradient-to-t from-[#0A0A0A] to-transparent" />
          {/* scrolling script */}
          <div className="prompter-scroll absolute inset-x-0 px-8">
            {loop.map((line, i) => (
              <p
                key={i}
                className="py-3 text-center text-lg leading-relaxed font-medium text-white/90 sm:text-xl"
              >
                {line}
              </p>
            ))}
          </div>
        </div>
      </div>
      <p className="text-base-content/50 mt-3 text-center text-xs">
        Playback preview — the scroll never drifts, even when the machine does.
      </p>
    </div>
  );
};

export default PrompterDemo;
