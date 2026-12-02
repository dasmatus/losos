/* The Apps store switcher is a real tab set, not a segmented radio group. */

import assert from './assert.ts';
import { renderToString } from 'react-dom/server';
import { StoreCategorySwitcher } from '../src/store/category-switcher.tsx';
import { storeCategoryOptions } from '../src/store/sections.ts';
import { Tabs } from '../src/components/ui/tabs.tsx';

Object.defineProperty(globalThis, 'navigator', {
  value: { languages: ['en-US'], language: 'en-US' },
  configurable: true,
});

const html = renderToString(
  <Tabs value="mcps" onValueChange={() => undefined}>
    <StoreCategorySwitcher value="mcps" me={null} categories={storeCategoryOptions(null)} />
  </Tabs>,
);

assert.match(html, /role="tablist"/);
assert.match(html, /role="tab"/);
assert.match(html, /aria-selected="true"/);
assert.doesNotMatch(html, /role="radiogroup"/);
assert.doesNotMatch(html, /role="radio"/);
