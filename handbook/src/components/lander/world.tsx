import React, {type ReactNode} from 'react';
import styles from './river.module.css';

/** The pines along the far shore, spread so that no two stand alike. */
const pines = Array.from({length: 74}, (_, index) => {
  const x = 1900 + index * 45 + ((index * 37) % 29);
  const foot = 760 - (x - 1500) * 0.118 - ((index * 53) % 31);
  const tall = 90 + ((index * 71) % 80);
  const half = (tall * 0.26).toFixed(1);
  return `M${x} ${foot.toFixed(1)}l${half} -${tall}l${half} ${tall}z`;
}).join('');

/** What lies behind the water: the mountains, the shore and the water itself. */
export function Behind(): ReactNode {
  return (
    <>
      <svg className={styles.mountains} viewBox="0 0 4000 700" aria-hidden="true">
        <path d="M0 700V420l180-90 160 60 260-190 210 150 180-70 240 130 260-230 300 200 220-90 260 110 240-240 280 230 220-100 260 120 230-170 300 160 200-60V700z" />
      </svg>
      <svg className={styles.shore} viewBox="0 0 5200 800" aria-hidden="true">
        <path d="M1500 800V640c300-60 600-160 1000-180s900-20 1300-120 900-60 1400-120V800z" />
        <path className={styles.pines} d={pines} />
      </svg>
      <svg className={styles.world} viewBox="-1500 0 8000 1250" aria-hidden="true">
        <path className={styles.bank} d="M4060 480c80-70 220-90 420-84s600-40 900-34 700-20 1120-10V520H4060z" />
        <path className={styles.sea} d="M-1500 800H3860V464H6500V1250H-1500z" />
        <path className={styles.deep} d="M-1500 960H1500c400 0 500 60 900 90H-1500z" />
      </svg>
    </>
  );
}

/** The river bed, and the house the salmon comes home to. */
export function Ground(): ReactNode {
  return (
    <svg className={styles.world} viewBox="-1500 0 8000 1250" aria-hidden="true">
      <path
        className={styles.weed}
        d="M120 1190q-40-90 10-170t0-150M190 1190q30-80-6-140t16-110M940 1180q-30-70 8-130t-6-110M1010 1180q26-60 0-110M1560 1150q-30-60 6-120"
      />
      <path
        className={styles.bed}
        d="M-1500 1190C-600 1160 200 1215 900 1180s800-90 1500-96 1100-6 1500 0V800q6-60-10-120t10-110q0-40 40-50 100 200 300 214c500 10 900-20 2260 6V1250H-1500z"
      />
      <path
        className={styles.bedrock}
        d="M-1500 1222c900-30 1900 6 2600-20s1500-70 2900-60 1700-190 2500-180V1250H-1500z"
      />
      <path
        className={styles.rocks}
        d="M2380 1096q30-120 130-110t120 110zM2820 1096q20-190 150-180 110 20 130 180zM3190 1096q20-110 90-110t96 110zM4700 742q20-70 90-66t86 70zM5900 746q20-60 80-56t70 58z"
      />
      <path className={styles.roof} d="M5240 214 5440 82 5640 214z" />
      <path className={styles.wall} d="M5268 214h344v172h-344z" />
      <path className={styles.side} d="M5520 214h92v172h-92z" />
      <path className={styles.pane} d="M5300 248h70v64h-70zM5544 248h46v64h-46zM5310 330h44v56h-44z" />
      <path className={styles.lit} d="M5396 240h100v84h-100z" />
      <path className={styles.box} d="M5414 294h64v22h-64z" />
      <circle className={styles.led} cx="5466" cy="305" r="3.5" />
      <path
        className={styles.jetty}
        d="M5120 446h330v16h-330zM5150 462h14v130h-14zM5290 462h14v130h-14zM5420 462h14v130h-14z"
      />
    </svg>
  );
}
