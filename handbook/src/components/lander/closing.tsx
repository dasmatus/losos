import React, {useEffect, useRef, type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import {Actions, RELEASES, SOURCE} from '@site/src/components/home';
import coho from './coho.webp';
import {bandLight} from './lights';
import {Mosaic} from './mosaic';
import {follow, Track, whileSeen} from './scroll';
import styles from './closing.module.css';

/** The page's last words, on the launch film's rolling band of cells, with
 * the salmon swimming across as they pass. */
export function Closing(): ReactNode {
  const section = useRef<HTMLElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const root = section.current!;
    const band = new Mosaic(canvas.current!, bandLight);
    let painted = 0;
    const paint = (time: number): void => {
      painted = time;
      band.draw(time, {x: 0, y: 0, unit: 1}, root.clientWidth, root.clientHeight);
    };
    const stops = [
      follow(root, Track.Passing, 0.55, (at) => {
        root.style.setProperty('--p', at.toFixed(4));
        if (!painted) paint(5000);
      }),
      whileSeen(root, (time) => {
        if (time - painted > 90) paint(time);
      }),
    ];
    return () => stops.forEach((stop) => stop());
  }, []);
  return (
    <section ref={section} className={styles.closing} data-scene="closing" data-theme-dark="">
      <canvas ref={canvas} className={styles.band} data-part="band" aria-hidden="true" />
      <div className={styles.words}>
        <img className={styles.fish} src={coho} width={521} height={165} alt="" data-salmon="" />
        <h2 className={styles.title}>
          <Translate id="losos.home.closing.title">Start swimming</Translate>
        </h2>
        <p>
          <Translate id="losos.home.closing.body">
            Each release carries the installer ISO and its checksum. The
            handbook's Install page shows how to write it to a USB stick.
          </Translate>
        </p>
        <Actions
          primary={{
            href: RELEASES,
            label: <Translate id="losos.home.closing.download">Download the latest release</Translate>,
          }}
          secondary={{
            href: SOURCE,
            label: <Translate id="losos.home.closing.source">Source on GitHub</Translate>,
          }}
        />
      </div>
    </section>
  );
}
