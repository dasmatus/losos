import React, {lazy, Suspense, useEffect, useState, useSyncExternalStore, type ReactNode} from 'react';
import {usePaletteKeys} from '@/palette/keys';
import {paletteState, subscribePalette} from '@/palette/store';
import {useMarks} from './use-marks';

const HandbookPalette = lazy(() => import('./palette'));

/* The search on a page: the web UI's keys for it, and the popup itself,
 * fetched the first time something opens it. The sidebar's button
 * (src/shell/search-button.tsx) is the other way in. */
export default function HandbookSearch(): ReactNode {
  const open = useSyncExternalStore(subscribePalette, () => paletteState().open, () => false);
  const [loaded, setLoaded] = useState(false);
  useEffect(() => {
    if (open) setLoaded(true);
  }, [open]);
  usePaletteKeys(true);
  useMarks();
  if (!loaded) return null;
  return (
    <Suspense fallback={null}>
      <HandbookPalette />
    </Suspense>
  );
}
