import React, {useEffect, useRef, type CSSProperties, type ReactNode} from 'react';
import clsx from 'clsx';
import Translate from '@docusaurus/Translate';
import useBaseUrl from '@docusaurus/useBaseUrl';
import {Actions} from '@site/src/components/home';
import {captions} from './captions';
import coho from './coho.webp';
import {Leap} from './leap';
import leap from './leap.module.css';
import {useSalmonHome} from './leaving';
import {RiverScene, type Stage} from './river-scene';
import styles from './river.module.css';
import {Bursts, Flooding, Leaping} from './no-script';
import {Behind, Ground} from './world';

function Opening(): ReactNode {
  const mark = useBaseUrl('/img/salmon.png');
  return (
    <>
      <p className={styles.brand}>
        <img src={mark} width={32} height={32} alt="" data-part="mark" />
        LosOS
      </p>
      <h1 className={styles.title}>
        <Translate id="losos.home.river.title">Bring your files home</Translate>
      </h1>
      <p className={styles.words}>
        <Translate id="losos.home.river.body">
          Losos is Slovak for salmon, the fish that swims back to where it
          began. LosOS turns an old office mini-PC, or any small 64-bit PC,
          into your own cloud.
        </Translate>
      </p>
      <Actions
        primary={{to: '/start/install', label: <Translate id="losos.home.cta.install">Install LosOS</Translate>}}
        secondary={{to: '/welcome', label: <Translate id="losos.home.cta.handbook">Read the handbook</Translate>}}
        hint={
          <Translate id="losos.home.fine">
            Free software under the AGPL. Runs on 64-bit Intel and AMD
            computers.
          </Translate>
        }
      />
    </>
  );
}

function Words({from, to, on, children}: {from: number; to: number; on?: boolean; children: ReactNode}): ReactNode {
  return (
    <li
      className={styles.caption}
      style={{'--from': from, '--to': to} as CSSProperties}
      data-caption=""
      data-from={from}
      data-to={to}
      data-on={on ? '' : undefined}>
      {children}
    </li>
  );
}

/** The landing page's opening: the logo's salmon jumps into the sea, leaps
 * the fall and comes home as the page scrolls. Without scripts, or with motion
 * reduced, it is one still picture with its words set out below. */
export function River(): ReactNode {
  const section = useRef<HTMLElement>(null);
  const flyer = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const root = section.current!;
    const part = (name: string): HTMLElement => root.querySelector<HTMLElement>(`[data-part='${name}']`)!;
    const stage: Stage = {
      section: root,
      picture: part('picture'),
      fish: part('fish'),
      water: part('water'),
      crest: part('crest'),
      spray: part('spray'),
      flood: part('flood'),
    };
    const scene = new RiverScene(stage, coho);
    const stops = [scene.start(), new Leap(scene, flyer.current!, coho).start()];
    return () => stops.forEach((stop) => stop());
  }, []);
  useSalmonHome(coho, leap.flyer);
  return (
    <section ref={section} className={clsx(styles.river, leap.river)} data-scene="river">
      <div className={styles.pin}>
        <div className={styles.picture} data-part="picture" aria-hidden="true">
          <Behind />
          <canvas className={clsx(styles.layer, styles.mosaic)} data-part="water" />
          <Ground />
          <canvas
            className={clsx(styles.layer, styles.fish)}
            style={{backgroundImage: `url(${coho})`}}
            width={640}
            height={300}
            data-part="fish"
            data-salmon=""
          />
          <canvas className={clsx(styles.layer, styles.mosaic)} data-part="crest" />
          <canvas className={clsx(styles.layer, styles.spray)} data-part="spray" />
          <Bursts />
        </div>
        <ol className={styles.captions}>
          <Words from={-1} to={0.1} on>
            <Opening />
          </Words>
          {captions.map((caption) => (
            <Words key={caption.from} from={caption.from} to={caption.to}>
              <h2 className={styles.title}>{caption.title}</h2>
              <p className={styles.words}>{caption.body}</p>
            </Words>
          ))}
        </ol>
        <canvas className={clsx(styles.layer, styles.flood)} data-part="flood" aria-hidden="true" />
        <Flooding />
      </div>
      <canvas
        ref={flyer}
        className={leap.flyer}
        width={640}
        height={300}
        data-part="flyer"
        data-salmon=""
        aria-hidden="true"
      />
      <Leaping />
    </section>
  );
}
