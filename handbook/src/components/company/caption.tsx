import React, {type CSSProperties, type ReactNode} from 'react';
import clsx from 'clsx';
import styles from './caption.module.css';

type Props = {from: number; to: number; first?: boolean; className?: string; children: ReactNode};

/** Words that show for one stretch of a scene (scene.ts). `first` is on
 * before any script runs. */
export function Caption({from, to, first, className, children}: Props): ReactNode {
  return (
    <li
      className={clsx(styles.caption, className)}
      style={{'--from': from, '--to': to} as CSSProperties}
      data-caption=""
      data-from={from}
      data-to={to}
      data-on={first ? '' : undefined}>
      {children}
    </li>
  );
}
