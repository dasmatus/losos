import React, {type CSSProperties, type ReactNode} from 'react';

/* What a browser without scripts gets in place of the canvases' drawing.
 * The build writes its stylesheet and its pictures (src/plugins/no-js/);
 * where those cannot move, all of this stays hidden. */

const counted = (name: string, value: number): CSSProperties => ({[name]: value}) as CSSProperties;

/** The two places the salmon breaks the surface. */
export function Bursts(): ReactNode {
  return (
    <noscript>
      <span data-no-js="" data-part="bursts">
        <i />
        <i />
      </span>
    </noscript>
  );
}

/** The logo's salmon on its way into the river, its splash, and the salmon
 * below the window's edge that jumps home from there. */
export function Leaping(): ReactNode {
  return (
    <noscript>
      <span data-no-js="" data-part="leap" aria-hidden="true">
        <i data-salmon="" />
        <b />
        <u />
      </span>
    </noscript>
  );
}

/** The flood's cells, by the 20 levels of its noise. */
export function Flooding(): ReactNode {
  return (
    <noscript>
      <span data-no-js="" data-part="flooding" aria-hidden="true">
        {Array.from({length: 20}, (_, level) => (
          <i key={level} style={counted('--level', level / 20)} />
        ))}
      </span>
    </noscript>
  );
}

/** Every screen on top of the one before, with the cells turning into it
 * between the two. */
export function Film({shots, alt, className}: {shots: string[]; alt: string; className: string}): ReactNode {
  return (
    <noscript>
      <span data-no-js="" data-part="film" className={className} role="img" aria-label={alt}>
        {shots.map((shot, index) => (
          <React.Fragment key={shot}>
            {index > 0 && <i style={counted('--shot', index - 1)} />}
            <span style={counted('--shot', index - 1)}>
              <img src={shot} alt="" loading="lazy" />
            </span>
          </React.Fragment>
        ))}
      </span>
    </noscript>
  );
}

/** The words again, side by side, to measure the chip by. */
export function Widths({words}: {words: string[]}): ReactNode {
  return (
    <noscript>
      <span data-no-js="" data-part="widths">
        {words.map((word) => (
          <span key={word}>
            <span>{word}</span>
          </span>
        ))}
      </span>
    </noscript>
  );
}
