import {useLayoutEffect} from 'react';
import {useHistory} from '@docusaurus/router';
import {Homing} from './homing';
import {Logo} from './logo';

/** Holds a click on a link to another page until the salmon is back in the
 * sidebar, then goes there. The browser's own Back is not held: the page
 * changes at once and the salmon jumps home over the new one. */
export function useSalmonHome(photo: string, className: string): void {
  const history = useHistory();
  useLayoutEffect(() => {
    const logo = new Logo();
    let next = history.location;
    let homing: Homing | undefined;
    const go = (): void => {
      free();
      history.push(next);
    };
    const free = history.block((to, action) => {
      if (action !== 'PUSH' || to.pathname === history.location.pathname || !logo.out) return undefined;
      next = to;
      if (!homing) (homing = new Homing(photo, className)).start(go);
      return false;
    });
    // Runs while the page being left is still there to measure.
    return () => {
      free();
      if (logo.out) new Homing(photo, className).start();
    };
  }, [history, photo, className]);
}
