import React, {useEffect, useRef, type ReactNode} from 'react';
import Translate, {translate} from '@docusaurus/Translate';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {Dissolve} from './dissolve';
import {Film, Widths} from './no-script';
import {follow, Track} from './scroll';
import {shotsIn} from './shots';
import styles from './screens.module.css';

/** What each screen is for, in the order of the pictures in shots.ts. */
function useWords(): string[] {
  return [
    translate({id: 'losos.home.screens.photos', message: 'photos'}),
    translate({id: 'losos.home.screens.notes', message: 'notes'}),
    translate({id: 'losos.home.screens.code', message: 'code'}),
    translate({id: 'losos.home.screens.mail', message: 'mail'}),
    translate({id: 'losos.home.screens.slides', message: 'slides'}),
    translate({id: 'losos.home.screens.budget', message: 'budget'}),
    translate({id: 'losos.home.screens.diagrams', message: 'diagrams'}),
  ];
}

/** The screens of the box's apps, each dissolving into the next as the page
 * scrolls, with the word for it rolling in the heading. */
export function Screens(): ReactNode {
  const {i18n} = useDocusaurusContext();
  const shots = shotsIn(i18n.currentLocale);
  const words = useWords();
  const alt = translate({
    id: 'losos.home.screens.alt',
    message: "Screens of the box's apps, each dissolving into the next",
  });
  const section = useRef<HTMLElement>(null);
  const glass = useRef<HTMLCanvasElement>(null);
  const chip = useRef<HTMLSpanElement>(null);
  const drum = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    const row = new Dissolve(glass.current!, shotsIn(i18n.currentLocale));
    return follow(section.current!, Track.Pinned, 0, (at) => {
      row.draw(at);
      const rolled = row.rolled();
      const word = drum.current!.children[Math.round(rolled)] as HTMLElement;
      drum.current!.style.transform = `translateY(${-rolled * 1.25}em)`;
      chip.current!.style.width = `calc(${word.offsetWidth}px + 0.6em)`;
    });
  }, [i18n.currentLocale]);
  return (
    <section ref={section} className={styles.screens} data-scene="screens">
      <div className={styles.pin}>
        <h2 className={styles.title}>
          <span>
            <Translate id="losos.home.screens.title">One small box for your</Translate>
          </span>
          <span ref={chip} className={styles.chip} aria-hidden="true">
            <Widths words={words} />
            <span ref={drum} className={styles.drum} data-part="drum">
              {words.map((word) => (
                <span key={word}>{word}</span>
              ))}
            </span>
          </span>
          <span className={styles.spoken}>{words.join(', ')}</span>
        </h2>
        <canvas
          ref={glass}
          data-part="glass"
          className={styles.glass}
          style={{backgroundImage: `url(${shots[0]})`}}
          width={1600}
          height={1125}
          role="img"
          aria-label={alt}
        />
        <Film className={styles.glass} shots={shots} alt={alt} />
      </div>
    </section>
  );
}
